use super::*;

#[test]
fn slideshow_screenshot_smoke_writes_requested_output_path() -> Result<(), String> {
    let args = StorybookArgs::parse([
        "--slideshow-screenshot-smoke".to_string(),
        "--screenshot-output".to_string(),
        "target/example-slideshow.png".to_string(),
    ])?;

    assert!(args.slideshow_screenshot_smoke);
    assert_eq!(
        std::path::Path::new("target/example-slideshow.png"),
        args.screenshot_output
    );
    Ok(())
}

#[test]
fn window_slideshow_screenshot_smoke_writes_requested_output_path() -> Result<(), String> {
    let args = StorybookArgs::parse([
        "--window-slideshow-screenshot-smoke".to_string(),
        "--screenshot-output".to_string(),
        "target/example-window-slideshow.png".to_string(),
    ])?;

    assert!(args.window_slideshow_screenshot_smoke);
    assert_eq!(
        std::path::Path::new("target/example-window-slideshow.png"),
        args.screenshot_output
    );
    Ok(())
}

#[test]
fn window_diagram_screenshot_smoke_writes_requested_output_path() -> Result<(), String> {
    let args = StorybookArgs::parse([
        "--window-diagram-screenshot-smoke".to_string(),
        "--screenshot-output".to_string(),
        "target/example-window-diagram.png".to_string(),
    ])?;

    assert!(args.window_diagram_screenshot_smoke);
    assert_eq!(
        std::path::Path::new("target/example-window-diagram.png"),
        args.screenshot_output
    );
    Ok(())
}

#[test]
fn window_sidebar_screenshot_smoke_writes_requested_output_path() -> Result<(), String> {
    let args = StorybookArgs::parse([
        "--window-sidebar-screenshot-smoke".to_string(),
        "--screenshot-output".to_string(),
        "target/example-window-sidebar.png".to_string(),
    ])?;

    assert!(args.window_sidebar_screenshot_smoke);
    assert_eq!(
        std::path::Path::new("target/example-window-sidebar.png"),
        args.screenshot_output
    );
    Ok(())
}
