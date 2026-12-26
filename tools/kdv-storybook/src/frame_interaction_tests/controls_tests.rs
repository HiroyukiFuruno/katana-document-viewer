use super::*;

#[test]
fn search_highlight_reaches_storybook_frame_pixels() -> Result<(), Box<dyn std::error::Error>> {
    let scene = FrameInteractionTestSupport::build_scene_with_search(
        "direct/sample.md",
        ViewerSearchEngine::state("Direct", Vec::new(), None),
    )?;
    let baseline = FrameInteractionTestSupport::build_scene_with_interaction(
        "direct/sample.md",
        ViewerInteractionConfig::default(),
    )?;
    let canvas = FrameInteractionTestSupport::render_scene("direct/sample.md", &scene);
    let baseline_canvas = FrameInteractionTestSupport::render_scene("direct/sample.md", &baseline);

    let [red, green, blue, _] = scene
        .theme
        .color("text-highlight-background")
        .ok_or("missing KUC text-highlight-background token")?;
    let token = u32::from(red) << 16 | u32::from(green) << 8 | u32::from(blue);
    let baseline_token_pixels = preview_color_count(&baseline_canvas, token);
    let highlighted_token_pixels = preview_color_count(&canvas, token);

    assert!(
        highlighted_token_pixels > baseline_token_pixels,
        "search highlight must add the bridged theme token: token={token:#08x} baseline={baseline_token_pixels} highlighted={highlighted_token_pixels}"
    );
    assert!(
        preview_diff_pixel_count(&baseline_canvas, &canvas) > 128,
        "native mark token must change visible preview pixels"
    );
    assert!(FrameInteractionTestSupport::preview_pixel_count(&canvas) > 512);
    Ok(())
}

#[test]
fn slideshow_mode_reaches_storybook_frame_pixels() -> Result<(), Box<dyn std::error::Error>> {
    let scene = FrameInteractionTestSupport::build_scene_with_mode(
        "katana/sample.md",
        ViewerMode::Slideshow,
    )?;
    let canvas = FrameInteractionTestSupport::render_scene("katana/sample.md", &scene);

    assert_eq!(ViewerMode::Slideshow, scene.mode);
    assert!(scene.slideshow_max_page > 0);
    assert!(FrameInteractionTestSupport::preview_pixel_count(&canvas) > 1024);
    Ok(())
}

#[test]
fn media_control_toggle_changes_scene_and_frame_pixels() -> Result<(), Box<dyn std::error::Error>> {
    let enabled = FrameInteractionTestSupport::build_scene_with_interaction(
        "direct/sample.md",
        ViewerInteractionConfig::default(),
    )?;
    let disabled = FrameInteractionTestSupport::build_scene_with_interaction(
        "direct/sample.md",
        ViewerInteractionConfig {
            image_controls_enabled: false,
            diagram_controls_enabled: false,
            ..ViewerInteractionConfig::default()
        },
    )?;
    let enabled_canvas = FrameInteractionTestSupport::render_scene("direct/sample.md", &enabled);
    let disabled_canvas = FrameInteractionTestSupport::render_scene("direct/sample.md", &disabled);

    assert!(action_count(enabled.tree.root(), "fullscreen") > 0);
    assert_eq!(0, action_count(disabled.tree.root(), "fullscreen"));
    assert!(preview_diff_pixel_count(&enabled_canvas, &disabled_canvas) > 128);
    Ok(())
}

#[test]
fn hover_highlight_reaches_storybook_frame_pixels() -> Result<(), Box<dyn std::error::Error>> {
    let scene = FrameInteractionTestSupport::build_scene_with_interaction(
        "katana/sample_basic.md",
        ViewerInteractionConfig::default(),
    )?;
    let target_id = scene
        .targets
        .first()
        .ok_or_else(|| std::io::Error::other("missing visible hover target"))?
        .node_id
        .0
        .clone();
    let normal = FrameInteractionTestSupport::render_scene("katana/sample_basic.md", &scene);
    let hovered = FrameInteractionTestSupport::render_scene_with_hover(
        "katana/sample_basic.md",
        &scene,
        &target_id,
    );

    assert!(preview_diff_pixel_count(&normal, &hovered) > 128);
    Ok(())
}
