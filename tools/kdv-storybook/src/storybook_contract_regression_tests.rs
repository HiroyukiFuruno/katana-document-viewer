#[path = "storybook_contract_hover_tests.rs"]
mod hover;
#[path = "storybook_contract_router_tests.rs"]
mod router;
#[path = "storybook_contract_scan_tests.rs"]
mod scan;
#[path = "storybook_contract_settings_tests.rs"]
mod settings;
#[path = "storybook_contract_sidebar_tests.rs"]
mod sidebar;
#[path = "storybook_contract_sidebar_target_tests.rs"]
mod sidebar_target;
#[path = "storybook_contract_task_tests.rs"]
mod task;

#[test]
fn linux_ci_plantuml_pin_matches_krr_runtime() {
    let script = include_str!("../../../.github/scripts/install-linux-render-dependencies.sh");
    assert!(script.contains(&format!(
        "plantuml_version='{}'",
        katana_render_runtime::PLANTUML_JAR_VERSION
    )));
    assert!(script.contains(&format!(
        "plantuml_sha256='{}'",
        katana_render_runtime::PLANTUML_JAR_CHECKSUM
    )));
}

#[cfg(test)]
#[test]
fn no_reintroduced_manual_storybook_action_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let source_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    scan::check_sources(source_root)?;
    task::assert_no_manual_task_action_reconstruction()?;
    sidebar::assert_sidebar_tree_hover_uses_file_tree_target()?;
    sidebar_target::assert_sidebar_hit_preserves_file_tree_action()?;
    sidebar::assert_sidebar_settings_hover_uses_settings_hit_target()?;
    sidebar::assert_sidebar_settings_uses_kuc_interaction()?;
    sidebar_target::assert_interaction_matrix_sidebar_points_use_named_targets()?;
    sidebar_target::assert_sidebar_tests_use_named_kuc_targets()?;
    settings::assert_window_settings_action_uses_apply_result()?;
    settings::assert_storybook_settings_action_uses_kdv_kuc_adapter()?;
    settings::assert_sidebar_settings_content_height_uses_kuc_contract()?;
    hover::assert_frame_hover_uses_kuc_hover_surface_contract()?;
    hover::assert_accordion_click_uses_host_action_router()?;
    task::assert_media_hit_uses_kdv_kuc_media_action()?;
    router::assert_mouse_click_uses_host_action_router()?;
    router::assert_host_action_point_filter_stays_in_router()?;
    router::assert_runtime_handlers_use_preview_scene_target_lookup()?;
    hover::assert_document_hover_state_uses_single_resolution()?;
    hover::assert_storybook_keeps_diagram_fullscreen_overlay_only()?;
    Ok(())
}

// 分割先が実際に親モジュールから読み込まれることを確認してから検査する。
fn module_sources(entry: &str, children: &[&str]) -> std::io::Result<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let source = std::fs::read_to_string(root.join(entry))?;
    let mut combined = source.clone();
    for child in children {
        let filename = format!("{child}.rs");
        let path = format!("#[path = \"{filename}\"]");
        let mut lines = source.lines().map(str::trim);
        let found = lines.any(|line| line == path);
        let declared = lines
            .next()
            .is_some_and(|line| line.starts_with("mod ") && line.ends_with(';'));
        if !found || !declared {
            return Err(std::io::Error::other(format!(
                "{entry} must load {filename}"
            )));
        }
        combined.push('\n');
        combined.push_str(&std::fs::read_to_string(root.join(filename))?);
    }
    Ok(combined)
}

fn required_substring_index(
    source: &str,
    needle: &str,
    message: &str,
) -> Result<usize, Box<dyn std::error::Error>> {
    match source.find(needle) {
        Some(index) => Ok(index),
        None => Err(std::io::Error::other(message).into()),
    }
}

fn required_substring_index_after(
    source: &str,
    start: usize,
    needle: &str,
    message: &str,
) -> Result<usize, Box<dyn std::error::Error>> {
    required_substring_index(&source[start..], needle, message).map(|index| start + index)
}
