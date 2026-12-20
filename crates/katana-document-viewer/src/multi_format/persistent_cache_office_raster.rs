use super::{
    CacheKey, CachedPage, PdfPageRenderRequest, PdfRenderedPage, PersistentCacheError,
    PersistentOfficeViewerSession,
};

impl PersistentOfficeViewerSession {
    pub fn render_item(
        &mut self,
        request: PdfPageRenderRequest,
    ) -> Result<(PdfRenderedPage, bool), PersistentCacheError> {
        let limits = crate::multi_format::PdfViewerLimits::strict();
        self.session.validate_cached_request(request)?;
        let revision = self.raster_revision()?;
        if let Some(page) = self.session.cached_rendered_item(request) {
            return Ok((page, true));
        }
        let key = CacheKey::page(
            &self.key,
            request.page_index,
            request.scale,
            &format!("{limits:?}:{revision}"),
        );
        if let Some(page) = CachedPage::load(&self.cache, &key, request, limits)? {
            self.session.restore_rendered_item(&page);
            return Ok((page, true));
        }
        self.raster_worker_revision = None;
        let page = self.session.render_item_with_worker(request)?;
        self.save_verified_page(&key, &page, &revision)?;
        self.raster_worker_revision = Some(revision);
        Ok((page, false))
    }

    fn save_verified_page(
        &self,
        key: &str,
        page: &PdfRenderedPage,
        revision: &str,
    ) -> Result<(), PersistentCacheError> {
        if revision
            != CacheKey::worker_digest(&self.cache, self.session.raster_worker_executable())?
        {
            return Err(std::io::Error::other("raster worker changed during rendering").into());
        }
        let _save = crate::multi_format::debug_trace::DebugTrace::start("office.page_save");
        CachedPage::save(&self.cache, key, page)
    }

    fn raster_revision(&mut self) -> Result<String, PersistentCacheError> {
        let revision =
            CacheKey::worker_digest(&self.cache, self.session.raster_worker_executable())?;
        if self.raster_worker_revision.as_deref() != Some(revision.as_str()) {
            self.session.clear_rendered_items();
            self.raster_worker_revision = Some(revision.clone());
        }
        Ok(revision)
    }
}
