use super::*;

#[test]
fn interactive_mode_runs_until_window_close() -> Result<(), String> {
    let args = StorybookArgs::parse(["--interactive".to_string()])?;

    assert!(args.interactive);
    assert_eq!(0, args.frames);
    Ok(())
}

#[test]
fn clipboard_smoke_uses_headless_clipboard_check() -> Result<(), String> {
    let args = StorybookArgs::parse(["--clipboard-smoke".to_string()])?;

    assert!(args.clipboard_smoke);
    assert!(!args.interactive);
    Ok(())
}

#[test]
fn clipboard_keyboard_smoke_uses_headless_keyboard_copy_check() -> Result<(), String> {
    let args = StorybookArgs::parse(["--clipboard-keyboard-smoke".to_string()])?;

    assert!(args.clipboard_keyboard_smoke);
    assert!(!args.interactive);
    Ok(())
}

#[test]
fn clipboard_drag_smoke_uses_mouse_selection_copy_check() -> Result<(), String> {
    let args = StorybookArgs::parse(["--clipboard-drag-smoke".to_string()])?;

    assert!(args.clipboard_drag_smoke);
    assert!(!args.interactive);
    Ok(())
}
