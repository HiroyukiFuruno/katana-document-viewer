use super::*;

#[test]
fn required_kuc_roles_reach_fixture_frame_pixels() -> Result<(), Box<dyn std::error::Error>> {
    let code_background_color = dark_theme_rgb("code-background")?;
    let table_row_color = dark_theme_rgb("table-row-background")?;
    let alert_warning_color = dark_theme_rgb("alert-warning")?;
    let quote_background_color = dark_theme_rgb("quote-background")?;
    let footnote_background_color = dark_theme_rgb("footnote-background")?;
    for case in fixture_cases(
        code_background_color,
        table_row_color,
        alert_warning_color,
        quote_background_color,
        footnote_background_color,
    ) {
        let rendered = render_fixture(case.fixture)?;
        for role in case.roles {
            assert!(
                count_role(rendered.scene.tree.root(), role.name) >= role.minimum_nodes,
                "{} missing role {}",
                case.fixture,
                role.name
            );
            assert!(
                count_pixels(&rendered.canvas, role.pixel_color) >= role.minimum_pixels,
                "{} role {} missing color #{:06x}",
                case.fixture,
                role.name,
                role.pixel_color
            );
        }
        if case.fixture == "katana/sample_basic.md" {
            assert!(
                has_syntax_pixel(rendered.scene.tree.root(), &rendered.canvas),
                "{} missing syntax-colored frame pixel",
                case.fixture
            );
        }
    }
    Ok(())
}

#[test]
fn katana_alert_nodes_keep_left_rule_style_in_storybook_path()
-> Result<(), Box<dyn std::error::Error>> {
    let rendered = render_fixture("katana/sample_basic.md")?;
    let alerts = collect_alert_nodes(rendered.scene.tree.root());
    assert!(alerts.len() >= 5, "sample_basic alert nodes missing");

    let alert_background = dark_theme_rgb("alert-background")?;
    assert_alert_token_reaches_scene(&alerts, "alert-note");
    assert_alert_token_reaches_scene(&alerts, "alert-tip");
    assert_alert_token_reaches_scene(&alerts, "alert-important");
    assert_alert_token_reaches_scene(&alerts, "alert-warning");
    assert_alert_token_reaches_scene(&alerts, "alert-caution");
    assert_alert_color_reaches_frame(&rendered.canvas, "alert-note")?;
    assert_alert_color_reaches_frame(&rendered.canvas, "alert-tip")?;
    assert_alert_color_reaches_frame(&rendered.canvas, "alert-important")?;
    assert_alert_color_reaches_frame(&rendered.canvas, "alert-warning")?;
    assert_alert_color_reaches_frame(&rendered.canvas, "alert-caution")?;

    for alert in alerts {
        let canvas = render_single_alert(alert)?;
        assert!(
            count_color(&canvas, alert_background) <= 4,
            "alert must not be rendered as a filled card: {}",
            alert.props().label
        );
    }
    Ok(())
}

#[test]
fn code_copy_control_does_not_render_blue_filled_button_in_storybook_frame()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture("katana/sample_basic.md");
    let scene = PreviewBuilder::default().build(
        &fixture,
        ViewerViewport {
            width: PREVIEW_WIDTH,
            height: PREVIEW_HEIGHT,
        },
        true,
        ViewerInteractionConfig::default(),
    )?;
    let hit = StorybookHostActionHits::hits(&scene, FRAME_WIDTH)
        .into_iter()
        .filter(|hit| hit.action.action_id == code_copy_action_id())
        .min_by_key(|hit| hit.rect.area())
        .ok_or_else(|| std::io::Error::other("missing code copy host action hit"))?;
    let frame_height = 900;
    let scroll_y = (hit.rect.y as f32 - 120.0).max(0.0);
    let canvas = render_scene_with_scroll(&fixture, &scene, frame_height, scroll_y);
    let area = StorybookPreviewArea::for_window(FRAME_WIDTH, frame_height, scroll_y);
    let x = area.x.saturating_add(hit.rect.x);
    let y = area
        .y
        .saturating_add((hit.rect.y as f32 - scroll_y).round().max(0.0) as usize);

    assert_eq!(
        0,
        count_color_in_rect(
            &canvas,
            KUC_DARK_SELECTION,
            x,
            y,
            hit.rect.width,
            hit.rect.height,
        ),
        "code copy control must not render the old filled blue button chrome"
    );
    Ok(())
}
