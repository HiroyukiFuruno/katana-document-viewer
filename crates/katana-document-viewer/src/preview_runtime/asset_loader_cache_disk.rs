use super::{
    Path, PathBuf, PreviewDiagramAssetCache, PreviewDiagramAssetCacheKey,
    PreviewDiagramAssetCacheValue,
};
impl PreviewDiagramAssetCache {
    pub(crate) fn get_disk(
        root: &Path,
        key: &PreviewDiagramAssetCacheKey,
    ) -> Option<PreviewDiagramAssetCacheValue> {
        let path = key.cache_path(root);
        let svg = match std::fs::read(&path) {
            Ok(svg) => svg,
            Err(error) => {
                if error.kind() != std::io::ErrorKind::NotFound {
                    tracing::debug!(%error,path=%path.display(),"diagram cache read failed");
                }
                return None;
            }
        };
        if Self::is_svg(&svg) {
            return Some(PreviewDiagramAssetCacheValue { svg });
        }
        Self::remove_cache_file(&path);
        None
    }

    pub(crate) fn put_disk(root: &Path, key: &PreviewDiagramAssetCacheKey, svg: &[u8]) {
        if !Self::is_svg(svg) {
            return;
        }
        let path = key.cache_path(root);
        let parent = path.parent().unwrap_or(root);
        if let Err(error) = Self::publish_svg(parent, &path, svg) {
            tracing::debug!(%error,path=%path.display(),"diagram cache write failed");
        }
    }

    fn publish_svg(parent: &Path, path: &Path, svg: &[u8]) -> std::io::Result<()> {
        std::fs::create_dir_all(parent)?;
        let temp = Self::temp_path(path);
        let result = std::fs::write(&temp, svg).and_then(|()| std::fs::rename(&temp, path));
        if result.is_err() {
            Self::remove_cache_file(&temp);
        }
        result
    }

    pub(super) fn remove_cache_file(path: &Path) {
        /* WHY: 同じ失効エントリを別の読者が先に回収した場合も、削除の目的は達成済み。 */
        if let Err(error) = std::fs::remove_file(path)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            tracing::debug!(%error, path = %path.display(), "diagram cache file cleanup failed");
        }
    }

    pub(super) fn is_svg(svg: &[u8]) -> bool {
        std::str::from_utf8(svg).is_ok_and(|text| text.contains("<svg") && text.contains("</svg>"))
    }

    pub(super) fn temp_path(path: &Path) -> PathBuf {
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("diagram.svg");
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        path.with_file_name(format!("{name}.tmp.{}-{nanos}", std::process::id()))
    }
}
