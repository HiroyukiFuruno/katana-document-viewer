use super::test_support::{input_with_nodes, long_list, node, text_node};
use super::{ViewerNodePlanner, heading_node};
use katana_markdown_model::{HeadingNode, HtmlBlockRole, KmmNodeKind};

#[test]
fn planner_uses_preview_gap_between_top_level_nodes() {
    let input = input_with_nodes(vec![
        heading_node(),
        node(KmmNodeKind::Paragraph, "body", vec![text_node("body")]),
    ]);

    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert_eq!(2, plan.nodes.len());
    let body_row_height = f32::from(input.typography.preview_font_size) * 1.5;
    assert_eq!(body_row_height, plan.nodes[0].rect.y);
    assert_eq!(
        plan.nodes[0].rect.y + plan.nodes[0].rect.height + body_row_height,
        plan.nodes[1].rect.y
    );
    assert_eq!(
        plan.nodes[1].rect.y + plan.nodes[1].rect.height,
        plan.content_height
    );
}

#[test]
fn planner_uses_canonical_body_row_at_heading_list_boundaries() {
    let mut input = input_with_nodes(vec![
        heading_node(),
        node(KmmNodeKind::List(long_list()), "- item", Vec::new()),
        heading_node(),
    ]);
    input.typography.preview_font_size = 14;

    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert_eq!(
        plan.nodes[0].rect.y + plan.nodes[0].rect.height + 21.0,
        plan.nodes[1].rect.y
    );
    assert_eq!(
        plan.nodes[1].rect.y + plan.nodes[1].rect.height + 21.0,
        plan.nodes[2].rect.y
    );
}

#[test]
fn planner_uses_katana_context_gaps_around_html_rule_and_heading() {
    let input = html_rule_input();
    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert_eq!(4, plan.nodes.len());
    assert_eq!(0.0, plan.nodes[0].rect.y);
    assert_eq!(
        plan.nodes[0].rect.y + plan.nodes[0].rect.height + 14.0,
        plan.nodes[1].rect.y,
        "paragraph to centered HTML must use the body-row minus HTML top adjustment"
    );
    assert_eq!(
        plan.nodes[1].rect.y + plan.nodes[1].rect.height + 21.0,
        plan.nodes[2].rect.y,
        "centered HTML row to rule must use the canonical body row"
    );
    assert_eq!(
        0, plan.nodes[2].rule_line_offset_px,
        "interactive centered-language rules must use the native centered separator"
    );
    assert_eq!(
        plan.nodes[2].rect.y + plan.nodes[2].rect.height + 21.0,
        plan.nodes[3].rect.y,
        "rule to heading must use the canonical body row"
    );
}

#[test]
fn export_surface_preserves_centered_html_rule_line_offset() {
    let input = input_with_nodes(vec![
        node(
            KmmNodeKind::HtmlBlock(HtmlBlockRole::Centered),
            r#"<p align="center"><a href="sample_diagrams.ja.md">日本語</a></p>"#,
            Vec::new(),
        ),
        node(KmmNodeKind::ThematicBreak, "---", Vec::new()),
    ]);

    let plan = ViewerNodePlanner::create_export_surface(&input, 0.0);

    assert_eq!(
        9, plan.nodes[1].rule_line_offset_px,
        "export surface must preserve its existing centered HTML rule placement"
    );
}

fn html_rule_input() -> crate::ViewerInput {
    let mut input = input_with_nodes(vec![
        node(KmmNodeKind::Paragraph, "body", vec![text_node("body")]),
        node(
            KmmNodeKind::HtmlBlock(HtmlBlockRole::Centered),
            r#"<p align="center">English | <a href="sample_diagrams.ja.md">日本語</a></p>"#,
            Vec::new(),
        ),
        node(KmmNodeKind::ThematicBreak, "---", Vec::new()),
        node(
            KmmNodeKind::Heading(HeadingNode {
                level: 2,
                text: "1. Diagrams — Mermaid".to_string(),
            }),
            "## 1. Diagrams — Mermaid",
            Vec::new(),
        ),
    ]);
    input.typography.preview_font_size = 14;
    input.viewport.width = 1280.0;

    input
}
