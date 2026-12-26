use super::*;

#[test]
fn scaled_frame_keeps_logical_size_and_uses_physical_buffer() {
    let fixture = FrameFeatureTestSupport::fixture("katana/sample_basic.md");
    let canvas = StorybookFrameRenderer::render_scaled(
        FrameRenderRequest {
            width: FRAME_WIDTH,
            height: 720,
            fixtures: &[fixture],
            selected_index: 0,
            scene: None,
            scroll_y: 0.0,
            sidebar_scroll: Default::default(),
            file_tree_state: Default::default(),
            settings_state: &Default::default(),
            dark: true,
            interaction: &ViewerInteractionConfig::default(),
            typography: Default::default(),
            last_command_label: "none",
            task_context_menu: None,
            hovered_node_id: None,
            hovered_action_node_id: None,
            animation_phase: 0,
        },
        2.0,
    );

    assert_eq!(FRAME_WIDTH, canvas.logical_width());
    assert_eq!(720, canvas.logical_height());
    assert_eq!(FRAME_WIDTH * 2, canvas.width());
    assert_eq!(1440, canvas.height());
}

#[test]
fn katana_feature_matrix_reaches_storybook_frame_pixels() -> Result<(), Box<dyn std::error::Error>>
{
    let table_row_color = FrameFeatureTestSupport::dark_theme_rgb("table-row-background")?;
    let alert_warning_color = FrameFeatureTestSupport::dark_theme_rgb("alert-warning")?;
    let border_color = FrameFeatureTestSupport::dark_theme_rgb("border")?;
    let quote_background_color = FrameFeatureTestSupport::dark_theme_rgb("quote-background")?;
    let footnote_background_color = FrameFeatureTestSupport::dark_theme_rgb("footnote-background")?;
    for case in FrameFeatureTestSupport::feature_pixel_cases(
        table_row_color,
        alert_warning_color,
        border_color,
        quote_background_color,
        footnote_background_color,
    ) {
        let rendered = FrameFeatureTestSupport::render_fixture_with_scene(case.fixture)?;

        assert!(
            FrameFeatureTestSupport::preview_content_pixel_count(&rendered.canvas)
                >= case.minimum_preview_pixels,
            "{}",
            case.fixture
        );
        assert!(
            rendered.scene.image_surface_count >= case.minimum_image_surfaces,
            "{}",
            case.fixture
        );
        for color in case.required_colors {
            assert!(
                FramePreviewPixels::count_color(&rendered.canvas, color) > 0,
                "{} missing #{color:06x}",
                case.fixture
            );
        }
    }
    Ok(())
}

#[test]
fn direct_media_frames_cover_all_supported_visual_inputs() -> Result<(), Box<dyn std::error::Error>>
{
    for path in FrameFeatureTestSupport::direct_visual_fixtures() {
        let rendered = FrameFeatureTestSupport::render_fixture_with_scene(path)?;

        assert!(rendered.scene.image_surface_count > 0, "{path}");
        assert_eq!(0, rendered.scene.failed_asset_count, "{path}");
        assert!(
            FrameFeatureTestSupport::preview_content_pixel_count(&rendered.canvas) > 256,
            "{path}"
        );
    }
    Ok(())
}

#[test]
fn direct_svg_reaches_storybook_frame_as_retina_image_surface()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = FrameFeatureTestSupport::fixture("direct/kdv-icon.svg");
    let scene = PreviewBuilder::default().build(
        &fixture,
        ViewerViewport {
            width: PREVIEW_WIDTH,
            height: PREVIEW_HEIGHT,
        },
        true,
        ViewerInteractionConfig::default(),
    )?;
    let image = FrameFeatureTestSupport::first_image_surface(scene.tree.root())
        .ok_or("svg image missing")?;

    assert_eq!(200, image.props().image_surface.content_scale);
    assert_eq!(192, image.props().image_surface.width);
    assert_eq!(192, image.props().image_surface.height);

    let canvas = StorybookFrameRenderer::render_scaled(
        FrameRenderRequest {
            width: FRAME_WIDTH,
            height: 720,
            fixtures: &[fixture],
            selected_index: 0,
            scene: Some(&scene),
            scroll_y: 0.0,
            sidebar_scroll: Default::default(),
            file_tree_state: Default::default(),
            settings_state: &Default::default(),
            dark: true,
            interaction: &ViewerInteractionConfig::default(),
            typography: Default::default(),
            last_command_label: "none",
            task_context_menu: None,
            hovered_node_id: None,
            hovered_action_node_id: None,
            animation_phase: 0,
        },
        2.0,
    );

    assert_eq!(FRAME_WIDTH * 2, canvas.width());
    assert_eq!(720 * 2, canvas.height());
    assert!(FrameFeatureTestSupport::preview_content_pixel_count(&canvas) > 512);
    Ok(())
}
