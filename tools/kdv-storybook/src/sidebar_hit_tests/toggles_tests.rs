use super::*;

#[test]
fn sidebar_hit_selects_kuc_settings_toggle_field() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let target = settings_update_target(&fixtures, &interaction, "dark", 900);
    let hit = settings_field_hit_at(
        &fixtures,
        &interaction,
        target_canvas_x(&target),
        target_canvas_y(&target),
        900,
    );

    assert_eq!(Some(SettingsValue::Bool(false)), hit);
}

#[test]
fn sidebar_hit_selects_rendered_kuc_toggle_track_center() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let (x, y) = rendered_toggle_track_canvas_point(&fixtures, &interaction, 900);
    let hit = settings_field_hit_at(&fixtures, &interaction, x, y, 900);

    assert_eq!(Some(SettingsValue::Bool(false)), hit);
}

#[test]
fn sidebar_hit_selects_retina_rendered_kuc_toggle_track_center() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let (x, y) = rendered_toggle_track_canvas_point_at_scale(&fixtures, &interaction, 900, 2.0);
    let hit = settings_field_hit_at(&fixtures, &interaction, x, y, 900);

    assert_eq!(Some(SettingsValue::Bool(false)), hit);
}

#[test]
fn sidebar_hit_selects_rendered_kuc_toggle_host_action_rect() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let settings = StorybookSidebar::settings_list_for_hit_contract(
        crate::sidebar::SettingsListHitContractRequest {
            scene: None,
            dark: true,
            interaction: &interaction,
            typography: ViewerTypographyConfig::default(),
            settings_state: &Default::default(),
            preview_width: 1000,
            preview_height: 868,
        },
    );
    let (x, y) = rendered_host_action_canvas_point(&fixtures, &interaction, 900, |plan| {
        matches!(
            settings.action_from_host_plan(plan),
            Some(SettingsListAction::UpdateField { field_id, .. }) if field_id == "dark"
        )
    });
    let hit = settings_field_hit_at(&fixtures, &interaction, x, y, 900);

    assert_eq!(Some(SettingsValue::Bool(false)), hit);
}

#[test]
fn sidebar_hit_does_not_use_pre_search_box_settings_row_offsets() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let target = settings_section_target(&fixtures, &interaction, "display", 900);
    let hit = settings_field_hit_at(
        &fixtures,
        &interaction,
        target_canvas_x(&target),
        target_canvas_y(&target),
        900,
    );

    assert_eq!(None, hit);
}

#[test]
fn sidebar_hit_selects_kuc_settings_toggle_from_label_lane() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let target = settings_update_target(&fixtures, &interaction, "dark", 900);
    let hit = settings_field_hit_at(
        &fixtures,
        &interaction,
        sidebar_content_x() as f32 + target.left + 1.0,
        target_canvas_y(&target),
        900,
    );

    assert_eq!(Some(SettingsValue::Bool(false)), hit);
}

#[test]
fn sidebar_hit_selects_kuc_settings_toggle_from_control_lane() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let target = settings_update_target(&fixtures, &interaction, "dark", 900);
    let hit = settings_field_hit_at(
        &fixtures,
        &interaction,
        target_canvas_x(&target),
        target_canvas_y(&target),
        900,
    );

    assert_eq!(Some(SettingsValue::Bool(false)), hit);
}
