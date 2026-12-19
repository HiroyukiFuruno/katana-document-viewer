pub(super) fn assert_sidebar_hit_preserves_file_tree_action()
-> Result<(), Box<dyn std::error::Error>> {
    let source = read_sidebar_target_source("sidebar_hit.rs")?;
    assert_sidebar_hit_action_source(&source);
    Ok(())
}

fn read_sidebar_target_source(file_name: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join(file_name),
    )?)
}

fn assert_sidebar_hit_action_source(source: &str) {
    let forbidden = [
        concat!("SidebarHitResult", "::", "Fixture"),
        concat!("position", "(|fixture|"),
        concat!("fixture", ".", "label", " ==", " file_id"),
    ];
    let violations = forbidden
        .iter()
        .copied()
        .filter(|needle| source.contains(needle))
        .collect::<Vec<_>>();
    assert!(
        violations.is_empty(),
        "storybook regression gate: sidebar hit-test must preserve KUC FileTreeAction until window state boundary, found {:?}",
        violations
    );
    assert_sidebar_hit_action_rects(source);
}

fn assert_sidebar_hit_action_rects(source: &str) {
    assert!(
        source.contains("UiTreeSurfaceHost")
            && source.contains("host_action_hits")
            && source.contains("FileTree::action_from_host_plan"),
        "storybook regression gate: sidebar hit-test must resolve file clicks through rendered KUC host action rects"
    );
    assert!(
        source.contains("self.settings_list.action_from_host_plan"),
        "storybook regression gate: sidebar hit-test must resolve settings clicks through rendered KUC host action rects"
    );
    assert!(
        source.contains(concat!("SidebarHitResult", "::", "FileTree")),
        "storybook regression gate: SidebarHitResult must carry KUC FileTreeAction"
    );
}

pub(super) fn assert_interaction_matrix_sidebar_points_use_named_targets()
-> Result<(), Box<dyn std::error::Error>> {
    let source = read_sidebar_target_source("window/interaction_matrix_support.rs")?;
    assert_interaction_matrix_source(&source);
    Ok(())
}

fn assert_interaction_matrix_source(source: &str) {
    let forbidden = [
        concat!("settings", "_hit", "_targets"),
        concat!("Storybook", "Settings", "Targets", "Request"),
        concat!("Settings", "List", "Action"),
        concat!("Sidebar", "Hit"),
        "for y in 0..",
    ];
    let violations = forbidden
        .iter()
        .copied()
        .filter(|needle| source.contains(needle))
        .collect::<Vec<_>>();

    assert!(
        violations.is_empty(),
        "storybook regression gate: interaction matrix must use rendered KUC sidebar action points instead of scanning hit targets, found {:?}",
        violations
    );
    assert_interaction_matrix_named_points(source);
}

fn assert_interaction_matrix_named_points(source: &str) {
    assert!(
        source.contains(concat!("settings", "_field", "_canvas", "_point")),
        "storybook regression gate: interaction matrix must use StorybookSidebar::settings_field_canvas_point"
    );
    assert!(
        source.contains(concat!(
            "fixture", "_canvas", "_point", "_for", "_item", "_id"
        )),
        "storybook regression gate: interaction matrix must use StorybookSidebar::fixture_canvas_point_for_item_id"
    );
}

pub(super) fn assert_sidebar_tests_use_named_kuc_targets() -> Result<(), Box<dyn std::error::Error>>
{
    let sidebar_source = read_sidebar_target_source("sidebar.rs")?;
    let sidebar_hit_source = read_sidebar_target_source("sidebar_hit.rs")?;
    let window_tests_source = read_sidebar_target_source("window_tests.rs")?;
    let sidebar_hit_tests_source = read_sidebar_target_source("sidebar_hit_tests.rs")?;
    assert_named_target_sources(
        &sidebar_source,
        &sidebar_hit_source,
        &window_tests_source,
        &sidebar_hit_tests_source,
    );
    Ok(())
}

fn assert_named_target_sources(
    sidebar_source: &str,
    sidebar_hit_source: &str,
    window_tests_source: &str,
    sidebar_hit_tests_source: &str,
) {
    assert_named_target_source_group(
        "sidebar.rs",
        sidebar_source,
        &[
            concat!("settings", "_hit", "_targets"),
            concat!("Storybook", "Settings", "Targets", "Request"),
        ],
    );
    assert_named_target_source_group(
        "sidebar_hit.rs",
        sidebar_hit_source,
        &[concat!("fixture", "_index")],
    );
    assert_named_target_source_group(
        "window_tests.rs",
        window_tests_source,
        &[concat!("settings", "_hit", "_targets"), "for y in 0.."],
    );
    assert_sidebar_hit_test_targets(sidebar_hit_tests_source);
}

fn assert_sidebar_hit_test_targets(source: &str) {
    assert_named_target_source_group(
        "sidebar_hit_tests.rs",
        source,
        &[concat!("settings", "_hit", "_targets"), "for y in 0.."],
    );
}

fn assert_named_target_source_group(file_name: &str, source: &str, needles: &[&str]) {
    let violations = needles
        .iter()
        .copied()
        .filter(|needle| source.contains(needle))
        .map(|needle| format!("{file_name}: {needle}"))
        .collect::<Vec<_>>();

    assert!(
        violations.is_empty(),
        "storybook regression gate: sidebar tests must use rendered KUC host action targets\n{}",
        violations.join("\n")
    );
}
