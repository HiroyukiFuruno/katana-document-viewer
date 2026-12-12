use super::OfficeWorkerError;
use crate::multi_format::pdf_raster_worker_reader::BoundedReadError;

impl From<BoundedReadError> for OfficeWorkerError {
    fn from(error: BoundedReadError) -> Self {
        match error {
            BoundedReadError::Protocol { message } => Self::protocol(message),
            BoundedReadError::OutputLimitExceeded { actual, limit } => {
                Self::OutputLimitExceeded { actual, limit }
            }
        }
    }
}
