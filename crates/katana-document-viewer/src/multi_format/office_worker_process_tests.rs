use super::command_config::{cpu_seconds, format_argument};
#[cfg(target_os = "linux")]
use super::linux::{linux_parent_wait_result, normalize_linux_wait_result, wait_for_worker};
#[cfg(not(windows))]
use super::normalize_wait_result;
#[cfg(target_os = "macos")]
use super::{OfficeWorkerProcess, handle_monitor_result};
use crate::multi_format::{OfficeDocumentFormat, OfficeWorkerConfig, OfficeWorkerError};
use std::path::PathBuf;
use std::time::Duration;

#[test]
fn office_worker_arguments_cover_all_formats_and_minimum_cpu_time() {
    assert_eq!("docx", format_argument(OfficeDocumentFormat::Docx));
    assert_eq!("pptx", format_argument(OfficeDocumentFormat::Pptx));
    assert_eq!("xlsx", format_argument(OfficeDocumentFormat::Xlsx));
    assert_eq!(1, cpu_seconds(Duration::ZERO));
}

#[cfg(not(windows))]
#[test]
fn normalized_wait_failures_remain_typed() {
    let config = OfficeWorkerConfig::new(PathBuf::from("worker"));
    assert!(matches!(
        normalize_wait_result(&config, Err(std::io::Error::other("wait failed"))),
        Err(OfficeWorkerError::WorkerUnavailable { .. })
    ));
    assert_eq!(
        Err(OfficeWorkerError::WorkerTimedOut),
        normalize_wait_result(&config, Ok(None))
    );
}

#[cfg(not(windows))]
#[test]
fn parent_wait_returns_a_completed_worker_status() {
    let child = std::process::Command::new("/usr/bin/true").spawn();
    assert!(child.is_ok());
    if let Ok(mut child) = child {
        let config = OfficeWorkerConfig::new(PathBuf::from("/usr/bin/true"));
        assert_eq!(Ok(Some(0)), super::wait_for_worker(&mut child, &config));
    }
}

#[cfg(target_os = "linux")]
#[test]
fn linux_wait_for_worker_returns_a_completed_worker_status() {
    let child = std::process::Command::new("/usr/bin/true").spawn();
    assert!(child.is_ok());
    if let Ok(mut child) = child {
        let config = OfficeWorkerConfig::new(PathBuf::from("/usr/bin/true"));
        assert_eq!(Ok(Some(0)), wait_for_worker(&mut child, &config));
    }
}

#[cfg(target_os = "linux")]
#[test]
fn parent_wait_recovers_when_memory_limit_setup_races_worker_exit() {
    let child = std::process::Command::new("/usr/bin/true").spawn();
    assert!(child.is_ok());
    if let Ok(mut child) = child {
        let config = OfficeWorkerConfig::new(PathBuf::from("/usr/bin/true"));
        let result = normalize_linux_wait_result(
            &mut child,
            &config,
            Err(std::io::Error::from(std::io::ErrorKind::NotFound)),
        );
        assert_eq!(Ok(Some(0)), result);
    }
}

#[cfg(target_os = "linux")]
#[test]
fn parent_wait_failure_after_limit_race_remains_typed() {
    let config = OfficeWorkerConfig::new(PathBuf::from("worker"));
    assert!(matches!(
        linux_parent_wait_result(&config, Err(std::io::Error::other("wait failed"))),
        Err(OfficeWorkerError::WorkerUnavailable { .. })
    ));
}

#[cfg(target_os = "macos")]
#[test]
fn parent_monitor_reports_worker_memory_limit() {
    let workspace = tempfile::tempdir();
    assert!(workspace.is_ok());
    if let Ok(workspace) = workspace {
        let mut config = OfficeWorkerConfig::new(PathBuf::from("/usr/bin/yes"));
        config.timeout = Duration::from_secs(2);
        config.max_memory_bytes = 0;
        assert_eq!(
            OfficeWorkerProcess::run(workspace.path(), OfficeDocumentFormat::Docx, &config, None),
            Err(OfficeWorkerError::WorkerMemoryLimitExceeded { limit: 0 })
        );
    }
}

#[cfg(target_os = "macos")]
#[test]
fn parent_reaps_worker_when_memory_monitor_cannot_start() {
    let child = std::process::Command::new("/bin/sleep").arg("5").spawn();
    assert!(child.is_ok());
    if let Ok(mut child) = child {
        let result = handle_monitor_result(
            &mut child,
            &OfficeWorkerConfig::new("/bin/sleep".into()),
            Err(sysinfo::Error::Unsupported),
        );
        assert!(matches!(
            result,
            Err(OfficeWorkerError::WorkerUnavailable { .. })
        ));
        assert!(matches!(child.try_wait(), Ok(Some(_))));
    }
}

#[cfg(all(not(windows), test))]
#[path = "office_worker_process_command_config_tests.rs"]
mod command_config_tests;
