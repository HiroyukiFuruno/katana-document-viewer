use super::*;
#[test]
fn sidebar_uses_kuc_file_tree_and_settings_list() {
    let fixtures = vec![
        fixture("direct/sample.md"),
        fixture("katana/sample_html.md"),
    ];
    let tree = render_sidebar(&fixtures, 1, None, StorybookSidebarScroll::default());
    let nodes = tree.root().children();
    assert_eq!(UiNodeKind::ScrollArea, nodes[0].kind());
    assert_eq!(UiNodeKind::TreeView, nodes[0].children()[0].kind());
    assert_eq!(UiNodeKind::ScrollArea, nodes[1].kind());
    assert_eq!(UiNodeKind::SettingsList, nodes[1].children()[0].kind());
    assert_eq!(450, nodes[0].props().scroll_area.viewport_height);
    assert_eq!(450, nodes[1].props().scroll_area.viewport_height);
    assert_eq!(
        "katana/sample_html.md",
        nodes[0].children()[0].props().tree.active_id
    );
    assert!(
        nodes[0].children()[0]
            .props()
            .tree
            .nodes
            .iter()
            .any(|node| {
                node.kind == UiTreeNodeKind::Directory && node.id == "katana" && node.depth == 0
            })
    );
}

#[test]
fn sidebar_file_tree_hides_redundant_direct_fixture_extensions() {
    let fixtures = vec![
        fixture("direct/html-alignment.htm"),
        fixture("direct/html-alignment.html"),
        fixture("direct/kdv-icon.bmp"),
        fixture("direct/kdv-icon.png"),
        fixture("direct/sample.drawio"),
        fixture("direct/sample.drowio"),
        fixture("direct/sample.mmd"),
        fixture("direct/sample.puml"),
        fixture("direct/sample.md"),
        fixture("direct/sample.markdown"),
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

    assert!(labels.contains(&"html"));
    assert!(labels.contains(&"image"));
    assert!(labels.contains(&"diagram"));
    assert!(!labels.contains(&"markdown"));
    assert!(labels.contains(&"html-alignment.html"));
    assert!(labels.contains(&"kdv-icon.png"));
    assert!(labels.contains(&"sample.drawio"));
    assert!(labels.contains(&"sample.mmd"));
    assert!(labels.contains(&"sample.puml"));
    assert!(!labels.contains(&"html-alignment.htm"));
    assert!(!labels.contains(&"kdv-icon.bmp"));
    assert!(!labels.contains(&"sample.drowio"));
    assert!(!labels.contains(&"sample.md"));
    assert!(!labels.contains(&"sample.markdown"));
}

#[test]
fn sidebar_groups_katana_aggregate_diagram_fixtures_as_diagrams() {
    let fixtures = vec![
        fixture("katana/sample.md"),
        fixture("katana/sample_basic.md"),
        fixture("katana/sample_html.md"),
        fixture("katana/sample_diagrams.md"),
        fixture("katana/sample_mermaid.md"),
    ];

    let tree = render_sidebar(&fixtures, 0, None, StorybookSidebarScroll::default());
    let tree_view = &tree.root().children()[0].children()[0];
    let nodes = &tree_view.props().tree.nodes;

    assert!(
        nodes
            .iter()
            .any(|node| { node.kind == UiTreeNodeKind::Directory && node.id == "katana/diagram" })
    );
    assert!(nodes.iter().any(|node| node.label == "sample_diagrams.md"));
    assert!(nodes.iter().any(|node| node.label == "sample_mermaid.md"));
}

#[test]
fn sidebar_file_tree_passes_katana_reference_file_icon_kinds_to_kuc_nodes() {
    let fixtures = vec![
        fixture("katana/sample.md"),
        fixture("direct/kdv-icon.png"),
        fixture("katana/drawio/basic/05-edge-variants.drawio"),
    ];

    let tree = render_sidebar(&fixtures, 0, None, StorybookSidebarScroll::default());
    let tree_view = &tree.root().children()[0].children()[0];
    let nodes = &tree_view.props().tree.nodes;

    assert!(nodes.iter().any(|node| node.label == "sample.md"
        && node.kind == UiTreeNodeKind::File
        && node.icon == "markdown"));
    assert!(nodes.iter().any(|node| node.label == "kdv-icon.png"
        && node.kind == UiTreeNodeKind::File
        && node.icon == "image"));
    assert!(
        nodes
            .iter()
            .any(|node| node.label == "05-edge-variants.drawio"
                && node.kind == UiTreeNodeKind::File
                && node.icon == "document")
    );
}
