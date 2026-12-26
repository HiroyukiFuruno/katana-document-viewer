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
        let _guard = other
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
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
