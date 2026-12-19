use super::test_support::{input_with_nodes, node, text_node};
use super::{ViewerNodePlanner, diagram_node, heading_node};
use crate::viewer::node_plan::metrics::ViewerNodeMetrics;
use katana_markdown_model::{HeadingNode, HtmlBlockRole, KmmNodeKind};

#[test]
fn planner_uses_katana_html_badge_top_adjustment_after_heading() {
    let mut input = input_with_nodes(vec![
        node(
            KmmNodeKind::Heading(HeadingNode {
                level: 3,
                text: "1.4 Badge Row".to_string(),
            }),
            "### 1.4 Badge Row",
            Vec::new(),
        ),
        node(
            KmmNodeKind::HtmlBlock(HtmlBlockRole::BadgeRow),
            r##"<p align="center"><a href="#"><img src="https://img.shields.io/badge/License-MIT-blue.svg" alt="License: MIT"></a></p>"##,
            Vec::new(),
        ),
    ]);
    input.typography.preview_font_size = 14;
    input.viewport.width = 1280.0;

    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert_eq!(2, plan.nodes.len());
    assert_eq!(
        plan.nodes[0].rect.y + plan.nodes[0].rect.height + 14.0,
        plan.nodes[1].rect.y,
        "Markdown heading to HTML badge row must include KatanA's -7px HTML block top adjustment"
    );
}

#[test]
fn planner_preserves_katana_long_h2_row_height_without_affecting_short_h2() {
    let input = heading_comparison_input();
    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert_eq!(34.0, plan.nodes[0].rect.height);
    assert_eq!(
        47.0, plan.nodes[1].rect.height,
        "long Markdown H2 headings must reserve the taller KatanA CommonMark row box"
    );
}

#[test]
fn planner_uses_katana_codeblock_gap_before_diagram_sections() {
    let input = input_with_nodes(vec![heading_node(), diagram_node()]);

    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert_eq!(2, plan.nodes.len());
    assert_eq!(
        plan.nodes[0].rect.y + plan.nodes[0].rect.height + 6.0,
        plan.nodes[1].rect.y
    );
}

#[test]
fn planner_measures_plain_paragraph_text_without_child_spans() {
    let text = "This document is a comprehensive sample that exercises every rendering feature of KatanA. Open it in KatanA's preview pane to visually verify that all elements render correctly.";
    let mut input = input_with_nodes(vec![node(
        KmmNodeKind::Paragraph,
        text,
        vec![text_node(text)],
    )]);
    input.typography.preview_font_size = 14;
    input.viewport.width = 400.0;

    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert_eq!(1, plan.nodes.len());
    let line_height = ViewerNodeMetrics::body_line_height(input.typography);
    assert!(plan.nodes[0].rect.height >= line_height * 2.0);
}

#[test]
fn planner_export_surface_matches_reference_without_inserted_gap() {
    let input = input_with_nodes(vec![
        heading_node(),
        node(KmmNodeKind::Paragraph, "body", vec![text_node("body")]),
    ]);

    let plan = ViewerNodePlanner::create_export_surface(&input, 0.0);

    assert_eq!(2, plan.nodes.len());
    assert_eq!(plan.nodes[0].rect.height, plan.nodes[1].rect.y);
    assert_eq!(
        plan.nodes[0].rect.height + plan.nodes[1].rect.height,
        plan.content_height
    );
}

fn heading_comparison_input() -> crate::ViewerInput {
    let mut input = input_with_nodes(vec![
        node(
            KmmNodeKind::Heading(HeadingNode {
                level: 2,
                text: "1. Diagrams — Mermaid".to_string(),
            }),
            "## 1. Diagrams — Mermaid",
            Vec::new(),
        ),
        node(
            KmmNodeKind::Heading(HeadingNode {
                level: 2,
                text: "1. HTML Centering (Past Bug: Elements Left-Aligned Instead of Centered)"
                    .to_string(),
            }),
            "## 1. HTML Centering (Past Bug: Elements Left-Aligned Instead of Centered)",
            Vec::new(),
        ),
    ]);
    input.typography.preview_font_size = 14;
    input.viewport.width = 1280.0;

    input
}
