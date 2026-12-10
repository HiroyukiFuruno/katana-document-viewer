use super::OfficeWorkerError;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

/// ひとつの文書のopenに割り当てる。複製したハンドルから同じopenを取り消せる。
#[derive(Clone, Debug, Default)]
pub struct OfficeWorkerCancellation(Arc<AtomicBool>);

impl OfficeWorkerCancellation {
    pub(super) const POLL_INTERVAL: Duration = Duration::from_millis(20);

    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub(super) fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    pub(super) fn check(&self) -> Result<(), OfficeWorkerError> {
        if self.is_cancelled() {
            return Err(OfficeWorkerError::EngineFailure {
                stage: "open_cancelled".to_owned(),
                message: "Office document open was cancelled".to_owned(),
            });
        }
        Ok(())
    }
}

impl OfficeWorkerError {
    #[must_use]
    pub fn is_open_cancelled(&self) -> bool {
        matches!(self, Self::EngineFailure { stage, .. } if stage == "open_cancelled")
    }
}
