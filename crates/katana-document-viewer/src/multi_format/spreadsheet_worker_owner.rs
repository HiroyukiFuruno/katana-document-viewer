use std::time::{Duration, Instant};

#[cfg(not(windows))]
pub(crate) struct SpreadsheetProcessOwner {
    pub(crate) child: Option<std::process::Child>,
}

#[cfg(not(windows))]
impl SpreadsheetProcessOwner {
    pub(crate) fn status(&mut self) -> Option<i64> {
        self.child
            .as_mut()
            .and_then(|child| child.try_wait().ok().flatten())
            .and_then(|status| status.code())
            .map(i64::from)
    }

    pub(crate) fn terminate(&mut self) -> Result<(), String> {
        if let Some(child) = self.child.as_mut() {
            child.kill().map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    pub(crate) fn finish(&mut self, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if self.status().is_some() {
                self.child = None;
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = self.terminate();
        if let Some(mut child) = self.child.take() {
            let _ = child.wait();
        }
    }
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::SpreadsheetProcessOwner;
    use std::time::Duration;

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    #[test]
    fn owner_reports_error_for_externally_reaped_child() -> Result<(), Box<dyn std::error::Error>> {
        let child = std::process::Command::new("/usr/bin/true").spawn()?;
        let pid = i32::try_from(child.id())?;
        let mut status = 0;
        // SAFETY: pid は直前に起動した子で、status は有効な書込み先。
        assert_eq!(unsafe { libc::waitpid(pid, &mut status, 0) }, pid);
        let mut owner = SpreadsheetProcessOwner { child: Some(child) };
        assert!(owner.terminate().is_err());
        Ok(())
    }

    #[test]
    fn owner_terminates_a_running_process_and_finishes_without_a_child()
    -> Result<(), Box<dyn std::error::Error>> {
        let child = std::process::Command::new("/bin/sleep").arg("20").spawn()?;
        let mut owner = SpreadsheetProcessOwner { child: Some(child) };
        owner.terminate()?;
        owner.finish(Duration::ZERO);
        assert!(owner.child.is_none());
        assert_eq!(owner.terminate(), Ok(()));
        owner.finish(Duration::ZERO);
        assert!(owner.child.is_none());
        Ok(())
    }

    #[test]
    fn owner_finishes_exited_and_forcibly_terminated_processes()
    -> Result<(), Box<dyn std::error::Error>> {
        let child = std::process::Command::new("/usr/bin/true").spawn()?;
        let mut exited = SpreadsheetProcessOwner { child: Some(child) };
        exited.finish(Duration::from_secs(1));
        assert!(exited.child.is_none());

        let child = std::process::Command::new("/bin/sleep").arg("5").spawn()?;
        let mut running = SpreadsheetProcessOwner { child: Some(child) };
        running.finish(Duration::ZERO);
        assert!(running.child.is_none());
        Ok(())
    }
}

#[cfg(windows)]
pub(crate) struct SpreadsheetProcessOwner {
    pub(crate) child: Option<rappct::LaunchedIo>,
}

#[cfg(windows)]
impl SpreadsheetProcessOwner {
    pub(crate) fn status(&mut self) -> Option<i64> {
        None
    }

    pub(crate) fn terminate(&mut self) -> Result<(), String> {
        if let Some(mut child) = self.child.take() {
            // jobを閉じてからprocess handleで終了を待ち、workspaceの削除と競合させない。
            drop(child.job_guard.take());
            child.wait(None).map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    pub(crate) fn finish(&mut self, timeout: Duration) {
        if let Some(child) = self.child.take() {
            let _ = child.wait(Some(timeout));
        }
    }
}
