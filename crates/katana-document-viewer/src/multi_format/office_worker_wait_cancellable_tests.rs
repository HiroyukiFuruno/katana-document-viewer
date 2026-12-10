use super::{after_wait_error, wait};
use crate::{OfficeWorkerCancellation, OfficeWorkerConfig, OfficeWorkerError};
use std::{process::Command, time::Duration};

#[test]
fn cancellable_wait_preserves_completion_and_deadline() -> std::io::Result<()> {
    let mut config = OfficeWorkerConfig::new("/bin/sleep".into());
    let token = OfficeWorkerCancellation::new();
    let mut successful = Command::new("/bin/sleep").arg("0").spawn()?;
    assert_eq!(wait(&mut successful, &config, &token), Ok(Some(0)));
    config.timeout = Duration::from_millis(30);
    let mut slow = Command::new("/bin/sleep").arg("20").spawn()?;
    assert_eq!(
        wait(&mut slow, &config, &token),
        Err(OfficeWorkerError::WorkerTimedOut)
    );
    assert!(slow.try_wait()?.is_some());
    Ok(())
}

#[test]
fn failed_wait_reaps_the_running_worker() -> std::io::Result<()> {
    let config = OfficeWorkerConfig::new("/bin/sleep".into());
    let mut child = Command::new("/bin/sleep").arg("20").spawn()?;
    let err = std::io::Error::other("cannot wait");
    assert!(matches!(after_wait_error(&mut child, &config, err),
        Err(OfficeWorkerError::WorkerUnavailable { reason, .. }) if reason == "cannot wait"));
    assert!(child.try_wait()?.is_some());
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn cancellable_wait_recovers_status_after_limit_race() -> std::io::Result<()> {
    let config = OfficeWorkerConfig::new("/bin/true".into());
    let mut child = Command::new("/bin/true").spawn()?;
    assert_eq!(
        after_wait_error(&mut child, &config, std::io::ErrorKind::NotFound.into()),
        Ok(Some(0))
    );
    Ok(())
}
