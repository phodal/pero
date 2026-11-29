package campaign

import (
	"errors"
	"strconv"

	"github.com/phodal/pero/server/internal/runref"
)

// An input matrix is independent of the one-in-flight campaign. Its effects
// name operations for the existing Run owner; it does not dispatch them.
const (
	MaxMatrixInputs = 32
	MaxInFlight     = 4
)

type MatrixEffect struct {
	OperationID string
	Action      Action
	Index       int
	Attempt     int
}

type MatrixAttempt struct {
	Attempt     int
	OperationID string
	Status      TrialStatus
	Run         *runref.Ref
}

type MatrixSlot struct {
	Index    int
	Digest   string
	Attempts []MatrixAttempt
}

type Matrix struct {
	ID        string
	Project   string
	InFlight  int
	Cancelled bool
	Slots     []MatrixSlot
}

func OpenMatrix(id, project string, digests []string, inFlight int) (Matrix, error) {
	if id == "" || project == "" {
		return Matrix{}, errors.New("matrix id and project are required")
	}
	if inFlight < 1 || inFlight > MaxInFlight {
		return Matrix{}, errors.New("matrix concurrency must be from 1 to 4")
	}
	if len(digests) == 0 || len(digests) > MaxMatrixInputs {
		return Matrix{}, errors.New("matrix accepts 1 to 32 inputs")
	}
	slots := make([]MatrixSlot, len(digests))
	for i, digest := range digests {
		if !digestOK(digest) {
			return Matrix{}, errors.New("matrix input digest must be sha256")
		}
		slots[i] = MatrixSlot{
			Index:  i,
			Digest: digest,
			Attempts: []MatrixAttempt{{
				Attempt:     1,
				OperationID: operationID(id, i, 1),
				Status:      NotStarted,
			}},
		}
	}
	return Matrix{ID: id, Project: project, InFlight: inFlight, Slots: slots}, nil
}

func (m Matrix) Denominator() int { return len(m.Slots) }

func (m Matrix) Step() (Matrix, []MatrixEffect) {
	next := m.clone()
	if next.Cancelled {
		return next, nil
	}
	occupied := 0
	for _, slot := range next.Slots {
		if occupies(slot.Attempts[len(slot.Attempts)-1].Status) {
			occupied++
		}
	}
	var effects []MatrixEffect
	for i := range next.Slots {
		if occupied >= next.InFlight {
			break
		}
		attempt := &next.Slots[i].Attempts[len(next.Slots[i].Attempts)-1]
		if attempt.Status != NotStarted {
			continue
		}
		attempt.Status = Queued
		occupied++
		effects = append(effects, MatrixEffect{OperationID: attempt.OperationID, Action: Ensure, Index: i, Attempt: attempt.Attempt})
	}
	return next, effects
}

func (m Matrix) RequestCancel() (Matrix, []MatrixEffect) {
	next := m.clone()
	next.Cancelled = true
	var effects []MatrixEffect
	for i := range next.Slots {
		attempt := &next.Slots[i].Attempts[len(next.Slots[i].Attempts)-1]
		switch attempt.Status {
		case Queued, Running:
			attempt.Status = Stopping
			effects = append(effects, MatrixEffect{OperationID: attempt.OperationID, Action: Cancel, Index: i, Attempt: attempt.Attempt})
		case NotStarted:
			attempt.Status = Cancelled
		}
	}
	return next, effects
}

func (m Matrix) Retry(index int) (Matrix, error) {
	if m.Cancelled {
		return m, errors.New("cancelled matrix does not start another attempt")
	}
	if index < 0 || index >= len(m.Slots) {
		return m, errors.New("trial index is outside the matrix")
	}
	latest := m.Slots[index].Attempts[len(m.Slots[index].Attempts)-1]
	if latest.Status != Failed {
		return m, errors.New("only a failed trial can be retried")
	}
	next := m.clone()
	attempt := latest.Attempt + 1
	next.Slots[index].Attempts = append(next.Slots[index].Attempts, MatrixAttempt{
		Attempt: attempt, OperationID: operationID(m.ID, index, attempt), Status: NotStarted,
	})
	return next, nil
}

func (m Matrix) Record(operation string, status TrialStatus, run *runref.Ref) (Matrix, error) {
	next := m.clone()
	for i := range next.Slots {
		for j := range next.Slots[i].Attempts {
			if next.Slots[i].Attempts[j].OperationID != operation {
				continue
			}
			next.Slots[i].Attempts[j].Status = status
			if run != nil {
				ref := *run
				next.Slots[i].Attempts[j].Run = &ref
			}
			return next, nil
		}
	}
	return m, errors.New("operation is not a matrix attempt")
}

func occupies(status TrialStatus) bool {
	switch status {
	case Queued, Running, Stopping, Reconcile:
		return true
	default:
		return false
	}
}

func operationID(id string, index, attempt int) string {
	return id + "-input-" + strconv.Itoa(index+1) + "-attempt-" + strconv.Itoa(attempt)
}

func digestOK(value string) bool {
	if len(value) != 64 {
		return false
	}
	for _, c := range value {
		if c < '0' || (c > '9' && c < 'a') || c > 'f' {
			return false
		}
	}
	return true
}

func (m Matrix) clone() Matrix {
	next := m
	next.Slots = make([]MatrixSlot, len(m.Slots))
	for i, slot := range m.Slots {
		next.Slots[i] = slot
		next.Slots[i].Attempts = append([]MatrixAttempt(nil), slot.Attempts...)
		for j, attempt := range slot.Attempts {
			if attempt.Run != nil {
				ref := *attempt.Run
				next.Slots[i].Attempts[j].Run = &ref
			}
		}
	}
	return next
}
