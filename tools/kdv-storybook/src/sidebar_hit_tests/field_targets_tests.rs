use super::*;

pub(super) fn settings_update_field_at(
    fixtures: &[StorybookFixture],
    interaction: &ViewerInteractionConfig,
    target: StorybookSettingsHitTarget,
    height: usize,
) -> Option<String> {
    match SidebarHit::hit(
        target_canvas_x(&target),
        target_canvas_y(&target),
        request(fixtures, interaction, 0, height),
    ) {
        Some(SidebarHitResult::SettingsAction(SettingsListAction::UpdateField {
            field_id,
            ..
        })) => Some(field_id),
        _ => None,
    }
}

pub(super) fn settings_field_hit_at(
    fixtures: &[StorybookFixture],
    interaction: &ViewerInteractionConfig,
    pointer_x: f32,
    pointer_y: f32,
    height: usize,
) -> Option<SettingsValue> {
    match SidebarHit::hit(
        pointer_x,
        pointer_y,
        request(fixtures, interaction, 0, height),
    ) {
        Some(SidebarHitResult::SettingsAction(SettingsListAction::UpdateField {
            field_id,
            value,
        })) if field_id == "dark" => Some(value),
        _ => None,
    }
}

pub(super) fn settings_update_target(
    fixtures: &[StorybookFixture],
    interaction: &ViewerInteractionConfig,
    expected_field_id: &str,
    height: usize,
) -> StorybookSettingsHitTarget {
    let target = settings_field_target(fixtures, interaction, expected_field_id, height);
    assert!(
        matches!(
            &target.action,
            Some(SettingsListAction::UpdateField { field_id, .. })
                if field_id == expected_field_id
        ),
        "settings field target action missing: {expected_field_id}"
    );
    target
}

pub(super) fn settings_field_target(
    fixtures: &[StorybookFixture],
    interaction: &ViewerInteractionConfig,
    expected_field_id: &str,
    height: usize,
) -> StorybookSettingsHitTarget {
    let Some(target) =
        settings_field_target_option(fixtures, interaction, expected_field_id, height)
    else {
        return missing_settings_target(format!(
            "settings field target missing: {expected_field_id}"
        ));
    };
    target
}

pub(super) fn settings_field_target_option(
    fixtures: &[StorybookFixture],
    interaction: &ViewerInteractionConfig,
    expected_field_id: &str,
    height: usize,
) -> Option<StorybookSettingsHitTarget> {
    let _ = fixtures;
    StorybookSidebar::settings_field_hit_target(StorybookSettingsFieldHitRequest {
        scene: None,
        dark: true,
        interaction,
        typography: ViewerTypographyConfig::default(),
        settings_state: &Default::default(),
        width: sidebar_content_width(),
        height: sidebar_content_height(height),
        scroll: StorybookSidebarScroll::default(),
        field_id: expected_field_id,
    })
}

pub(super) fn settings_section_target(
    fixtures: &[StorybookFixture],
    interaction: &ViewerInteractionConfig,
    expected_section_id: &str,
    height: usize,
) -> StorybookSettingsHitTarget {
    let _ = fixtures;
    let Some(target) =
        StorybookSidebar::settings_section_hit_target(StorybookSettingsSectionHitRequest {
            scene: None,
            dark: true,
            interaction,
            typography: ViewerTypographyConfig::default(),
            settings_state: &Default::default(),
            width: sidebar_content_width(),
            height: sidebar_content_height(height),
            scroll: StorybookSidebarScroll::default(),
            section_id: expected_section_id,
        })
    else {
        return missing_settings_target(format!(
            "settings section target missing: {expected_section_id}"
        ));
    };
    target
}

pub(super) fn missing_settings_target(message: String) -> StorybookSettingsHitTarget {
    assert!(message.is_empty(), "{message}");
    StorybookSettingsHitTarget {
        left: 0.0,
        top: 0.0,
        right: 0.0,
        center_x: 0.0,
        center_y: 0.0,
        action: None,
    }
}

pub(super) fn missing_canvas_point(message: String) -> (f32, f32) {
    assert!(message.is_empty(), "{message}");
    (0.0, 0.0)
}
