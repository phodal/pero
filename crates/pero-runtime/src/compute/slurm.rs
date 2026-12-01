//! Slurm remains the queue/allocation authority. A submission receipt is not a
//! running-node snapshot, and disappearance from scontrol is never proof of stop.
use super::{Command, Path, PathBuf, SshTransport, command_output};
use crate::environments::{
    BatchConstraints, BatchExit, BatchObservation, BatchState, BatchSubmission, ContentDigest,
    Identity,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, io::Write};

/// An admitted method's fixed batch handoff. Only the Host composition supplies
/// site paths; this value is never deserialized from an App command body.
pub struct SlurmInvocation<'a> {
    pub operation: Identity,
    pub constraints: BatchConstraints,
    pub payload: ContentDigest,
    pub entry: &'a Path,
    pub directory: &'a Path,
    pub account: Option<&'a Identity>,
}
pub struct SlurmSite {
    binaries: PathBuf,
    cluster: Identity,
    transport: Option<SshTransport>,
}
#[derive(Serialize, Deserialize)]
struct SubmissionIntent {
    operation: Identity,
    cluster: Identity,
    constraints: BatchConstraints,
    account: Option<Identity>,
    payload: ContentDigest,
}
impl SubmissionIntent {
    fn bind(self, job: &Job) -> BatchSubmission {
        // The job was selected with its original positive submit time.
        BatchSubmission {
            operation: self.operation,
            cluster: self.cluster,
            constraints: self.constraints,
            payload: self.payload,
            job_id: job.job_id,
            submit_time: job.submit_time.value().unwrap(),
        }
    }
}
struct JobQuery {
    marker: String,
    id: Option<u64>,
    submit_time: Option<u64>,
    attempted_at: Option<u64>,
}
impl JobQuery {
    fn select(&self, cluster: &Identity, jobs: Vec<Job>) -> Result<Option<Job>, String> {
        let mut matches = jobs.into_iter().filter(|job| {
            job.job_id > 0
                && job.cluster == *cluster
                && (job.comment == self.marker || job.name == self.marker)
                && self.id.is_none_or(|id| job.job_id == id)
                && job.submit_time.value().is_some_and(|observed| {
                    self.submit_time.is_none_or(|original| observed == original)
                })
        });
        let selected = matches.next();
        if matches.next().is_some() {
            return Err(
                "Several Slurm jobs match the original submission; reconciliation required".into(),
            );
        }
        Ok(selected)
    }
}
fn marker(operation: &Identity) -> String {
    format!("pero:{}", ContentDigest::of(operation).as_str())
}
#[derive(Deserialize)]
struct Controller {
    meta: Meta,
}
#[derive(Deserialize)]
struct JobList {
    jobs: Vec<Job>,
    meta: Meta,
}
#[derive(Deserialize)]
struct Meta {
    slurm: SlurmMeta,
}
#[derive(Deserialize)]
struct SlurmMeta {
    cluster: Identity,
}
#[derive(Deserialize)]
struct Job {
    job_id: u64,
    cluster: Identity,
    #[serde(default)]
    comment: String,
    #[serde(default)]
    name: String,
    submit_time: Number,
    start_time: Number,
    end_time: Number,
    job_state: Vec<BatchState>,
    #[serde(default)]
    nodes: String,
    #[serde(skip)]
    exit: Option<BatchExit>,
}
impl Job {
    fn stopped(&self) -> bool {
        BatchObservation::confirmed_stop(&self.job_state, self.end_time.value())
    }
    fn observation(self, submission: &BatchSubmission) -> BatchObservation {
        BatchObservation {
            submission: submission.clone(),
            states: self.job_state,
            nodes: self.nodes,
            start_time: self.start_time.value(),
            end_time: self.end_time.value(),
            exit: self.exit,
        }
    }
}
#[derive(Deserialize)]
struct Number {
    set: bool,
    infinite: bool,
    number: u64,
}
impl Number {
    fn from_seconds(number: u64) -> Self {
        Self {
            set: number > 0,
            infinite: false,
            number,
        }
    }
    fn value(&self) -> Option<u64> {
        (self.set && !self.infinite && self.number > 0).then_some(self.number)
    }
}
impl SlurmSite {
    /// Local CLI and SSH share the same submission/observation rules.
    pub fn connect(binaries: PathBuf, expected_cluster: Identity) -> Result<Self, String> {
        let site = Self {
            binaries,
            cluster: expected_cluster,
            transport: None,
        };
        let actual = site.controller()?;
        if actual != site.cluster {
            return Err("Slurm cluster identity changed".into());
        }
        Ok(site)
    }
    pub fn connect_ssh(
        transport: SshTransport,
        binaries: PathBuf,
        expected_cluster: Identity,
    ) -> Result<Self, String> {
        let site = Self {
            binaries,
            cluster: expected_cluster,
            transport: Some(transport),
        };
        if site.controller()? != site.cluster {
            return Err("Slurm cluster identity changed".into());
        }
        Ok(site)
    }
    /// Discover the controller's identity during an explicit connection probe.
    pub fn probe_ssh(transport: SshTransport, binaries: PathBuf) -> Result<Self, String> {
        let mut site = Self {
            binaries,
            cluster: "probe".to_owned().try_into().unwrap(),
            transport: Some(transport),
        };
        site.cluster = site.controller()?;
        Ok(site)
    }
    pub fn cluster(&self) -> &Identity {
        &self.cluster
    }
    fn run(&self, binary: &str, arguments: &[String]) -> Result<std::process::Output, String> {
        self.run_path(&self.binaries.join(binary), arguments)
    }
    fn run_path(
        &self,
        program: &Path,
        arguments: &[String],
    ) -> Result<std::process::Output, String> {
        match &self.transport {
            Some(transport) => transport.run(program, arguments),
            None => command_output(Command::new(program).args(arguments)),
        }
    }
    fn controller(&self) -> Result<Identity, String> {
        let output = self.run("scontrol", &["--json".into(), "ping".into()])?;
        if !output.status.success() {
            return Err("Slurm controller is unavailable".into());
        }
        let controller: Controller =
            serde_json::from_slice(&output.stdout).map_err(|e| e.to_string())?;
        Ok(controller.meta.slurm.cluster)
    }
    fn controller_jobs(&self, output: std::process::Output) -> Result<Vec<Job>, String> {
        if !output.status.success() {
            return Err("Slurm observation unavailable; original job state is unknown".into());
        }
        let observed: JobList = serde_json::from_slice(&output.stdout)
            .map_err(|e| format!("Unsupported Slurm JSON observation: {e}"))?;
        if observed.meta.slurm.cluster != self.cluster {
            return Err("Slurm cluster identity changed".into());
        }
        Ok(observed.jobs)
    }
    fn queued(&self, query: &JobQuery) -> Result<Option<Job>, String> {
        let selector = query.id.map_or_else(
            || format!("--name={}", query.marker),
            |id| format!("--jobs={id}"),
        );
        let queue = |selector| {
            self.run(
                "squeue",
                &[
                    "--json".into(),
                    "--local".into(),
                    "--states=all".into(),
                    selector,
                ],
            )
            .and_then(|output| self.controller_jobs(output))
        };
        let observed = queue(selector);
        if let Ok(jobs) = observed {
            return query.select(&self.cluster, jobs);
        }
        // scontrol remains usable on sites with the older controller CLI.
        let Some(job_id) = query.id else {
            return match queue(format!("--job-name={}", query.marker)) {
                Ok(jobs) => query.select(&self.cluster, jobs),
                Err(_) => Ok(None),
            };
        };
        let observed = self
            .run(
                "scontrol",
                &[
                    "--json".into(),
                    "show".into(),
                    "jobs".into(),
                    job_id.to_string(),
                ],
            )
            .and_then(|output| self.controller_jobs(output));
        match observed {
            Ok(jobs) => query.select(&self.cluster, jobs),
            Err(_) => Ok(None),
        }
    }
    fn accounted(&self, query: &JobQuery) -> Result<Option<Job>, String> {
        let mut args = vec![
            "TZ=UTC".into(),
            "SLURM_TIME_FORMAT=%s".into(),
            self.binaries.join("sacct").to_string_lossy().into_owned(),
            "--allocations".into(),
            "--duplicates".into(),
            "--local".into(),
            "--noheader".into(),
            "--parsable2".into(),
            "--format=JobIDRaw,Cluster,JobName%80,Comment%80,Submit,Start,End,State%40,NodeList,ExitCode".into(),
        ];
        if let Some(id) = query.id {
            args.push(format!("--jobs={id}"));
        } else if let Some(attempted_at) = query.attempted_at {
            // Slurm 23.11 has no sacct job-name query. Restrict the requested
            // accounting interval to the original attempt and match its marker.
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_secs();
            let seconds = now.saturating_sub(attempted_at).saturating_add(60);
            args.push(format!("--starttime=now-{seconds}seconds"));
        }
        let output = self.run_path(Path::new("env"), &args)?;
        if !output.status.success() {
            return Err("Slurm accounting is unavailable".into());
        }
        let rows = String::from_utf8(output.stdout).map_err(|e| e.to_string())?;
        let jobs = rows.lines().filter_map(accounting_row).collect();
        query.select(&self.cluster, jobs)
    }
    fn original(&self, query: &JobQuery) -> Result<Job, String> {
        let queued = self.queued(query)?;
        if let Some(job) = queued {
            return Ok(if job.stopped() {
                self.accounted(query)
                    .ok()
                    .flatten()
                    .filter(Job::stopped)
                    .unwrap_or(job)
            } else {
                job
            });
        }
        if let Some(job) = self.accounted(query)?.filter(Job::stopped) {
            return Ok(job);
        }
        Err(format!(
            "Original Slurm job {} is unresolved in the queue and accounting",
            query.marker
        ))
    }
    /// Payload is a fixed executable in the selected site's filesystem. Its
    /// digest is checked inside the allocation before executing scientific work.
    /// Directory/input staging and scientific approval belong to the method owner.
    pub fn submit(
        &self,
        operation: Identity,
        constraints: BatchConstraints,
        payload: &Path,
        directory: &Path,
        record: &Path,
        executions: &Path,
    ) -> Result<BatchSubmission, String> {
        let payload = payload.canonicalize().map_err(|e| e.to_string())?;
        let directory = directory.canonicalize().map_err(|e| e.to_string())?;
        let bytes = fs::read(&payload).map_err(|e| e.to_string())?;
        let digest: ContentDigest = format!("{:x}", Sha256::digest(&bytes)).try_into().unwrap();
        self.submit_staged(
            SlurmInvocation {
                operation,
                constraints,
                payload: digest,
                entry: &payload,
                directory: &directory,
                account: None,
            },
            record,
            executions,
        )
    }
    /// The method owner staged and froze these bytes before approval. Payload and
    /// working directory are absolute paths on the selected remote site.
    pub fn submit_staged(
        &self,
        invocation: SlurmInvocation<'_>,
        record: &Path,
        executions: &Path,
    ) -> Result<BatchSubmission, String> {
        let SlurmInvocation {
            operation,
            constraints,
            payload: digest,
            entry: payload,
            directory,
            account,
        } = invocation;
        if !payload.is_absolute() || !directory.is_absolute() {
            return Err("Slurm payload and attempt directory must be absolute".into());
        }
        let marker = marker(&operation);
        let intent = SubmissionIntent {
            operation,
            cluster: self.cluster.clone(),
            constraints,
            account: account.cloned(),
            payload: digest,
        };
        // Exclusive intent prevents replay even if sbatch's response is lost.
        let mut intent_file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(record)
            .map_err(|e| {
                format!(
                    "Submission exists or cannot be recorded; reconcile original operation: {e}"
                )
            })?;
        intent_file
            .write_all(&serde_json::to_vec(&intent).map_err(|e| e.to_string())?)
            .and_then(|_| intent_file.sync_all())
            .map_err(|e| e.to_string())?;
        let payload_arg = quote(payload.to_str().ok_or("Site payload path must be UTF-8")?);
        // The wrapper runs only after Slurm allocates a node. Captured facts are
        // retained beside outputs and are distinct from requested constraints.
        let constraints = &intent.constraints;
        let digest = intent.payload.as_str();
        let script = format!(
            "set -eu\nactual=$(sha256sum -- {payload_arg})\n[ \"${{actual%% *}}\" = '{digest}' ] || exit 125\n[ \"${{SLURM_CPUS_PER_TASK:-0}}\" -ge {} ] || exit 125\n[ \"${{SLURM_NTASKS:-0}}\" -eq {} ] || exit 125\nprintf '%s\\n' \"job=$SLURM_JOB_ID\" \"nodes=$SLURM_JOB_NODELIST\" \"cpus_per_task=$SLURM_CPUS_PER_TASK\" \"tasks=$SLURM_NTASKS\" \"payload={digest}\" > allocation.txt\nexec {payload_arg}",
            constraints.cpus(),
            constraints.tasks(),
        );
        let seconds = constraints.walltime_seconds();
        let walltime = format!(
            "{}:{:02}:{:02}",
            seconds / 3600,
            (seconds / 60) % 60,
            seconds % 60
        );
        let mut arguments = vec![
            "--parsable".into(),
            "--no-requeue".into(),
            "--job-name".into(),
            marker.clone(),
            "--comment".into(),
            marker.clone(),
            "--partition".into(),
            constraints.partition().as_str().into(),
            "--cpus-per-task".into(),
            constraints.cpus().to_string(),
            "--ntasks".into(),
            constraints.tasks().to_string(),
            "--mem".into(),
            format!("{}M", constraints.memory_mib()),
            "--time".into(),
            walltime,
            "--output".into(),
            "stdout.log".into(),
            "--error".into(),
            "stderr.log".into(),
            "--chdir".into(),
            directory
                .to_str()
                .ok_or("Site directory must be UTF-8")?
                .into(),
            "--wrap".into(),
            script,
        ];
        if let Some(account) = account {
            arguments.extend(["--account".into(), account.as_str().into()]);
        }
        let output = self.run("sbatch", &arguments)?;
        if !output.status.success() {
            return Err(format!(
                "Slurm submission unconfirmed; reconcile marker {marker}: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }
        let raw = String::from_utf8_lossy(&output.stdout);
        let mut response = raw.trim().split(';');
        let job_id: u64 = response
            .next()
            .ok_or("Missing Slurm job receipt")?
            .parse()
            .map_err(|_| "Invalid Slurm job receipt")?;
        if response
            .next()
            .is_some_and(|cluster| cluster != self.cluster.as_str())
            || job_id == 0
        {
            return Err("Slurm submission receipt belongs to another cluster".into());
        }
        let reconcile = |reason: String| {
            format!(
                "Submitted Slurm job {job_id}, marker {marker}: {reason}; reconcile original job, do not resubmit"
            )
        };
        let job = self
            .original(&JobQuery {
                marker: marker.clone(),
                id: Some(job_id),
                submit_time: None,
                attempted_at: None,
            })
            .map_err(&reconcile)?;
        let submission = intent.bind(&job);
        super::store_batch_receipt(executions, &submission, None).map_err(&reconcile)?;
        Ok(submission)
    }
    /// Recover an entered submission by its frozen marker without calling sbatch.
    pub fn reconcile(
        &self,
        record: &Path,
        executions: &Path,
        operation: &Identity,
        attempted_at: u64,
    ) -> Result<BatchSubmission, String> {
        let intent: SubmissionIntent = serde_json::from_slice(
            &fs::read(record).map_err(|_| "Original Slurm submission intent is unavailable")?,
        )
        .map_err(|e| e.to_string())?;
        if intent.operation != *operation || intent.cluster != self.cluster {
            return Err(
                "Original Slurm submission intent belongs to another operation or site".into(),
            );
        }
        let job = self.original(&JobQuery {
            marker: marker(operation),
            id: None,
            submit_time: None,
            attempted_at: Some(attempted_at),
        })?;
        let submission = intent.bind(&job);
        super::store_batch_receipt(executions, &submission, Some(&job.observation(&submission)))?;
        Ok(submission)
    }
    pub fn observe(
        &self,
        executions: &Path,
        submission: &BatchSubmission,
    ) -> Result<BatchObservation, String> {
        if submission.cluster != self.cluster {
            return Err("Original Slurm submission belongs to another site".into());
        }
        let job = self.original(&JobQuery {
            marker: marker(&submission.operation),
            id: Some(submission.job_id),
            submit_time: Some(submission.submit_time),
            attempted_at: None,
        })?;
        let observed = job.observation(submission);
        super::store_batch_receipt(executions, submission, Some(&observed))?;
        Ok(observed)
    }
    pub fn cancel(
        &self,
        executions: &Path,
        submission: &BatchSubmission,
    ) -> Result<BatchObservation, String> {
        let observed = self.observe(executions, submission)?;
        if observed.stopped() {
            return Ok(observed);
        }
        let result = self.run("scancel", &[submission.job_id.to_string()]);
        // A job may finish while scancel is in flight. Its observed terminal
        // receipt is authoritative even if the cancellation reply was lost.
        let observed = self.observe(executions, submission)?;
        if observed.stopped() || result.as_ref().is_ok_and(|r| r.status.success()) {
            Ok(observed)
        } else {
            Err("Original Slurm cancellation is unconfirmed".into())
        }
    }
}
fn accounting_row(line: &str) -> Option<Job> {
    let mut fields = line.split('|').map(str::trim);
    let job_id = fields.next()?.parse().ok()?;
    let cluster = fields.next()?.to_owned().try_into().ok()?;
    let name = fields.next()?.to_owned();
    let comment = fields.next()?.to_owned();
    let submit_time = Number::from_seconds(fields.next()?.parse().ok()?);
    let start_time = Number::from_seconds(fields.next()?.parse().unwrap_or_default());
    let end_time = Number::from_seconds(fields.next()?.parse().unwrap_or_default());
    let state = fields.next()?.split_whitespace().next()?;
    let state = serde_json::from_value(serde_json::Value::String(state.into())).ok()?;
    let nodes = match fields.next()? {
        "None assigned" | "(null)" => String::new(),
        nodes => nodes.to_owned(),
    };
    let (code, signal) = fields.next()?.split_once(':')?;
    let exit = BatchExit {
        code: code.parse().ok()?,
        signal: signal.parse().ok()?,
    };
    if fields.next().is_some() {
        return None;
    }
    Some(Job {
        job_id,
        cluster,
        comment,
        name,
        submit_time,
        start_time,
        end_time,
        job_state: vec![state],
        nodes,
        exit: Some(exit),
    })
}
fn quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// The apps/hpc benchmark this gateway names. The App owns that definition.
pub const HPC_BUNDLE: &str = "openfoam-poiseuille-v1";

/// Whether this gateway will submit `HPC_BUNDLE`. An unconfigured site, or a
/// site whose OpenFOAM environment is unavailable, does not submit it and has
/// no job id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HpcGateway {
    pub bundle: &'static str,
    pub state: &'static str,
}

pub fn hpc_gateway(cluster_identity: Option<&str>, openfoam_available: bool) -> HpcGateway {
    let configured = matches!(cluster_identity, Some(identity) if !identity.is_empty());
    HpcGateway {
        bundle: HPC_BUNDLE,
        state: if configured && openfoam_available {
            "ready"
        } else {
            "unavailable"
        },
    }
}

/// The string the Compute page reads. It is the same decision as `hpc_gateway`.
pub fn gateway_state(cluster_identity: Option<&str>, openfoam_available: bool) -> &'static str {
    hpc_gateway(cluster_identity, openfoam_available).state
}

pub fn reported_job_id(job_id: Option<u64>) -> Option<u64> {
    job_id.filter(|id| *id > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unconfigured_site_is_unavailable_and_has_no_job_id() {
        for (cluster, openfoam, state) in [
            (None, false, "unavailable"),
            (Some(""), false, "unavailable"),
            (Some("campus"), false, "unavailable"),
            (None, true, "unavailable"),
            (Some(""), true, "unavailable"),
            (Some("campus"), true, "ready"),
        ] {
            let decision = hpc_gateway(cluster, openfoam);
            assert_eq!(decision.bundle, HPC_BUNDLE);
            assert_eq!(decision.state, state);
            assert_eq!(gateway_state(cluster, openfoam), state);
            assert_eq!(reported_job_id(None), None);
        }
        assert_eq!(reported_job_id(Some(0)), None);
        assert_eq!(reported_job_id(Some(4102)), Some(4102));
    }
}
