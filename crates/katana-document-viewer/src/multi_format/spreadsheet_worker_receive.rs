use super::{
    OfficeWorkerError, RecvTimeoutError, SpreadsheetWorkerProcess, SpreadsheetWorkerResponse,
};
use std::time::Duration;
impl SpreadsheetWorkerProcess {
    pub(in crate::multi_format) fn receive_during_open(
        &mut self,
        cancellation: Option<&crate::OfficeWorkerCancellation>,
    ) -> Result<SpreadsheetWorkerResponse, OfficeWorkerError> {
        let start = std::time::Instant::now();
        let response = loop {
            let remaining = self.timeout.saturating_sub(start.elapsed());
            let wait = self.open_wait_interval(remaining, cancellation)?;
            match self.responses.recv_timeout(wait) {
                Err(RecvTimeoutError::Timeout) if start.elapsed() < self.timeout => continue,
                response => break response,
            }
        };
        match response {
            Ok(Ok(response)) => Self::response_or_error(response),
            Ok(Err(message)) => Err(OfficeWorkerError::protocol(message)),
            Err(RecvTimeoutError::Timeout) => {
                self.terminate_during_open()?;
                Err(OfficeWorkerError::WorkerTimedOut)
            }
            Err(RecvTimeoutError::Disconnected) => Err(self.disconnected_error()),
        }
    }

    fn open_wait_interval(
        &mut self,
        remaining: Duration,
        cancellation: Option<&crate::OfficeWorkerCancellation>,
    ) -> Result<Duration, OfficeWorkerError> {
        let wait = if let Some(token) = cancellation {
            if let Err(error) = token.check() {
                self.terminate_during_open()?;
                return Err(error);
            }
            remaining.min(crate::OfficeWorkerCancellation::POLL_INTERVAL)
        } else {
            remaining
        };
        Ok(wait)
    }

    fn terminate_during_open(&mut self) -> Result<(), OfficeWorkerError> {
        self.owner.terminate().map_err(termination_failure)
    }
}

fn termination_failure(message: String) -> OfficeWorkerError {
    OfficeWorkerError::EngineFailure {
        stage: "worker_termination".to_owned(),
        message,
    }
}

#[cfg(test)]
mod tests {
    use super::termination_failure;
    use crate::OfficeWorkerError;

    #[test]
    fn termination_failure_preserves_the_worker_error() {
        let error = termination_failure("wait failed".to_owned());
        assert!(
            matches!(error, OfficeWorkerError::EngineFailure { stage, message }
            if stage == "worker_termination" && message == "wait failed")
        );
    }
}
