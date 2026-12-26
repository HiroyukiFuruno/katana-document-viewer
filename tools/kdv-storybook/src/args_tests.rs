use super::StorybookArgs;

#[test]
fn live_dark_toggle_point_can_be_printed_for_acceptance_click() -> Result<(), String> {
    let args = StorybookArgs::parse(["--print-live-dark-toggle-point".to_string()])?;

    assert!(args.print_live_dark_toggle_point);
    assert!(!args.interactive);
    Ok(())
}

#[test]
fn live_acceptance_artifact_writes_dark_and_light_outputs() -> Result<(), String> {
    let args = StorybookArgs::parse([
        "--live-acceptance-artifact".to_string(),
        "--screenshot-output".to_string(),
        "target/acceptance/dark.png".to_string(),
        "--light-screenshot-output".to_string(),
        "target/acceptance/light.png".to_string(),
    ])?;

    assert!(args.live_acceptance_artifact);
    assert!(!args.interactive);
    assert_eq!(
        std::path::Path::new("target/acceptance/dark.png"),
        args.screenshot_output
    );
    assert_eq!(
        std::path::Path::new("target/acceptance/light.png"),
        args.light_screenshot_output
    );
    Ok(())
}

#[test]
fn window_size_arguments_override_default_window_size() -> Result<(), String> {
    let args = StorybookArgs::parse([
        "--width".to_string(),
        "2048".to_string(),
        "--height".to_string(),
        "1496".to_string(),
    ])?;

    assert_eq!(2048, args.width);
    assert_eq!(1496, args.height);
    Ok(())
}

#[test]
fn diagram_smoke_fixture_can_target_standalone_drawio() -> Result<(), String> {
    let args = StorybookArgs::parse([
        "--window-diagram-screenshot-smoke".to_string(),
        "--diagram-smoke-fixture".to_string(),
        "katana/drawio/basic/03-basic-flow.drawio".to_string(),
    ])?;

    assert!(args.window_diagram_screenshot_smoke);
    assert_eq!(
        "katana/drawio/basic/03-basic-flow.drawio",
        args.diagram_smoke_fixture
    );
    Ok(())
}

#[path = "args_tests/clipboard_tests.rs"]
mod clipboard;

#[path = "args_tests/text_capture_tests.rs"]
mod text_capture;

#[path = "args_tests/media_capture_tests.rs"]
mod media_capture;
