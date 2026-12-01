use crate::{
    conversation::{OwnerInput, Review},
    approval::{DecisionState, OwnerDecision, OwnerRequest},
    control::{Control, lease_deadline},
    executor::{ACP_CANCEL_GRACE, Execution, bounded_line, execution_env_allowed},
    journal::Journal,
    model::{Event, Outcome},
};
use pero_contracts::HostEvent;
use std::{
    collections::{BTreeSet, VecDeque},
    io::{BufReader, Write},
    process::{Child, Command, Stdio},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

struct Process {
    child: Child,
    deadline: Arc<Mutex<Instant>>,
    expired: Arc<AtomicBool>,
    finished: Arc<AtomicBool>,
    groups: Arc<Mutex<BTreeSet<i32>>>,
    watchdog: Option<std::thread::JoinHandle<()>>,
    reaped: bool,
}

#[cfg(unix)]
fn signal_group(id: u32, signal: i32) {
    unsafe {
        libc::kill(-(id as i32), signal);
    }
}
#[cfg(not(unix))]
fn signal_group(_id: u32, _signal: i32) {}

fn descendants(root: u32) -> Result<BTreeSet<i32>, String> {
    // ACP SDK Agents lead a separate group; discover them by parent identity.
    let output = Command::new("/bin/ps")
        .args(["-eo", "pid=,ppid=,pgid="])
        .env_clear()
        .output()
        .map_err(|_| "Cannot inspect execution processes")?;
    if !output.status.success() {
        return Err("Cannot inspect execution processes".into());
    }
    let rows: Vec<Vec<i32>> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let row: Vec<_> = line
                .split_whitespace()
                .filter_map(|v| v.parse().ok())
                .collect();
            (row.len() == 3).then_some(row)
        })
        .collect();
    let mut pids = BTreeSet::from([root as i32]);
    loop {
        let before = pids.len();
        for row in &rows {
            if pids.contains(&row[1]) {
                pids.insert(row[0]);
            }
        }
        if pids.len() == before {
            break;
        }
    }
    Ok(rows
        .iter()
        .filter(|row| pids.contains(&row[0]))
        .map(|row| row[2])
        .filter(|group| *group > 1)
        .collect())
}

fn kill_tree(root: u32, groups: &Mutex<BTreeSet<i32>>) {
    // Process groups and POSIX signals are Unix-only. Windows reports that
    // supervision is unavailable before a child is spawned.
    #[cfg(unix)]
    {
        // Freeze the executor before discovery so it cannot launch another ACP group.
        unsafe {
            libc::kill(root as i32, libc::SIGSTOP);
        }
        for _ in 0..3 {
            if let Ok(current) = descendants(root) {
                groups.lock().unwrap().extend(current);
            }
            for group in groups.lock().unwrap().iter() {
                signal_group(*group as u32, libc::SIGSTOP);
            }
        }
        for group in groups.lock().unwrap().iter() {
            signal_group(*group as u32, libc::SIGKILL);
        }
        signal_group(root, libc::SIGKILL);
    }
    #[cfg(not(unix))]
    {
        let _ = (root, groups);
    }
}

#[cfg(unix)]
pub fn kill_orphan_tree() {
    let own = unsafe { libc::getpgrp() };
    if let Ok(groups) = descendants(std::process::id()) {
        for group in groups {
            if group != own {
                signal_group(group as u32, libc::SIGKILL);
            }
        }
    }
    signal_group(own as u32, libc::SIGKILL);
}

