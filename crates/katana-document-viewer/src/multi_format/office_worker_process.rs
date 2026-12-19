#[cfg(not(windows))]
#[path = "office_worker_wait_cancellable.rs"]
mod cancellable;
#[cfg(target_os = "macos")]
use super::office_worker_monitor::MacOsMemoryMonitor;
#[path = "office_worker_process_command_config.rs"]
mod command_config;
#[cfg(target_os = "linux")]
#[path = "office_worker_process_linux.rs"]
mod linux;
#[cfg(windows)]
#[path = "office_worker_process_windows.rs"]
mod windows;
use super::{OfficeDocumentFormat, OfficeWorkerConfig, OfficeWorkerError};
#[cfg(not(windows))]
use command_config::configure_command;
#[cfg(windows)]
use command_config::cpu_seconds;
use command_config::format_argument;
#[cfg(target_os = "linux")]
use linux::wait_for_worker;
#[cfg(all(not(windows), not(target_os = "linux")))]
use process_control::{ChildExt, Control};
use std::path::Path;
#[cfg(not(windows))]
use std::process::Command;

pub(crate) struct OfficeWorkerProcess;

impl OfficeWorkerProcess {
    pub(crate) fn run(
        workspace: &Path,
        format: OfficeDocumentFormat,
        config: &OfficeWorkerConfig,
        cancellation: Option<&super::OfficeWorkerCancellation>,
    ) -> Result<Option<i64>, OfficeWorkerError> {
        if let Some(token) = cancellation {
            token.check()?;
        }
        Self::run_mode(workspace, format_argument(format), config, cancellation)
    }

    pub(crate) fn run_pdf_raster(
        workspace: &Path,
        config: &OfficeWorkerConfig,
    ) -> Result<Option<i64>, OfficeWorkerError> {
        Self::run_mode(workspace, "pdf-raster", config, None)
    }

    #[cfg(not(windows))]
    fn run_mode(
        workspace: &Path,
        format_argument: &str,
        config: &OfficeWorkerConfig,
        cancellation: Option<&super::OfficeWorkerCancellation>,
    ) -> Result<Option<i64>, OfficeWorkerError> {
        let mut command = configured_command(workspace, format_argument, config);
        #[cfg(coverage)]
        let coverage_profile = super::coverage_profile::ChildCoverageProfile::configure(
            &mut command,
            workspace,
            "office",
        );
        let mut child = {
            let _spawn = super::debug_trace::DebugTrace::start("office.worker_spawn");
            spawn_worker(&mut command, config)?
        };
        let result = wait_with_monitor(&mut child, config, cancellation)?;
        #[cfg(coverage)]
        if let Some(profile) = coverage_profile {
            let _ = profile.collect();
        }
        Ok(result)
    }
}

#[cfg(not(windows))]
fn wait_with_monitor(
    child: &mut std::process::Child,
    config: &OfficeWorkerConfig,
    cancellation: Option<&super::OfficeWorkerCancellation>,
) -> Result<Option<i64>, OfficeWorkerError> {
    #[cfg(target_os = "macos")]
    let memory_monitor = start_memory_monitor(child, config)?;
    let result = {
        let _wait = super::debug_trace::DebugTrace::start("office.worker_wait");
        match cancellation {
            Some(token) => cancellable::wait(child, config, token),
            None => wait_for_worker(child, config),
        }
    };
    #[cfg(target_os = "macos")]
    let memory_monitor_result = finish_memory_monitor(memory_monitor, config.max_memory_bytes);
    let status = result?;
    #[cfg(target_os = "macos")]
    memory_monitor_result?;
    Ok(status)
}

#[cfg(target_os = "macos")]
fn finish_memory_monitor(
    memory_monitor: MacOsMemoryMonitor,
    limit: usize,
) -> Result<(), OfficeWorkerError> {
    let _monitor = super::debug_trace::DebugTrace::start("office.monitor_finish");
    if memory_monitor.finish() {
        return Err(OfficeWorkerError::WorkerMemoryLimitExceeded { limit });
    }
    Ok(())
}

#[cfg(not(windows))]
fn configured_command(
    workspace: &Path,
    format_argument: &str,
    config: &OfficeWorkerConfig,
) -> Command {
    let mut command = Command::new(&config.executable);
    configure_command(&mut command, workspace, format_argument, config);
    command
}

#[cfg(target_os = "macos")]
fn start_memory_monitor(
    child: &mut std::process::Child,
    config: &OfficeWorkerConfig,
) -> Result<MacOsMemoryMonitor, OfficeWorkerError> {
    let _monitor = super::debug_trace::DebugTrace::start("office.monitor_start");
    handle_monitor_result(
        child,
        config,
        MacOsMemoryMonitor::start(child.id(), config.max_memory_bytes),
    )
}

#[cfg(target_os = "macos")]
fn handle_monitor_result(
    child: &mut std::process::Child,
    config: &OfficeWorkerConfig,
    result: Result<MacOsMemoryMonitor, sysinfo::Error>,
) -> Result<MacOsMemoryMonitor, OfficeWorkerError> {
    result.map_err(|error| {
        terminate_worker_after_monitor_start_failure(child);
        OfficeWorkerError::unavailable(
            config,
            format!("memory monitor initialization failed: {error}"),
        )
    })
}

#[cfg(target_os = "macos")]
fn terminate_worker_after_monitor_start_failure(child: &mut std::process::Child) {
    // kill失敗後もwaitを試み、既に終了したchildを確実に回収する。
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(not(windows))]
fn spawn_worker(
    command: &mut Command,
    config: &OfficeWorkerConfig,
) -> Result<std::process::Child, OfficeWorkerError> {
    command
        .spawn()
        .map_err(|error| OfficeWorkerError::unavailable(config, error.to_string()))
}

#[cfg(all(not(windows), not(target_os = "linux")))]
fn wait_for_worker(
    child: &mut std::process::Child,
    config: &OfficeWorkerConfig,
) -> Result<Option<i64>, OfficeWorkerError> {
    let result = child
        .controlled()
        .time_limit(config.timeout)
        .terminate_for_timeout()
        .strict_errors()
        .wait();
    normalize_wait_result(config, result)
}

#[cfg(not(windows))]
fn normalize_wait_result(
    config: &OfficeWorkerConfig,
    result: std::io::Result<Option<process_control::ExitStatus>>,
) -> Result<Option<i64>, OfficeWorkerError> {
    let status = match result {
        Ok(status) => status,
        Err(error) => return Err(OfficeWorkerError::unavailable(config, error.to_string())),
    };
    match status {
        Some(status) => Ok(status.code()),
        None => Err(OfficeWorkerError::WorkerTimedOut),
    }
}

#[cfg(not(windows))]
#[cfg(test)]
#[path = "office_worker_process_tests.rs"]
mod tests;
