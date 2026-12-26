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

fn component_source(entry: &str) -> std::io::Result<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let source = std::fs::read_to_string(root.join(entry))?;
    let prefix = format!("{}/", entry.trim_end_matches(".rs"));
    let modules: Vec<_> = source
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("#[path = \"")?
                .strip_suffix(".rs\"]")
        })
        .filter(|name| name.starts_with(&prefix))
        .collect();
    module_sources(entry, &modules)
}

fn window_mouse_source() -> std::io::Result<String> {
    module_sources(
        "window_mouse.rs",
        &[
            "window_mouse/pointer",
            "window_mouse/click",
            "window_mouse/document_hover",
            "window_mouse/sidebar_hover",
            "window_mouse/sidebar_surface",
            "window_mouse/file_tree",
        ],
    )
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

/* WHY: --exact は対象がゼロでも成功するため、実際のテストバイナリに問い合わせる。 */
#[test]
fn exact_score_recipes_select_registered_ignored_tests() -> Result<(), Box<dyn std::error::Error>> {
    let listing = std::process::Command::new(std::env::current_exe()?)
        .args(["--list", "--ignored"])
        .output()?;
    assert!(listing.status.success(), "{:?}", listing.status);
    let stdout = String::from_utf8(listing.stdout)?;
    let registered: std::collections::BTreeSet<_> = stdout
        .lines()
        .filter_map(|line| line.strip_suffix(": test"))
        .collect();
    for source in [
        include_str!("../../../just/quality.just"),
        include_str!("../../../just/storybook-score.just"),
    ] {
        let recipes = source
            .lines()
            .filter(|line| line.contains("-p kdv-storybook ") && line.contains("--exact"));
        let mut checked = false;
        for recipe in recipes {
            let selector = recipe
                .split_whitespace()
                .find(|part| part.contains("::"))
                .ok_or_else(|| format!("missing test name in {recipe}"))?;
            assert!(
                registered.contains(selector),
                "unknown score test: {selector}"
            );
            checked = true;
        }
        assert!(checked, "missing --exact score command");
    }
    Ok(())
}
