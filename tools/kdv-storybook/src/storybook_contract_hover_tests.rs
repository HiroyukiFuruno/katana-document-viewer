use super::module_sources;

pub(super) fn assert_document_hover_state_uses_single_resolution()
-> Result<(), Box<dyn std::error::Error>> {
    let source_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let window_source = super::window_mouse_source()?;
    let forbidden_window_helpers = [
        "hovered_node_for_window",
        "hovered_action_node_for_window",
        "hovered_node_for_canvas_point",
        "hovered_action_node_for_canvas_point",
    ];
    let window_violations = forbidden_window_helpers
        .iter()
        .copied()
        .filter(|needle| window_source.contains(needle))
        .collect::<Vec<_>>();
    assert!(
        window_violations.is_empty(),
        "storybook regression gate: document hover must be resolved as one hover state, found {:?}",
        window_violations
    );
    assert!(
        window_source.contains("cached_document_hover_state_for_canvas_point"),
        "storybook regression gate: window hover must use a cached single document hover state resolver"
    );

    check_cursor(&std::fs::read_to_string(
        source_root.join("mouse_cursor.rs"),
    )?);
    Ok(())
}

fn check_cursor(cursor_source: &str) {
    let router_count = cursor_source
        .match_indices("StorybookHostActionRouter::for_window")
        .count();
    assert_eq!(
        1, router_count,
        "storybook regression gate: mouse_cursor.rs must create one host action router through hover_state_for_hover"
    );
    for needle in ["host_action_hit", "host_action_cursor"] {
        assert!(
            !cursor_source.contains(needle),
            "storybook regression gate: mouse_cursor.rs must not keep parallel `{needle}` helpers"
        );
    }
}

pub(super) fn assert_frame_hover_uses_kuc_hover_surface_contract()
-> Result<(), Box<dyn std::error::Error>> {
    let source = module_sources(
        "frame.rs",
        &[
            "frame_cache",
            "frame_geometry",
            "frame_header",
            "frame_menu",
            "frame_preview",
            "frame_render",
            "frame_scroll",
            "frame_sidebar",
        ],
    )?;
    let forbidden = ["KucViewerHoverSurface"];
    let violations = forbidden
        .iter()
        .copied()
        .filter(|needle| source.contains(needle))
        .collect::<Vec<_>>();

    assert!(
        violations.is_empty(),
        "storybook regression gate: frame hover must not depend on KDV-KUC hover wrapper, found {:?}",
        violations
    );
    assert!(
        source.contains("with_hover_surface_for_node_id")
            && source.contains("with_hovered_node_id"),
        "storybook regression gate: frame hover must stage KUC hover surface through UiTree contract"
    );
    assert!(
        !source.contains("StorybookFrameHover::draw_at"),
        "storybook regression gate: frame hover must not draw a KDV-side overlay"
    );
    Ok(())
}

pub(super) fn assert_accordion_click_uses_host_action_router()
-> Result<(), Box<dyn std::error::Error>> {
    let source_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let window_source = std::fs::read_to_string(source_root.join("window_accordion.rs"))?;
    assert!(
        window_source.contains("StorybookMouseAccordion::toggle_for_click"),
        "storybook regression gate: window accordion click must use StorybookMouseAccordion"
    );
    assert!(
        !window_source.contains("accordion_open_overrides.insert"),
        "storybook regression gate: window accordion click must not write accordion overrides directly"
    );
    assert!(
        !window_source.contains("!hit.open"),
        "storybook regression gate: window accordion click must not synthesize requested accordion state"
    );

    let cursor_source = std::fs::read_to_string(source_root.join("mouse_cursor.rs"))?;
    assert!(
        !cursor_source.contains("accordion_toggle_for_click"),
        "storybook regression gate: mouse_cursor.rs must not own accordion click routing"
    );

    let accordion_source = std::fs::read_to_string(source_root.join("mouse_accordion.rs"))?;
    check_accordion(&accordion_source);
    Ok(())
}

fn check_accordion(accordion_source: &str) {
    assert!(
        accordion_source.contains("StorybookHostActionRouter::for_window"),
        "storybook regression gate: accordion click must create one host action router"
    );
    assert!(
        accordion_source.contains("accordion_toggle_action"),
        "storybook regression gate: accordion click must consume KUC generic accordion toggle action"
    );
    assert!(
        !accordion_source.contains("ToggleAccordion"),
        "storybook regression gate: accordion click must not destructure KUC action payload"
    );
    assert!(
        !accordion_source.contains("!open"),
        "storybook regression gate: accordion click must not synthesize requested accordion state"
    );
    assert!(
        !accordion_source.contains("KucAccordionToggleAction"),
        "storybook regression gate: accordion click must not depend on KDV-KUC accordion wrapper"
    );
    assert!(
        !accordion_source.contains("StorybookHostActionHits::hits"),
        "storybook regression gate: accordion click must not fetch raw host action hits directly"
    );
}

pub(super) fn assert_storybook_keeps_diagram_fullscreen_overlay_only()
-> Result<(), Box<dyn std::error::Error>> {
    let source_root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let native_file = source_root.join("window_native_fullscreen.rs");
    assert!(
        !native_file.exists(),
        "storybook regression gate: diagram fullscreen is a KatanA viewer overlay; Storybook must not add a native fullscreen bridge"
    );
    let loop_source = module_sources(
        "window_loop.rs",
        &["window_loop/lifecycle", "window_loop/diagram_actions"],
    )?;
    assert!(
        loop_source.contains("drain_diagram_fullscreen_events"),
        "storybook regression gate: live loop must consume diagram fullscreen host events without OS window side effects"
    );
    assert!(
        loop_source.contains("StorybookHostEvent::DiagramFullscreen"),
        "storybook regression gate: fullscreen host notification must stay typed"
    );

    Ok(())
}