impl Process {
    fn spawn(
        execution: &Execution,
        deadline: Instant,
    ) -> Result<(Self, mpsc::Receiver<Result<HostEvent, String>>), String> {
        #[cfg(not(unix))]
        {
            return Err("Worker process supervision currently requires Unix".into());
        }
        let mut command = Command::new(std::env::current_exe().map_err(|e| e.to_string())?);
        command
            .arg("--execute")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        // The Agent process inherits provider authentication, never control-plane credentials.
        command.env_clear();
        if execution.inherit_environment() {
            command.envs(std::env::vars_os().filter(|(key, _)| execution_env_allowed(key)));
        }
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            command.process_group(0);
        }
        let child = command
            .spawn()
            .map_err(|_| "Unable to start supervised executor")?;
        let id = child.id();
        let mut process = Self {
            child,
            deadline: Arc::new(Mutex::new(deadline)),
            expired: Arc::new(AtomicBool::new(false)),
            finished: Arc::new(AtomicBool::new(false)),
            groups: Arc::new(Mutex::new(BTreeSet::from([id as i32]))),
            watchdog: None,
            reaped: false,
        };
        let id = process.child.id();
        let limit = process.deadline.clone();
        let expired = process.expired.clone();
        let finished = process.finished.clone();
        let groups = process.groups.clone();
        process.watchdog = Some(std::thread::spawn(move || {
            while !finished.load(Ordering::SeqCst) {
                if Instant::now() >= *limit.lock().unwrap() {
                    expired.store(true, Ordering::SeqCst);
                    kill_tree(id, &groups);
                    break;
                }
                if let Ok(current) = descendants(id) {
                    if current.contains(&(id as i32)) {
                        *groups.lock().unwrap() = current;
                    }
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        }));
        let mut bytes = serde_json::to_vec(execution).map_err(|e| e.to_string())?;
        bytes.push(b'\n');
        process
            .child
            .stdin
            .as_mut()
            .ok_or("Missing child input")?
            .write_all(&bytes)
            .map_err(|_| "Executor input failed")?;
        let stdout = process.child.stdout.take().ok_or("Missing child output")?;
        let (tx, rx) = mpsc::sync_channel(32);
        std::thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            loop {
                match bounded_line(&mut reader, 65536) {
                    Ok(Some(bytes)) => {
                        let event = serde_json::from_slice(&bytes)
                            .map_err(|_| "Invalid executor event".to_owned());
                        if tx.send(event).is_err() {
                            break;
                        }
                    }
                    Ok(None) => break,
                    Err(error) => {
                        let _ = tx.send(Err(error));
                        break;
                    }
                }
            }
        });
        Ok((process, rx))
    }

    fn deliver(&mut self, input: &OwnerInput) -> Result<(), String> {
        let mut bytes = serde_json::to_vec(input).map_err(|e| e.to_string())?;
        bytes.push(b'\n');
        self.child.stdin.as_mut()
            .ok_or("Executor closed its input")?
            .write_all(&bytes)
            .map_err(|_| "Could not deliver owner decision".into())
    }

    fn request_cancel(&mut self) {
        if let Some(mut input) = self.child.stdin.take() {
            let _ = input.write_all(b"cancel\n");
        }
    }

    fn finish(&mut self, outcome: Outcome) -> Outcome {
        let clean = self.cleanup();
        // cleanup joins the watchdog. Lease expiry can race with an HTTP reply
        // or executor EOF after the loop's initial check; its final authority
        // must override a stale ordinary result, even after confirmed cleanup.
        // Cleanup stops the watchdog before reaping, so also check the final
        // deadline directly: it may elapse without the watchdog setting its flag.
        if self.expired.load(Ordering::SeqCst) || Instant::now() >= *self.deadline.lock().unwrap() {
            return Outcome::new(
                "reconcile",
                "Execution lease lost before settlement; effects require reconciliation",
            );
        }
        if !clean {
            return Outcome::new("reconcile", "Process group cleanup could not be confirmed");
        }
        outcome
    }

    fn cleanup(&mut self) -> bool {
        self.finished.store(true, Ordering::SeqCst);
        if let Some(watchdog) = self.watchdog.take() {
            let _ = watchdog.join();
        }
        if self.child.stdin.is_some() {
            self.request_cancel();
            std::thread::sleep(Duration::from_millis(250));
        }
        kill_tree(self.child.id(), &self.groups);
        let _ = self.child.wait();
        self.reaped = true;
        let until = Instant::now() + Duration::from_secs(2);
        while Instant::now() < until {
            #[cfg(unix)]
            {
                if self.groups.lock().unwrap().iter().all(|group| unsafe { libc::kill(-*group, 0) } == -1
                    && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH))
                {
                    self.finished.store(true, Ordering::SeqCst);
                    return true;
                }
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        self.finished.store(true, Ordering::SeqCst);
        false
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        self.finished.store(true, Ordering::SeqCst);
        if let Some(watchdog) = self.watchdog.take() {
            let _ = watchdog.join();
        }
        if !self.reaped {
            kill_tree(self.child.id(), &self.groups);
            let _ = self.child.wait();
        }
    }
}

