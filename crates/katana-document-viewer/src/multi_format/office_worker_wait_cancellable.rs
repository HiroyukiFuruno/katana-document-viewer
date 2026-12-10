use crate::multi_format::{OfficeWorkerCancellation, OfficeWorkerConfig, OfficeWorkerError};
use process_control::{ChildExt, Control};
use std::{
    process::Child,
    time::{Duration, Instant},
};

pub(super) fn wait(
    child: &mut Child,
    config: &OfficeWorkerConfig,
    token: &OfficeWorkerCancellation,
) -> Result<Option<i64>, OfficeWorkerError> {
    let start = Instant::now();
    let error = loop {
        if let Err(error) = token.check() {
            break error;
        }
        let remaining = config.timeout.saturating_sub(start.elapsed());
        if remaining.is_zero() {
            break OfficeWorkerError::WorkerTimedOut;
        }
        match poll(child, config, remaining) {
            Ok(Some(status)) => return Ok(status.code()),
            Ok(None) => continue,
            Err(error) => return after_wait_error(child, config, error),
        }
    };
    terminate(child, config)?;
    Err(error)
}

fn after_wait_error(
    child: &mut Child,
    config: &OfficeWorkerConfig,
    error: std::io::Error,
) -> Result<Option<i64>, OfficeWorkerError> {
    #[cfg(target_os = "linux")]
    if error.kind() == std::io::ErrorKind::NotFound {
        return super::linux::linux_parent_wait_result(config, child.wait());
    }
    terminate(child, config)?;
    Err(OfficeWorkerError::unavailable(config, error.to_string()))
}

fn terminate(child: &mut Child, config: &OfficeWorkerConfig) -> Result<(), OfficeWorkerError> {
    let kill = child.kill();
    let reaped = child.wait();
    kill.and(reaped)
        .map(|_| ())
        .map_err(|err| OfficeWorkerError::unavailable(config, err.to_string()))
}

fn poll(
    child: &mut Child,
    _config: &OfficeWorkerConfig,
    remaining: Duration,
) -> std::io::Result<Option<process_control::ExitStatus>> {
    let control = child.controlled();
    #[cfg(target_os = "linux")]
    let control = control.memory_limit(_config.max_memory_bytes);
    let interval = remaining.min(OfficeWorkerCancellation::POLL_INTERVAL);
    control.time_limit(interval).strict_errors().wait()
}

#[cfg(test)]
#[path = "office_worker_wait_cancellable_tests.rs"]
mod tests;
