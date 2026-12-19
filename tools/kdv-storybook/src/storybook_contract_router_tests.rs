use super::{module_sources, required_substring_index, required_substring_index_after};

fn router_source() -> std::io::Result<String> {
    module_sources(
        "mouse_host_action.rs",
        &[
            "mouse_host_action_hits_cache",
            "mouse_host_action_router",
            "mouse_host_action_router_targets",
            "mouse_host_action_viewport",
        ],
    )
}

pub(super) fn assert_mouse_click_uses_host_action_router() -> Result<(), Box<dyn std::error::Error>>
{
    let source = module_sources("mouse.rs", &["mouse_commands"])?;
    let start = required_substring_index(
        &source,
        "pub(crate) fn command_for_click",
        "mouse.rs should keep command_for_click",
    )?;
    let end = required_substring_index_after(
        &source,
        start,
        "pub(crate) fn command_label",
        "command_for_click should appear before command_label",
    )?;
    let body = &source[start..end];
    check_click_contract(&source, body);
    Ok(())
}

fn check_click_contract(source: &str, body: &str) {
    assert!(
        body.contains("StorybookHostActionRouter::for_window"),
        "storybook regression gate: click command routing must create one host action router"
    );
    assert!(
        !body.contains("StorybookHostActionHits::hits"),
        "storybook regression gate: click command routing must not fetch host action hits per handler"
    );
    assert!(
        source.contains("UiTextSpanAction"),
        "storybook regression gate: mouse.rs must consume KUC generic text span action"
    );
    assert!(
        source.contains("OpenLink"),
        "storybook regression gate: mouse.rs must route KUC generic link action"
    );
    assert!(
        !source.contains("KucLinkOpenAction"),
        "storybook regression gate: mouse.rs must not depend on KDV-KUC link wrapper"
    );
}

pub(super) fn assert_host_action_point_filter_stays_in_router()
-> Result<(), Box<dyn std::error::Error>> {
    let source_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let checked_files = [
        "mouse.rs",
        "mouse_commands.rs",
        "mouse_task.rs",
        "mouse_media.rs",
        "mouse_media_hit.rs",
        "mouse_accordion.rs",
        "mouse_cursor.rs",
    ];
    let mut violations = Vec::new();
    for file_name in checked_files {
        let source = std::fs::read_to_string(source_root.join(file_name))?;
        for needle in ["contains_point(", "router.hits()"] {
            if source.contains(needle) {
                violations.push(format!("{file_name}: contains `{needle}`"));
            }
        }
    }

    assert!(
        violations.is_empty(),
        "storybook regression gate: document action handlers must use StorybookHostActionRouter::hits_at, found {:?}",
        violations
    );

    check_router_filter(&router_source()?);
    Ok(())
}

fn check_router_filter(router_source: &str) {
    assert!(
        router_source.contains("pub(in crate::mouse) fn hits_at("),
        "storybook regression gate: host action point filtering must be centralized in StorybookHostActionRouter::hits_at"
    );
    assert!(
        !router_source.contains("fn hit_at("),
        "storybook regression gate: StorybookHostActionHits::hit_at must not reintroduce a parallel point-filter API"
    );
    assert!(
        !router_source.contains("contains_point("),
        "storybook regression gate: KDV router must delegate rendered host action point filtering to KUC"
    );
    assert!(
        router_source.contains("UiTreeSurfaceHost::hits_at("),
        "storybook regression gate: KDV router must use KUC surface host contract"
    );
}

pub(super) fn assert_runtime_handlers_use_preview_scene_target_lookup()
-> Result<(), Box<dyn std::error::Error>> {
    let source_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let checked_files = [
        "mouse.rs",
        "mouse_commands.rs",
        "mouse_cursor.rs",
        "mouse_task.rs",
        "mouse_media_hit.rs",
    ];
    let mut violations = Vec::new();
    for file_name in checked_files {
        let source = std::fs::read_to_string(source_root.join(file_name))?;
        if source.contains("scene.targets.iter()")
            || source.contains("scene\n            .targets")
            || source.contains("scene.target_for_node_id")
            || source.contains("scene.target_containing_point")
        {
            violations.push(file_name);
        }
    }

    assert!(
        violations.is_empty(),
        "storybook regression gate: document action handlers must use StorybookHostActionRouter target resolution instead of direct PreviewScene target lookup, found {:?}",
        violations
    );
    check_target_lookup(&router_source()?);
    let preview = module_sources(
        "preview_scene.rs",
        &["preview_scene_targets", "preview_scene_lookup"],
    )?;
    check_scene_index(&preview)
}

fn check_target_lookup(router_source: &str) {
    assert!(
        router_source.contains("pub(in crate::mouse) fn target_for_node_id("),
        "storybook regression gate: host action router must own document target lookup"
    );
    assert!(
        router_source.contains("fn viewport_node_hits")
            && router_source.contains(".viewport_node_hits("),
        "storybook regression gate: document hover must use KUC viewport node hit contract"
    );
    assert!(
        !router_source.contains("target_containing_point"),
        "storybook regression gate: document hover must not resolve document target from AST point hit-test"
    );
}

fn check_scene_index(preview_source: &str) -> Result<(), Box<dyn std::error::Error>> {
    let lookup_start = required_substring_index(
        preview_source,
        "pub fn target_for_node_id",
        "PreviewScene should keep target_for_node_id",
    )?;
    let lookup_end = required_substring_index_after(
        preview_source,
        lookup_start,
        "pub fn target_for_internal_anchor",
        "target_for_node_id should appear before target_for_internal_anchor",
    )?;
    let lookup_body = &preview_source[lookup_start..lookup_end];
    assert!(
        lookup_body.contains("target_lookup"),
        "storybook regression gate: target_for_node_id must use the scene target index"
    );
    assert!(
        !lookup_body.contains(".iter()"),
        "storybook regression gate: target_for_node_id must not scan scene.targets"
    );
    assert!(
        !preview_source.contains("hit_test_index")
            && !preview_source.contains("target_containing_point"),
        "storybook regression gate: PreviewScene must not keep AST point hit-test state for hover"
    );
    Ok(())
}
