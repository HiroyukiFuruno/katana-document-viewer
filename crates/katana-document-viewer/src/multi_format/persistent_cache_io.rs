use super::PersistentCacheError;
use std::io;

/// 永続キャッシュの I/O エラーを検出した処理。再試行の可否はホストが判断する。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PersistentCacheOperation {
    /// Office 変換・ページ描画ワーカーの探索と同一性の確認。
    WorkerCheck,
    /// 保存先の準備、同一性の確認、ロックの取得。
    DirectoryCheck,
    /// 変換結果・ページの読み出し、使用量の取得。
    Read,
    /// 変換結果・ページの保存。
    Write,
    /// 保存した成果物の削除。
    Clear,
    /// 実行中の描画エンジンの確認。
    EngineCheck,
}

#[derive(Debug, thiserror::Error)]
#[error("{operation:?}: {source}")]
struct CacheIo {
    operation: PersistentCacheOperation,
    source: io::Error,
}

impl PersistentCacheOperation {
    pub(super) fn context<T>(
        self,
        result: Result<T, impl Into<PersistentCacheError>>,
    ) -> Result<T, PersistentCacheError> {
        result.map_err(|error| match error.into() {
            PersistentCacheError::Io(error) => self.failure(error),
            other => other,
        })
    }

    fn failure(self, error: io::Error) -> PersistentCacheError {
        // 下位ライブラリのメッセージはパスを含み得るため、OS コードか種別から再構成する。
        let source = match error.raw_os_error() {
            Some(code) => io::Error::from_raw_os_error(code),
            None => error.kind().into(),
        };
        self.classified(source)
    }

    pub(super) fn with_message(self, message: &'static str) -> PersistentCacheError {
        self.classified(io::Error::other(message))
    }

    fn classified(self, source: io::Error) -> PersistentCacheError {
        let kind = source.kind();
        let detail = CacheIo {
            operation: self,
            source,
        };
        PersistentCacheError::Io(io::Error::new(kind, detail))
    }
}

impl PersistentCacheError {
    /// KDV が分類した I/O エラーだけに処理名を返す。
    /// `Io` 内の `kind()` は元の種別を保つ。OS コードは内部の原因に保持される。
    #[must_use]
    pub fn io_operation(&self) -> Option<PersistentCacheOperation> {
        let Self::Io(error) = self else {
            return None;
        };
        Some(error.get_ref()?.downcast_ref::<CacheIo>()?.operation)
    }
}

#[cfg(test)]
mod tests {
    use super::{PersistentCacheError, PersistentCacheOperation};
    use std::error::Error;
    use std::io;

    #[test]
    fn custom_io_messages_are_not_exposed() {
        let error = PersistentCacheOperation::WorkerCheck.failure(io::Error::new(
            io::ErrorKind::NotFound,
            "/private/path/document.pptx",
        ));
        assert_eq!(
            error.io_operation(),
            Some(PersistentCacheOperation::WorkerCheck)
        );
        assert!(
            matches!(&error, PersistentCacheError::Io(e) if e.kind() == io::ErrorKind::NotFound)
        );
        let mut cause = Some(&error as &dyn Error);
        while let Some(current) = cause {
            assert!(!format!("{current} {current:?}").contains("/private"));
            cause = current.source();
        }
    }

    #[test]
    fn worker_replacement_keeps_its_static_reason() {
        let reason = "office worker changed during conversion";
        let error = PersistentCacheOperation::WorkerCheck.with_message(reason);
        assert_eq!(
            error.io_operation(),
            Some(PersistentCacheOperation::WorkerCheck)
        );
        assert!(error.to_string().contains(reason));
        assert!(matches!(error, PersistentCacheError::Io(e) if e.kind() == io::ErrorKind::Other));
    }

    #[test]
    fn only_classified_errors_have_an_operation() {
        assert_eq!(PersistentCacheError::Corrupt.io_operation(), None);
        assert_eq!(
            PersistentCacheError::Io(io::Error::other("external")).io_operation(),
            None
        );
        let code = 2;
        let error = PersistentCacheOperation::Read.failure(io::Error::from_raw_os_error(code));
        let original = error
            .source()
            .and_then(Error::source)
            .and_then(|cause| cause.downcast_ref::<io::Error>());
        assert_eq!(original.and_then(io::Error::raw_os_error), Some(code));
    }
}
