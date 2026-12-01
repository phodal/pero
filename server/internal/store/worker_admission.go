package store

import (
	"context"
	"errors"
	"slices"

	"github.com/jackc/pgx/v5"
)

var ErrWorkerIneligible = errors.New("selected Worker is disabled, requires a managed runtime, or does not support the task workspace and Agent")

type workerAdmission struct {
	projects        []string
	capabilities    []byte
	availableAgents []byte
	enabled         bool
	runtimeOnly     bool
	runtimeProfile  string
}

func readWorkerAdmission(ctx context.Context, tx pgx.Tx, worker string, lock bool) (workerAdmission, error) {
	query := `SELECT CASE WHEN d.worker_id IS NOT NULL AND d.owner_id<>'operator'
		THEN ARRAY(SELECT unnest(w.projects) INTERSECT SELECT unnest(COALESCE(c.projects,'{}'::text[]))) ELSE w.projects END,
		d.capabilities, ` + observedWorkerAgents + `, COALESCE(d.enabled,true), w.runtime_only, w.runtime_profile
		FROM workers w LEFT JOIN worker_devices d ON d.worker_id=w.id LEFT JOIN clients c ON c.id=d.owner_id WHERE w.id=$1`
	if lock {
		query += ` FOR UPDATE OF w`
	}
	var admission workerAdmission
	err := tx.QueryRow(ctx, query, worker).Scan(&admission.projects, &admission.capabilities, &admission.availableAgents, &admission.enabled, &admission.runtimeOnly, &admission.runtimeProfile)
	if errors.Is(err, pgx.ErrNoRows) {
		return workerAdmission{}, ErrNotFound
	}
	return admission, err
}

// Both explicit placement and claim use the same task-to-Worker predicate.
// A legacy Worker without a device inventory still checks project grants.

const workerProjectMatches = `spec->>'project_id'=ANY($1)`
const workerCapabilityMatches = `($2::jsonb IS NULL OR EXISTS (
	SELECT 1 FROM jsonb_array_elements($2::jsonb) cap WHERE cap->>'project_id'=spec->>'project_id'
	AND cap->>'workspace_key'=spec->>'workspace_key' AND cap->>'agent_id'=spec->>'agent_id'))`

// NULL preserves placement for Workers that do not publish observations.
func workerAgentAvailable(parameter string) string {
	return `(` + parameter + `::jsonb IS NULL OR EXISTS (
 SELECT 1 FROM jsonb_array_elements(` + parameter + `::jsonb) agent WHERE agent->>'workspace_key'=spec->>'workspace_key'
 AND agent->>'agent_id'=spec->>'agent_id'))`
}

const workerMatchesSpec = workerProjectMatches + ` AND ` + workerCapabilityMatches

// CPU rows have no accelerator object. A GPU row is eligible only when the
// probe is present, the backend matches, and memory is known and sufficient.
// Unknown availability is not eligible. This predicate is the claim gate.
const acceleratorClaimPredicate = `(spec->'accelerator' IS NULL OR jsonb_typeof(spec->'accelerator')='null' OR (
	$8::text='present' AND spec->'accelerator'->>'backend'=$9::text AND $9::text IN ('cuda','metal','rocm')
	AND COALESCE((spec->'accelerator'->>'memory_mib')::bigint,0)>0
	AND COALESCE((spec->'accelerator'->>'memory_mib')::bigint,0)<=$10::bigint AND $10::bigint>0))`

