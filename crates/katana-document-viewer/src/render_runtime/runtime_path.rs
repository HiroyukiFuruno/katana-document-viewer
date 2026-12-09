use katana_render_runtime::{RenderError, RenderKind, RuntimePathResolver};
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

static RUNTIME_PATH_LOCK: Mutex<()> = Mutex::new(());

pub(crate) struct KrrRuntimePath;

impl KrrRuntimePath {
    pub(crate) fn resolve(kind: RenderKind) -> Result<PathBuf, RenderError> {
        let Some(env_name) = runtime_asset_override(kind) else {
            return RuntimePathResolver::resolve(kind, None);
        };
        if std::env::var_os(env_name).is_some() {
            return RuntimePathResolver::resolve(kind, None);
        }
        // 複数の初回描画が同じ KRR 埋込 asset を同時に展開すると、読込中のファイルが更新される。
        let _guard = runtime_path_guard(&RUNTIME_PATH_LOCK)?;
        let _file_guard = runtime_file_lock(&std::env::temp_dir())?;
        RuntimePathResolver::resolve(kind, None)
    }
}

fn runtime_asset_override(kind: RenderKind) -> Option<&'static str> {
    match kind {
        RenderKind::Mermaid => Some("MERMAID_JS"),
        RenderKind::Drawio => Some("DRAWIO_JS"),
        RenderKind::MathJax => Some("MATHJAX_JS"),
        RenderKind::PlantUml => None,
    }
}

fn runtime_path_guard(lock: &Mutex<()>) -> Result<MutexGuard<'_, ()>, RenderError> {
    lock.lock().map_err(|_| {
        RenderError::RuntimeResolution("KRR runtime asset initialization lock is poisoned".into())
    })
}

fn runtime_file_lock(temp: &Path) -> Result<File, RenderError> {
    let directory = temp.join("katana-render-runtime");
    std::fs::create_dir_all(&directory).map_err(runtime_lock_error)?;
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(directory.join("kdv-runtime-assets.lock"))
        .map_err(runtime_lock_error)?;
    file.lock().map_err(runtime_lock_error)?;
    Ok(file)
}

fn runtime_lock_error(error: std::io::Error) -> RenderError {
    RenderError::RuntimeResolution(format!("KRR runtime asset lock failed: {error}"))
}

#[cfg(test)]
mod tests {
    use super::{runtime_asset_override, runtime_file_lock, runtime_path_guard};
    use katana_render_runtime::RenderKind;
    use std::sync::{Arc, Mutex};

    #[test]
    fn runtime_asset_overrides_match_krr() {
        assert_eq!(
            runtime_asset_override(RenderKind::Mermaid),
            Some("MERMAID_JS")
        );
        assert_eq!(
            runtime_asset_override(RenderKind::Drawio),
            Some("DRAWIO_JS")
        );
        assert_eq!(
            runtime_asset_override(RenderKind::MathJax),
            Some("MATHJAX_JS")
        );
        assert_eq!(runtime_asset_override(RenderKind::PlantUml), None);
    }

    #[test]
    fn poisoned_initialization_lock_is_reported() {
        let lock = Arc::new(Mutex::new(()));
        let other = Arc::clone(&lock);
        let thread = std::thread::spawn(move || {
            let Ok(_guard) = other.lock() else { return };
            std::panic::resume_unwind(Box::new("intentional lock poisoning"));
        });
        assert!(thread.join().is_err());
        assert!(runtime_path_guard(&lock).is_err());
    }

    #[test]
    fn invalid_lock_directory_is_reported() -> Result<(), Box<dyn std::error::Error>> {
        let temp = tempfile::tempdir()?;
        let file = temp.path().join("not-a-directory");
        std::fs::write(&file, b"file")?;
        assert!(runtime_file_lock(&file).is_err());
        Ok(())
    }
}
