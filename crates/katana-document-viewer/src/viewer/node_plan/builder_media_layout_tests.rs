use super::*;

#[test]
fn planner_uses_multiline_list_height_for_scroll_extent() {
    let input = input_with_nodes(vec![node(
        KmmNodeKind::List(long_list()),
        "list",
        Vec::new(),
    )]);

    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert!(plan.nodes[0].rect.height > 200.0);
    assert_eq!(plan.nodes[0].rect.height, plan.content_height);
}

#[test]
fn planner_treats_aligned_html_text_as_text_height_not_media_height() {
    let input = input_with_nodes(vec![node(
        KmmNodeKind::HtmlBlock(HtmlBlockRole::Generic),
        r#"<p align="center">Center</p>"#,
        Vec::new(),
    )]);

    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert_eq!(
        ViewerNodeKind::Html {
            role: ViewerHtmlRole::Centered
        },
        plan.nodes[0].kind
    );
    assert_eq!(
        f32::from(input.typography.preview_font_size) * 1.5,
        plan.nodes[0].rect.height
    );
}

#[test]
fn planner_loads_standalone_image_paragraph_as_media_node() {
    let input = input_with_nodes(vec![node(
        KmmNodeKind::Paragraph,
        "![screen](screen.webp)",
        vec![node(
            KmmNodeKind::Image(ImageNode {
                alt: "screen".to_string(),
                src: "screen.webp".to_string(),
                title: None,
            }),
            "![screen](screen.webp)",
            Vec::new(),
        )],
    )]);

    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert_eq!(1, plan.nodes.len());
    assert_eq!(ViewerNodeKind::Image, plan.nodes[0].kind);
    assert_eq!(1, plan.asset_requests.len());
    assert_eq!(
        plan.nodes[0].artifact_id,
        Some(plan.asset_requests[0].artifact_id.clone())
    );
}
