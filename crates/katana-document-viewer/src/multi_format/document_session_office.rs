use super::{
    DocumentSession, DocumentSessionRuntime, PagedDocumentSession, SpreadsheetDocumentSession,
};
use crate::{DocumentSessionError, OfficeDocumentFormat};

impl DocumentSession {
    /// 初回フレームを取得する前に閉じられる文書は、この入口で個別に取り消せる。
    pub fn open_office_with_cancellation(
        source: crate::OfficeDocumentSource,
        worker: crate::OfficeWorkerConfig,
        viewport: crate::DocumentViewport,
        cancellation: &crate::OfficeWorkerCancellation,
    ) -> Result<Self, DocumentSessionError> {
        cancellation.check()?;
        let identity = source.identity.clone();
        let mime = source.mime.clone();
        let runtime = cancellable_runtime(source, worker, viewport, cancellation)?;
        cancellation.check()?;
        Ok(Self::from_runtime(identity, mime, runtime))
    }

    /// ホスト指定のキャッシュから変換済みPDFを再利用し、通常のビューポートと操作を提供する。
    pub fn open_office_with_conversion_cache(
        source: crate::OfficeDocumentSource,
        worker: crate::OfficeWorkerConfig,
        viewport: crate::DocumentViewport,
        cache: crate::PersistentDocumentCache,
        cancellation: Option<&crate::OfficeWorkerCancellation>,
    ) -> Result<Self, crate::PersistentCacheError> {
        let identity = source.identity.clone();
        let mime = source.mime.clone();
        let office = crate::PersistentOfficeViewerSession::open_cancellable(
            source,
            worker,
            cache,
            cancellation,
        )?;
        let paged =
            PagedDocumentSession::from_office_session(office.into_static_session(), viewport);
        if let Some(token) = cancellation {
            token.check()?;
        }
        Ok(Self::from_runtime(
            identity,
            mime,
            DocumentSessionRuntime::Paged(Box::new(paged)),
        ))
    }
}

fn cancellable_runtime(
    source: crate::OfficeDocumentSource,
    worker: crate::OfficeWorkerConfig,
    viewport: crate::DocumentViewport,
    cancellation: &crate::OfficeWorkerCancellation,
) -> Result<DocumentSessionRuntime, DocumentSessionError> {
    let runtime = if source.format == OfficeDocumentFormat::Xlsx {
        let sheet =
            crate::SpreadsheetViewerSession::open_cancellable(source, worker, Some(cancellation))?;
        DocumentSessionRuntime::Spreadsheet(Box::new(SpreadsheetDocumentSession::from_session(
            sheet, viewport,
        )?))
    } else {
        let office = crate::OfficeStaticViewerSession::open_with_cancellation(
            source,
            worker,
            Some(cancellation),
        )?;
        DocumentSessionRuntime::Paged(Box::new(PagedDocumentSession::from_office_session(
            office, viewport,
        )))
    };
    Ok(runtime)
}