pub fn execute(
    control: &Control,
    journal: &mut Journal,
    execution: Execution,
    claim_started: Instant,
) -> Result<Outcome, String> {
    let run = journal
        .state
        .active
        .as_ref()
        .ok_or("Missing active Run")?
        .run
        .clone();
    let deadline = lease_deadline(&run.lease_expires_at, claim_started)?;
    let (mut process, events) = Process::spawn(&execution, deadline)?;
    let mut renew_at = Instant::now();
    let mut flush_at = Instant::now();
    let mut approvals = VecDeque::<OwnerRequest>::new();
    let mut review: Option<Review> = None;
    let mut conversation_check = Instant::now();
    let mut conversation_stopped = false;
    let mut check_at = Instant::now();
    let mut rejected_request = None;
    let mut result = None;
    let started = Instant::now();
    let mut cancelling_until = None;
    let cloud_cancelled = || Outcome::new("cancelled", "Cancellation requested by Cloud");
    let outcome = 'execution: loop {
        if process.expired.load(Ordering::SeqCst) {
            break Outcome::new(
                "reconcile",
                "Execution lease lost; process group stopped; effects require reconciliation",
            );
        }
        if started.elapsed() >= Duration::from_secs(3600) {
            break Outcome::new("failed", "Worker execution exceeded its one-hour limit");
        }
        if cancelling_until.is_some_and(|until| Instant::now() >= until) {
            break cloud_cancelled();
        }
        if cancelling_until.is_none() && Instant::now() >= renew_at {
            let request_started = Instant::now();
            match control.renew(&run) {
                Ok(renewal) => {
                    match lease_deadline(&renewal.lease_expires_at, request_started) {
                        Ok(deadline) => {
                            // Once expired, a late HTTP response can never resurrect execution.
                            if process.expired.load(Ordering::SeqCst) {
                                break Outcome::new("reconcile", "Lease expired while renewing");
                            }
                            *process.deadline.lock().unwrap() = deadline;
                            renew_at = Instant::now()
                                + deadline
                                    .saturating_duration_since(Instant::now())
                                    .div_f64(3.0)
                                    .max(Duration::from_millis(50));
                            if renewal.cancel_requested {
                                process.request_cancel();
                                // The child has two seconds to collect the ACP cancellation
                                // receipt and emits its final result before closing stdout.
                                cancelling_until = Some(
                                    Instant::now() + ACP_CANCEL_GRACE + Duration::from_millis(250),
                                );
                            }
                        }
                        Err(_) => {
                            break Outcome::new(
                                "reconcile",
                                "Cloud returned an expired execution lease",
                            );
                        }
                    }
                }
                Err(_) => {
                    renew_at = Instant::now() + Duration::from_millis(250);
                }
            }
        }
        let mut disconnected = false;
        for _ in 0..32 {
            let event = match events.try_recv() {
                Ok(Ok(event)) => event,
                Ok(Err(error)) => {
                    result = Some(Outcome::new("failed", error));
                    disconnected = true;
                    break;
                }
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            };
            if event.kind == "worker_conversation_review" && run.conversation {
                review = Some(serde_json::from_value(event.data).map_err(|_| "Invalid conversation review")?);
                conversation_check = Instant::now();
                continue;
            }
            if event.kind == "worker_owner_approval" {
                let request = serde_json::from_value(event.data)
                    .map_err(|_| "Invalid executor permission request")?;
                approvals.push_back(request);
                continue;
            }
            if event.kind == "worker_result" {
                result = Some(
                    serde_json::from_value::<Outcome>(event.data.clone())
                        .map_err(|_| "Invalid executor result")?,
                );
            }
            if let Err(error) = journal.append(Event::from_host(event, cancelling_until.is_some()))
            {
                break 'execution Outcome::new("reconcile", error);
            }
        }
        if result.is_some() || disconnected {
            if cancelling_until.is_some() {
                break cloud_cancelled();
            }
            break result
                .unwrap_or_else(|| Outcome::new("failed", "Executor exited without a result"));
        }
        if cancelling_until.is_none() && Instant::now() >= check_at
            && let Some(request) = approvals.front()
        {
            let decision = if let Some(request_id) = rejected_request.take() {
                Some(OwnerDecision { request_id, state: DecisionState::Denied })
            } else {
                match control.owner_decision(&run, request) {
                    Ok(decision) if decision.state != DecisionState::Pending => Some(decision),
                    Err(error) if !error.retryable => {
                        // A cancelled Run also rejects approval requests. Process the normal
                        // lease cancellation before answering a still-live ACP responder.
                        rejected_request = Some(request.request_id.clone());
                        renew_at = Instant::now();
                        continue;
                    }
                    _ => None,
                }
            };
            if let Some(decision) = decision {
                // The watchdog can invalidate the local lease during the HTTP request.
                if Instant::now() < *process.deadline.lock().unwrap()
                    && !process.expired.load(Ordering::SeqCst)
                {
                    process.deliver(&OwnerInput::Permission(decision))?;
                }
                approvals.pop_front();
            }
            check_at = Instant::now() + Duration::from_millis(750);
        }
        if cancelling_until.is_none() && Instant::now() >= conversation_check
            && let Some(point) = review.as_ref()
        {
            if conversation_stopped {
                break Outcome::new("reconcile", "The conversation no longer has an active owner or session");
            }
            match control.poll_conversation(&run, point) {
                Ok(delivery) if delivery.action.is_some() => {
                    if Instant::now() < *process.deadline.lock().unwrap() && !process.expired.load(Ordering::SeqCst) {
                        process.deliver(&OwnerInput::Conversation(delivery))?;
                    }
                    review = None;
                }
                Err(error) if !error.retryable => {
                    renew_at = Instant::now();
                    conversation_stopped = true;
                }
                _ => {}
            }
            conversation_check = Instant::now() + Duration::from_millis(750);
        }
        if cancelling_until.is_none() && Instant::now() >= flush_at {
            if let Ok(acknowledged) = control.flush(journal.state.active.as_ref().unwrap()) {
                journal.state.active.as_mut().unwrap().acknowledged = acknowledged;
                journal.save()?;
            }
            flush_at = Instant::now() + Duration::from_millis(250);
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    Ok(process.finish(outcome))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::process::CommandExt;

    enum CleanupLease {
        Valid,
        WatchdogExpired,
        DeadlineElapsed,
    }

    fn controlled_process(lease: CleanupLease) -> Process {
        // This child only waits for stdin; it has its own process group and no tools.
        let child = Command::new("/bin/sh")
            .args(["-c", "read value"])
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn()
            .unwrap();
        let id = child.id();
        let mut process = Process {
            child,
            deadline: Arc::new(Mutex::new(Instant::now() + Duration::from_secs(60))),
            expired: Arc::new(AtomicBool::new(false)),
            finished: Arc::new(AtomicBool::new(false)),
            groups: Arc::new(Mutex::new(BTreeSet::from([id as i32]))),
            watchdog: None,
            reaped: false,
        };
        let finished = process.finished.clone();
        let expired = process.expired.clone();
        let limit = process.deadline.clone();
        let (ready_tx, ready_rx) = mpsc::sync_channel(0);
        process.watchdog = Some(std::thread::spawn(move || {
            ready_tx.send(()).unwrap();
            // The production cleanup flag is the barrier: expiry cannot happen
            // while the caller selects its stale result, only once cleanup begins.
            let deadline = Instant::now() + Duration::from_secs(10);
            while !finished.load(Ordering::SeqCst) {
                assert!(Instant::now() < deadline, "cleanup did not reach its watchdog barrier");
                std::thread::yield_now();
            }
            match lease {
                CleanupLease::Valid => {}
                CleanupLease::WatchdogExpired => expired.store(true, Ordering::SeqCst),
                // Freeze the lease at this observed cleanup boundary without
                // setting the watchdog flag; no scheduling delay is assumed.
                CleanupLease::DeadlineElapsed => *limit.lock().unwrap() = Instant::now(),
            }
        }));
        ready_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        process
    }

    #[test]
    fn lease_expiry_during_cleanup_overrides_every_stale_executor_result() {
        for status in ["failed", "succeeded", "cancelled"] {
            let mut process = controlled_process(CleanupLease::WatchdogExpired);
            assert!(!process.expired.load(Ordering::SeqCst));
            let stale = Outcome::new(status, "Selected before watchdog expiry");
            let outcome = process.finish(stale);
            assert_eq!(outcome.outcome, "reconcile", "stale {status} escaped final lease authority");
            assert!(outcome.needs_attention);
            assert!(process.child.try_wait().unwrap().is_some());
        }
    }

    #[test]
    fn elapsed_deadline_during_cleanup_overrides_results_without_watchdog_flag() {
        for status in ["failed", "succeeded", "cancelled"] {
            let mut process = controlled_process(CleanupLease::DeadlineElapsed);
            assert!(Instant::now() < *process.deadline.lock().unwrap());
            let outcome = process.finish(Outcome::new(status, "Selected while lease valid"));
            assert!(!process.expired.load(Ordering::SeqCst));
            assert!(Instant::now() >= *process.deadline.lock().unwrap());
            assert_eq!(outcome.outcome, "reconcile", "stale {status} escaped elapsed deadline");
            assert!(outcome.needs_attention);
            assert!(process.child.try_wait().unwrap().is_some());
        }
    }

    #[test]
    fn confirmed_cleanup_without_lease_expiry_preserves_executor_result() {
        let mut process = controlled_process(CleanupLease::Valid);
        let outcome = process.finish(Outcome::new("failed", "Executor failure"));
        assert_eq!(outcome.outcome, "failed");
        assert_eq!(outcome.summary, "Executor failure");
        assert!(!outcome.needs_attention);
        assert!(process.child.try_wait().unwrap().is_some());
    }
}
