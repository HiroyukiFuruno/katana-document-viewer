use super::*;

#[test]
fn attach_monitor_starts_for_real_child() {
    let child = std::process::Command::new("/bin/sleep").arg("5").spawn();
    assert!(child.is_ok());
    if let Ok(child) = child {
        let spawned = SpawnedSpreadsheetProcess {
            process_id: child.id(),
            input: Box::new(std::io::sink()),
            output: Box::new(std::io::empty()),
            owner: SpreadsheetProcessOwner { child: Some(child) },
            #[cfg(coverage)]
            coverage_profile: None,
        };
        let result = attach_monitor(spawned, &OfficeWorkerConfig::new("/bin/sleep".into()));
        assert!(result.is_ok());
        if let Ok((mut spawned, monitor)) = result {
            assert!(monitor.is_some_and(|monitor| !monitor.finish()));
            spawned.owner.finish(GRACEFUL_SHUTDOWN_TIMEOUT);
        }
    }
}

#[test]
fn monitor_initialization_error_is_reported() {
    assert!(matches!(
        handle_monitor_result(
            &OfficeWorkerConfig::new("/bin/sleep".into()),
            Err(sysinfo::Error::Unsupported)
        ),
        Err(OfficeWorkerError::WorkerUnavailable { .. })
    ));
}

#[test]
fn monitor_failure_stops_real_child() {
    let child = std::process::Command::new("/bin/sleep").arg("5").spawn();
    assert!(child.is_ok());
    if let Ok(child) = child {
        let spawned = SpawnedSpreadsheetProcess {
            process_id: child.id(),
            input: Box::new(std::io::sink()),
            output: Box::new(std::io::empty()),
            owner: SpreadsheetProcessOwner { child: Some(child) },
            #[cfg(coverage)]
            coverage_profile: None,
        };
        let config = OfficeWorkerConfig::new("/bin/sleep".into());
        let error = OfficeWorkerError::unavailable(&config, "monitor failed".into());
        assert!(attach_monitor_result(spawned, Err(error)).is_err());
    }
}
