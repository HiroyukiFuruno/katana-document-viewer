use super::ViewerNodePlanner;
use super::test_support::{input_with_nodes, node, text_node};
use crate::ViewerNodeKind;
use katana_markdown_model::{HeadingNode, HtmlBlockRole, KmmNodeKind};

fn assert_html_to_paragraph_gap(
    role: HtmlBlockRole,
    html: &str,
    expected_html_height: f32,
    expected_gap: f32,
) {
    let mut input = input_with_nodes(vec![
        node(KmmNodeKind::HtmlBlock(role), html, Vec::new()),
        node(KmmNodeKind::Paragraph, "body", vec![text_node("body")]),
    ]);
    input.typography.preview_font_size = 14;

    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert_eq!(expected_html_height, plan.nodes[0].rect.height);
    assert_eq!(
        plan.nodes[0].rect.y + plan.nodes[0].rect.height + expected_gap,
        plan.nodes[1].rect.y
    );
}

#[test]
fn planner_derives_html_to_paragraph_gap_from_html_anchor_advance() {
    assert_html_to_paragraph_gap(
        HtmlBlockRole::Centered,
        r#"<p align="center">Centered description</p>"#,
        21.0,
        28.0,
    );
    assert_html_to_paragraph_gap(
        HtmlBlockRole::Centered,
        r#"<p align="center"><a href="sample_diagrams.ja.md">日本語</a></p>"#,
        29.0,
        21.0,
    );
    assert_html_to_paragraph_gap(
        HtmlBlockRole::Generic,
        r#"<h1 align="center">KatanA Desktop</h1>"#,
        31.5,
        22.0,
    );
}

#[test]
fn planner_does_not_apply_centered_html_rule_line_offset_to_regular_rules() {
    let mut input = input_with_nodes(vec![
        node(KmmNodeKind::Paragraph, "body", vec![text_node("body")]),
        node(KmmNodeKind::ThematicBreak, "---", Vec::new()),
        node(
            KmmNodeKind::Heading(HeadingNode {
                level: 2,
                text: "5. Tables (GFM)".to_string(),
            }),
            "## 5. Tables (GFM)",
            Vec::new(),
        ),
    ]);
    input.typography.preview_font_size = 14;
    input.viewport.width = 1280.0;

    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert_eq!(3, plan.nodes.len());
    assert_eq!(ViewerNodeKind::Rule, plan.nodes[1].kind);
    assert_eq!(
        0, plan.nodes[1].rule_line_offset_px,
        "regular document separators must stay vertically centered"
    );
}

#[test]
fn planner_uses_katana_context_gap_between_centered_html_and_html_heading() {
    let mut input = input_with_nodes(vec![
        node(
            KmmNodeKind::HtmlBlock(HtmlBlockRole::Centered),
            r#"<p align="center"><img src="data:image/svg+xml,%3Csvg%3E" width="128"></p>"#,
            Vec::new(),
        ),
        node(
            KmmNodeKind::HtmlBlock(HtmlBlockRole::Generic),
            r#"<h1 align="center">KatanA Desktop</h1>"#,
            Vec::new(),
        ),
    ]);
    input.typography.preview_font_size = 14;
    input.viewport.width = 1280.0;

    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert_eq!(2, plan.nodes.len());
    assert_eq!(
        plan.nodes[0].rect.y + plan.nodes[0].rect.height + 21.0,
        plan.nodes[1].rect.y,
        "centered HTML line to HTML heading must reserve one canonical body row"
    );
}
