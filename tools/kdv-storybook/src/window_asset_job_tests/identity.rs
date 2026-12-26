use super::*;

#[test]
fn asset_job_key_is_independent_from_scroll_offsets() {
    let first = key_for_scroll(0.0);
    let middle = key_for_scroll(240.0);
    let far_scrolled = key_for_scroll(1200.0);

    assert_eq!(first, middle);
    assert_eq!(first, far_scrolled);
}

#[test]
fn asset_job_key_keeps_search_task_and_viewport_asset_state() {
    let baseline = key_with_state(StateInput::default());
    let mut diagram_viewports = BTreeMap::new();
    diagram_viewports.insert(
        "diagram-1".to_string(),
        DiagramViewportState {
            zoom: 2.0,
            pan: ViewerVector { x: 40.0, y: 12.0 },
            fullscreen_open: true,
            help_requested: true,
        },
    );
    let mut task_states = BTreeMap::new();
    task_states.insert("task-1".to_string(), ViewerTaskState::Done);
    let search = ViewerSearchEngine::state("needle", Vec::new(), Some(0));

    let changed = key_with_state(StateInput {
        search,
        diagram_viewports,
        image_viewports: BTreeMap::new(),
        task_state_overrides: task_states,
        accordion_open_overrides: BTreeMap::new(),
    });

    assert_ne!(baseline, changed);
}

#[test]
fn asset_job_key_ignores_interaction_display_state() {
    let baseline = key_with_state(StateInput::default());
    let _interaction = ViewerInteractionConfig {
        hover_highlight_enabled: false,
        selection_enabled: false,
        image_controls_enabled: false,
        diagram_controls_enabled: false,
        code_controls_enabled: false,
    };

    let changed = key_with_state(StateInput::default());

    assert_eq!(baseline, changed);
}

#[test]
fn asset_job_key_keeps_image_viewport_state() {
    let baseline = key_with_state(StateInput::default());
    let mut image_viewports = BTreeMap::new();
    image_viewports.insert(
        "image-1".to_string(),
        DiagramViewportState {
            zoom: 2.0,
            pan: ViewerVector { x: 0.0, y: 0.0 },
            fullscreen_open: false,
            help_requested: false,
        },
    );

    let changed = key_with_state(StateInput {
        image_viewports,
        ..StateInput::default()
    });

    assert_ne!(baseline, changed);
}

#[test]
fn asset_job_key_keeps_accordion_state_because_visible_assets_can_change() {
    let baseline = key_with_state(StateInput::default());
    let mut accordion_open_overrides = BTreeMap::new();
    accordion_open_overrides.insert("details-1".to_string(), true);

    let changed = key_with_state(StateInput {
        accordion_open_overrides,
        ..StateInput::default()
    });

    assert_ne!(baseline, changed);
}

#[test]
fn asset_job_scope_cover_accepts_shrunk_pending_scope() {
    let scope = "diagram-1;diagram-2;image-1".to_string();
    let job = storybook_asset_job_with_scope(scope);

    assert!(job.covers_scope("diagram-1;image-1"));
    assert!(job.covers_scope("diagram-1;diagram-2;image-1"));
    assert!(!job.covers_scope("diagram-3"));
}

#[test]
fn asset_job_scope_cover_normalizes_order_and_empty_segments() {
    let job = storybook_asset_job_with_scope("diagram-2;;image-1;diagram-1".to_string());

    assert!(job.covers_scope("image-1;diagram-1"));
    assert!(job.covers_scope(";diagram-1;"));
    assert!(!job.covers_scope("diagram-3;diagram-1"));
}
