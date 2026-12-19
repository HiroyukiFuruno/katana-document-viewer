pub(super) fn assert_sidebar_tree_hover_uses_file_tree_target()
-> Result<(), Box<dyn std::error::Error>> {
    let source = read_sidebar_source("window_mouse.rs")?;
    assert_sidebar_tree_hover_source(&source);
    Ok(())
}

fn read_sidebar_source(file_name: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join(file_name),
    )?)
}

fn assert_sidebar_tree_hover_source(source: &str) {
    let checks = [
        "StorybookSidebar::fixture_hovered_item_id",
        "StorybookSidebar::cursor_at",
        "StorybookSidebar::settings_hit_target",
        "sidebar_content_local_x",
        "sidebar_content_local_y",
        "fn update_sidebar_tree_hover(",
        "fn update_sidebar_settings_hover(",
        "fn sidebar_tree_hovered_item_id(",
        "fn sidebar_settings_hovered_node_id(",
    ];
    let violations = checks
        .iter()
        .copied()
        .filter(|needle| source.contains(needle))
        .collect::<Vec<_>>();

    assert!(
        violations.is_empty(),
        "storybook regression gate: window_mouse.rs must resolve sidebar action/cursor/hover through SidebarHit::interaction, found {:?}",
        violations
    );
    assert_sidebar_hover_resolver(source);
}

fn assert_sidebar_hover_resolver(source: &str) {
    assert!(
        source.contains("sidebar_interaction_for_canvas_point"),
        "storybook regression gate: window_mouse.rs must keep a single sidebar interaction resolver"
    );
    assert!(
        source.contains("fn update_sidebar_hover("),
        "storybook regression gate: window_mouse.rs must update sidebar tree/settings hover from one resolved interaction"
    );
}

pub(super) fn assert_sidebar_settings_hover_uses_settings_hit_target()
-> Result<(), Box<dyn std::error::Error>> {
    let source = read_sidebar_source("window_mouse.rs")?;
    let checks = [
        concat!("settings", "_hit", "_targets"),
        "StorybookSettingsHitRequest",
        "StorybookSidebar::settings_hit",
        "StorybookSidebar::settings_hit_target",
    ];
    let violations = checks
        .iter()
        .copied()
        .filter(|needle| source.contains(needle))
        .collect::<Vec<_>>();

    assert!(
        violations.is_empty(),
        "storybook regression gate: window_mouse.rs must not own SettingsList hit-test routing, found {:?}",
        violations
    );
    Ok(())
}

pub(super) fn assert_sidebar_settings_uses_kuc_interaction()
-> Result<(), Box<dyn std::error::Error>> {
    let sidebar_hit_source = read_sidebar_source("sidebar_hit.rs")?;
    let sidebar_source = read_sidebar_source("sidebar.rs")?;
    let sidebar_support_source = read_sidebar_source("sidebar_test_support.rs")?;
    assert_sidebar_hit_interaction(&sidebar_hit_source);
    assert_sidebar_support_interaction(&sidebar_source, &sidebar_support_source);
    Ok(())
}

fn assert_sidebar_hit_interaction(sidebar_hit_source: &str) {
    let forbidden = [
        "FileTreeHitTestInput",
        "SettingsListHitTestInput",
        "interaction_for_hit",
        "hit_target_with_state",
        "settings_host_action_hits_at",
        "file_tree_host_action_hits_at",
        "fixture_host_action_target",
    ];
    let violations = forbidden
        .iter()
        .copied()
        .filter(|needle| sidebar_hit_source.contains(needle))
        .collect::<Vec<_>>();
    assert!(
        violations.is_empty(),
        "storybook regression gate: sidebar_hit.rs must not route KUC FileTree/SettingsList through separate analytic hit-test contracts, found {:?}",
        violations
    );
    assert!(
        sidebar_hit_source.contains("UiTreeSurfaceHost")
            && sidebar_hit_source.contains("host_action_hits")
            && sidebar_hit_source.contains("FileTree::action_from_host_plan")
            && sidebar_hit_source.contains("self.settings_list.action_from_host_plan"),
        "storybook regression gate: sidebar_hit.rs must resolve runtime clicks from rendered KUC host action rects"
    );
}

fn assert_sidebar_support_interaction(sidebar_source: &str, sidebar_support_source: &str) {
    let sidebar_forbidden = [
        concat!("FileTree::", "hit_target", "_for_item", "_with_state"),
        concat!("list.", "hit_target_for_field"),
        concat!("list.", "hit_target_for_section"),
    ];
    let sidebar_violations = [
        ("sidebar.rs", sidebar_source),
        ("sidebar_test_support.rs", sidebar_support_source),
    ]
    .iter()
    .flat_map(|(file_name, source)| {
        sidebar_forbidden
            .iter()
            .copied()
            .filter(|needle| source.contains(needle))
            .map(|needle| format!("{file_name}: {needle}"))
            .collect::<Vec<_>>()
    })
    .collect::<Vec<_>>();
    assert!(
        sidebar_violations.is_empty(),
        "storybook regression gate: sidebar.rs test helpers must not use KUC analytic hit-target helpers, found {:?}",
        sidebar_violations
    );
    assert_sidebar_support_host_actions(sidebar_support_source);
}

fn assert_sidebar_support_host_actions(sidebar_support_source: &str) {
    assert!(
        sidebar_support_source.contains("host_action_hit")
            && sidebar_support_source.contains("UiTreeStorybookHost")
            && sidebar_support_source.contains("FileTree::action_from_host_plan")
            && sidebar_support_source.contains("list.action_from_host_plan"),
        "storybook regression gate: sidebar test support must derive points from rendered KUC host action rects"
    );
}
