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

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn cancellable_wait_reports_an_externally_reaped_child() -> std::io::Result<()> {
    let config = OfficeWorkerConfig::new("/usr/bin/true".into());
    let token = OfficeWorkerCancellation::new();
    let mut child = Command::new("/usr/bin/true").spawn()?;
    let pid = libc::pid_t::try_from(child.id()).map_err(std::io::Error::other)?;
    let mut status = 0;
    // SAFETY: pid は直前に起動した子で、status は有効な書込み先。
    assert_eq!(unsafe { libc::waitpid(pid, &mut status, 0) }, pid);
    assert!(matches!(
        wait(&mut child, &config, &token),
        Err(OfficeWorkerError::WorkerUnavailable { .. })
    ));
    Ok(())
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn cancelled_wait_reports_failure_to_terminate_a_reaped_child() -> std::io::Result<()> {
    let config = OfficeWorkerConfig::new("/usr/bin/true".into());
    let token = OfficeWorkerCancellation::new();
    let mut child = Command::new("/usr/bin/true").spawn()?;
    let pid = libc::pid_t::try_from(child.id()).map_err(std::io::Error::other)?;
    let mut status = 0;
    // SAFETY: pid は直前に起動した子で、status は有効な書込み先。
    assert_eq!(unsafe { libc::waitpid(pid, &mut status, 0) }, pid);
    token.cancel();
    assert!(matches!(
        wait(&mut child, &config, &token),
        Err(OfficeWorkerError::WorkerUnavailable { .. })
    ));
    Ok(())
}
