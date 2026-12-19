use super::{required_substring_index, required_substring_index_after};

pub(super) fn assert_window_settings_action_uses_apply_result()
-> Result<(), Box<dyn std::error::Error>> {
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join("window_keyboard.rs"),
    )?;
    assert_window_settings_body(&source)?;
    Ok(())
}

fn assert_window_settings_body(source: &str) -> Result<(), Box<dyn std::error::Error>> {
    let start = required_substring_index(
        source,
        "pub(super) fn apply_settings_action",
        "window_keyboard.rs should keep apply_settings_action",
    )?;
    let end = required_substring_index_after(
        source,
        start,
        "fn apply_settings_side_effect",
        "apply_settings_action should appear before apply_settings_side_effect",
    )?;
    let body = &source[start..end];
    assert_window_settings_contract(body);
    Ok(())
}

fn assert_window_settings_contract(body: &str) {
    let forbidden = [
        concat!("SettingsListAction", "::", "UpdateField"),
        concat!("StorybookSettingsField", "::", "from_id"),
        "field_id",
    ];
    let violations = forbidden
        .iter()
        .copied()
        .filter(|needle| body.contains(needle))
        .collect::<Vec<_>>();
    assert!(
        violations.is_empty(),
        "storybook regression gate: window settings action must consume StorybookSettingsApplyResult instead of decoding SettingsListAction, found {:?}",
        violations
    );
    assert!(
        body.contains("result.field"),
        "storybook regression gate: window settings action must use StorybookSettingsApplyResult.field"
    );
}

pub(super) fn assert_storybook_settings_action_uses_kdv_kuc_adapter()
-> Result<(), Box<dyn std::error::Error>> {
    let source_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let removed_module = source_root.join("settings_action_value.rs");
    assert!(
        !removed_module.exists(),
        "storybook regression gate: settings value conversion must stay inside settings action boundary"
    );

    let source = std::fs::read_to_string(source_root.join("settings_action.rs"))?;
    assert_settings_action_source(&source);
    Ok(())
}

fn assert_settings_action_source(source: &str) {
    let forbidden = [
        "KucSettingsAction",
        "KucSettingsUpdateAction",
        "KucSettingsToggleAction",
    ];
    let violations = forbidden
        .iter()
        .copied()
        .filter(|needle| source.contains(needle))
        .collect::<Vec<_>>();
    assert!(
        violations.is_empty(),
        "storybook regression gate: settings_action.rs must not depend on KDV-KUC settings wrapper, found {:?}",
        violations
    );
    assert!(
        source.contains("SettingsListAction::UpdateField"),
        "storybook regression gate: settings_action.rs must consume KUC settings update action"
    );
    assert!(
        source.contains("SettingsListAction::ToggleSection"),
        "storybook regression gate: settings_action.rs must consume KUC settings toggle action"
    );
}

pub(super) fn assert_sidebar_settings_content_height_uses_kuc_contract()
-> Result<(), Box<dyn std::error::Error>> {
    let source_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let removed_module = source_root.join("sidebar_content_height.rs");
    assert!(
        !removed_module.exists(),
        "storybook regression gate: settings content height must come from KUC SettingsList, not sidebar_content_height.rs"
    );

    let source = std::fs::read_to_string(source_root.join("sidebar.rs"))?;
    assert!(
        source.contains(".content_height()"),
        "storybook regression gate: sidebar settings height must call KUC SettingsList::content_height"
    );
    assert!(
        !source.contains("UiNode::from(list"),
        "storybook regression gate: sidebar settings height must not walk rendered UiNode"
    );
    Ok(())
}
