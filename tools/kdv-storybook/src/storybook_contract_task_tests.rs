pub(super) fn assert_no_manual_task_action_reconstruction() -> Result<(), Box<dyn std::error::Error>>
{
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join("mouse_task.rs"),
    )?;
    assert_task_source_contract(&source);
    assert_no_manual_task_context_menu_action_reconstruction()?;
    Ok(())
}

fn assert_task_source_contract(source: &str) {
    let checks = [
        concat!("task", "_control", "_action", "("),
        concat!("props", "()", ".", "interaction", ".", "value"),
        concat!("props", "()", ".", "context", "_menu"),
        concat!("fn ", "find", "_node"),
        concat!("Viewer", "Task", "State", "::", "from", "_marker"),
    ];
    let violations = checks
        .iter()
        .copied()
        .filter(|needle| source.contains(needle))
        .collect::<Vec<_>>();

    assert!(
        violations.is_empty(),
        "storybook regression gate: mouse_task.rs must consume KUC task action without walking UiNode props, found {:?}",
        violations
    );
    assert!(
        source.contains("UiTaskControlAction"),
        "storybook regression gate: mouse_task.rs must use KUC generic task action"
    );
    assert!(
        !source.contains("KucTaskControlAction"),
        "storybook regression gate: mouse_task.rs must not depend on KDV-KUC task wrapper"
    );
}

fn assert_no_manual_task_context_menu_action_reconstruction()
-> Result<(), Box<dyn std::error::Error>> {
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join("mouse_task_context_menu.rs"),
    )?;
    let checks = [
        "UiTaskMarker",
        "viewer_task_state_from_ui_marker",
        "UiTaskMarker::from_context_menu_item_id",
        "viewer_task_state_from_context_menu_item_id",
        "context_menu_item_id_from_marker",
        "context_menu_item_id_at",
    ];
    assert_context_menu_forbidden(&source, &checks);
    assert_context_menu_bridge(&source);
    Ok(())
}

fn assert_context_menu_forbidden(source: &str, checks: &[&str]) {
    let violations = checks
        .iter()
        .copied()
        .filter(|needle| source.contains(needle))
        .collect::<Vec<_>>();

    assert!(
        violations.is_empty(),
        "storybook regression gate: mouse_task_context_menu.rs must consume KUC typed context-menu action without item-id reconstruction, found {:?}",
        violations
    );
}

fn assert_context_menu_bridge(source: &str) {
    assert!(
        source.contains("context_menu_host_action_at")
            && source.contains("task_control_state_action"),
        "storybook regression gate: task context menu must consume KUC typed item action"
    );
    assert!(
        !source.contains("KucTaskContextMenuAction"),
        "storybook regression gate: task context menu must not depend on KDV-KUC wrapper"
    );
}

pub(super) fn assert_media_hit_uses_kdv_kuc_media_action() -> Result<(), Box<dyn std::error::Error>>
{
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("src")
            .join("mouse_media_hit.rs"),
    )?;
    assert_media_source_contract(&source);
    Ok(())
}

fn assert_media_source_contract(source: &str) {
    let forbidden = [
        concat!("Viewer", "Media", "Control", "Action"),
        concat!("media", "_control", "_from", "_host", "_action"),
        concat!("action", ".", "payload"),
        concat!("payload", ".", "as", "_str"),
    ];
    assert_media_forbidden(source, &forbidden);
    assert_media_bridge(source);
}

fn assert_media_forbidden(source: &str, forbidden: &[&str]) {
    let violations = forbidden
        .iter()
        .copied()
        .filter(|needle| source.contains(needle))
        .collect::<Vec<_>>();

    assert!(
        violations.is_empty(),
        "storybook regression gate: mouse_media_hit.rs must use KDV-KUC media action conversion instead of parsing host action payloads, found {:?}",
        violations
    );
}

fn assert_media_bridge(source: &str) {
    assert!(
        source.contains("StorybookMediaHostAction::from_host_action_plan"),
        "storybook regression gate: mouse_media_hit.rs must use Storybook media host action bridge"
    );
    assert!(
        !source.contains("KucMediaControlAction"),
        "storybook regression gate: mouse_media_hit.rs must not depend on KDV-KUC media wrapper"
    );
    assert!(
        source.contains(concat!("media", "_control", "_from", "_viewer", "_action")),
        "storybook regression gate: mouse_media_hit.rs must pass KDV-KUC converted action to ViewerCommandFactory::media_control_from_viewer_action"
    );
}
