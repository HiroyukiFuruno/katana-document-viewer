use super::office_worker_monitor::MacOsMemoryMonitor;
use super::spreadsheet_worker_owner::SpreadsheetProcessOwner;
use super::spreadsheet_worker_spawn::SpawnedSpreadsheetProcess;
use super::{OfficeWorkerConfig, OfficeWorkerError};
use std::time::Duration;

const GRACEFUL_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(1);

pub(super) fn start_memory_monitor(
    process_id: u32,
    config: &OfficeWorkerConfig,
) -> Result<MacOsMemoryMonitor, OfficeWorkerError> {
    handle_monitor_result(
        config,
        MacOsMemoryMonitor::start(process_id, config.max_memory_bytes),
    )
}

fn handle_monitor_result(
    config: &OfficeWorkerConfig,
    result: Result<MacOsMemoryMonitor, sysinfo::Error>,
) -> Result<MacOsMemoryMonitor, OfficeWorkerError> {
    result.map_err(|error| {
        OfficeWorkerError::unavailable(
            config,
            format!("memory monitor initialization failed: {error}"),
        )
    })
}

pub(super) fn stop_worker_after_monitor_start_failure(
    owner: &mut SpreadsheetProcessOwner,
    error: OfficeWorkerError,
) -> OfficeWorkerError {
    owner.finish(GRACEFUL_SHUTDOWN_TIMEOUT);
    error
}

pub(super) fn attach_monitor(
    spawned: SpawnedSpreadsheetProcess,
    config: &OfficeWorkerConfig,
) -> Result<(SpawnedSpreadsheetProcess, Option<MacOsMemoryMonitor>), OfficeWorkerError> {
    let result = start_memory_monitor(spawned.process_id, config);
    attach_monitor_result(spawned, result)
}

fn attach_monitor_result(
    mut spawned: SpawnedSpreadsheetProcess,
    result: Result<MacOsMemoryMonitor, OfficeWorkerError>,
) -> Result<(SpawnedSpreadsheetProcess, Option<MacOsMemoryMonitor>), OfficeWorkerError> {
    let monitor = result
        .map_err(|error| stop_worker_after_monitor_start_failure(&mut spawned.owner, error))?;
    Ok((spawned, Some(monitor)))
}

#[cfg(test)]
#[path = "spreadsheet_worker_monitor_tests.rs"]
mod tests;