// A missing sharing object is an ordinary run. A present object needs a positive
// quota. Unknown or non-positive quota matches nothing. Running and
// cancel-requested runs count; the queued candidate does not.
const sharingClaimPredicate = `(spec->'sharing' IS NULL OR jsonb_typeof(spec->'sharing')='null' OR (
	COALESCE((spec->'sharing'->>'quota')::bigint,0)>0
	AND (SELECT count(*) FROM runs active WHERE active.spec->>'project_id'=runs.spec->>'project_id'
		AND active.spec->'sharing' IS NOT NULL AND jsonb_typeof(active.spec->'sharing')<>'null'
		AND active.status IN ('running','cancel_requested'))
		< (spec->'sharing'->>'quota')::bigint
	AND (spec->'sharing'->'data' IS NULL OR jsonb_typeof(spec->'sharing'->'data')='null' OR (
		spec->'sharing'->'data'->>'project'=runs.spec->>'project_id'
		AND COALESCE(spec->'sharing'->'data'->>'version','')<>''
		AND COALESCE(spec->'sharing'->'data'->>'location','')<>''))))`

// AdmissionAudit is the record of one shared-run decision. It does not copy bytes.
type AdmissionAudit struct {
	Project      string
	Quota        int
	Active       int
	DataLocation string
}

var (
	ErrQuotaUnknown  = errors.New("quota is unknown and is not unlimited")
	ErrQuotaExceeded = errors.New("project quota is exhausted")
	ErrDataLocality  = errors.New("dataset location is not authorized for this project")
)

// AdmitSharedRun is the shared-run rule. Another project's client cannot operate
// the run. A nil or non-positive quota is not unlimited.
func AdmitSharedRun(callerProjects []string, runProject string, quota *int, active int, data *DataResidence) (AdmissionAudit, error) {
	if !slices.Contains(callerProjects, runProject) {
		return AdmissionAudit{}, ErrForbidden
	}
	if quota == nil || *quota <= 0 {
		return AdmissionAudit{}, ErrQuotaUnknown
	}
	if active >= *quota {
		return AdmissionAudit{}, ErrQuotaExceeded
	}
	audit := AdmissionAudit{Project: runProject, Quota: *quota, Active: active}
	if data != nil {
		if data.Project != runProject || data.Version == "" || data.Location == "" {
			return AdmissionAudit{}, ErrDataLocality
		}
		audit.DataLocation = data.Location
	}
	return audit, nil
}

// acceleratorAdmits is the same rule as acceleratorClaimPredicate, for a value test.
func acceleratorAdmits(need *AcceleratorNeed, observation AcceleratorObservation) bool {
	if need == nil {
		return true
	}
	availability, backend, memory := observationParameters(observation)
	if availability != "present" || backend != need.Backend || need.MemoryMiB == 0 || memory <= 0 {
		return false
	}
	if backend != "cuda" && backend != "metal" && backend != "rocm" {
		return false
	}
	return int64(need.MemoryMiB) <= memory
}

func observationParameters(in AcceleratorObservation) (availability, backend string, memory int64) {
	switch {
	case in.Availability == "present" && (in.Backend == "cuda" || in.Backend == "metal" || in.Backend == "rocm"):
		if in.MemoryMiB != nil {
			memory = int64(*in.MemoryMiB)
		}
		return "present", in.Backend, memory
	case in.Availability == "absent":
		return "absent", "none", 0
	default:
		return "unknown", "unknown", 0
	}
}

type dispatchMode bool

const (
	ordinaryDispatch dispatchMode = false
	managedDispatch  dispatchMode = true
)

func checkWorkerPlacement(ctx context.Context, tx pgx.Tx, worker string, spec []byte, mode dispatchMode) error {
	a, err := readWorkerAdmission(ctx, tx, worker, false)
	if err != nil {
		return err
	}
	var authorized, compatible bool
	if err := tx.QueryRow(ctx, `SELECT `+workerProjectMatches+`, `+workerCapabilityMatches+` AND `+workerAgentAvailable("$4")+` FROM (SELECT $3::jsonb AS spec) task`, a.projects, a.capabilities, spec, a.availableAgents).Scan(&authorized, &compatible); err != nil {
		return err
	}
	if !authorized {
		return ErrForbidden
	}
	if !a.enabled || a.runtimeOnly != bool(mode) || !compatible {
		return ErrWorkerIneligible
	}
	return nil
}
