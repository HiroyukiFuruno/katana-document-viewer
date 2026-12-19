use super::*;
#[test]
fn sidebar_file_tree_keeps_hidden_direct_fixture_when_selected() {
    let fixtures = vec![
        fixture("direct/html-alignment.htm"),
        fixture("direct/html-alignment.html"),
        fixture("katana/sample.md"),
    ];

    let tree = render_sidebar(&fixtures, 1, None, StorybookSidebarScroll::default());
    let tree_view = &tree.root().children()[0].children()[0];
    let labels = tree_view
        .props()
        .tree
        .nodes
        .iter()
        .map(|node| node.label.as_str())
        .collect::<Vec<_>>();

    assert_eq!(
        "direct/html-alignment.html",
        tree_view.props().tree.active_id
    );
    assert!(labels.contains(&"html-alignment.html"));
}

#[test]
fn sidebar_state_shows_mode_and_human_slide_index() {
    let fixtures = vec![fixture("direct/sample.md")];
    let scene = PreviewScene {
        document_id: "direct/sample.md".to_string(),
        tree: UiTree::new(Text::new("scene")),
        theme: ThemeSnapshot::dark(),
        host_action_cache: Default::default(),
        node_count: 8,
        mode: ViewerMode::Slideshow,
        typography: Default::default(),
        document_typography: katana_ui_core::raster_host::UiTreeDocumentTypography::default(),
        export_surface: false,
        asset_request_count: 0,
        asset_request_key: String::new(),
        loaded_asset_count: 2,
        failed_asset_count: 0,
        image_surface_count: 1,
        surface: None,
        content_height: 1200.0,
        scroll_redraw_sensitive_rects: Vec::new(),
        scroll_redraw_diagram_boundary_rects: Vec::new(),
        slideshow_current_page: 1,
        slideshow_max_page: 4,
        diagram_viewports: Default::default(),
        diagram_node_ids: Default::default(),
        search_targets: Vec::new(),
        targets: Vec::new(),
        target_lookup: Default::default(),
        internal_anchor_lookup: Default::default(),
        warnings: Vec::new(),
    };

    let tree = render_sidebar(
        &fixtures,
        0,
        Some(&scene),
        StorybookSidebarScroll::default(),
    );

    assert!(contains_select_value(tree.root(), "slideshow"));
    assert!(contains_input_value(tree.root(), "2/5"));
}

#[test]
fn sidebar_settings_viewport_reports_preview_viewport_not_sidebar_layout() {
    let fixtures = vec![fixture("direct/sample.md")];

    let tree = render_sidebar(&fixtures, 0, None, StorybookSidebarScroll::default());

    assert!(contains_input_value(tree.root(), "900x868"));
    assert!(!contains_input_value(tree.root(), "300x450"));
}
