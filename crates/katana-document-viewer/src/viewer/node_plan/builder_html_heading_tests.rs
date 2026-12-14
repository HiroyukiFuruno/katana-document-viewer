use super::{ViewerNodeKind, ViewerNodePlanner};
use crate::{ViewerHtmlAlignment, ViewerHtmlRole};
use katana_markdown_model::{HtmlBlockRole, KmmNodeKind};

use super::html_height_test_support::{input_with_font_size, node};

#[test]
fn planner_keeps_aligned_html_heading_height_for_viewer_surface() {
    let input = input_with_font_size(
        vec![node(
            KmmNodeKind::HtmlBlock(HtmlBlockRole::Generic),
            r#"<h1 align="center">KatanA Desktop</h1>"#,
            Vec::new(),
        )],
        14,
    );

    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert_html_heading_node(&plan.nodes[0]);
    assert_eq!(31.5, plan.nodes[0].rect.height);
}

#[test]
fn measured_html_heading_height_reaches_final_plan() {
    let input = html_heading_followed_by_paragraph();
    let metrics = crate::ViewerNodePlanMetrics::new(17.0, [30.0; 6]);
    let plan = ViewerNodePlanner::create_with_metrics(&input, 0.0, metrics);
    assert_eq!(plan.nodes.len(), 2);
    assert_html_heading_node(&plan.nodes[0]);
    assert_eq!(plan.nodes[0].rect.height, 30.0);
    assert_eq!(plan.nodes[1].rect.y, 47.0);
    assert_eq!(
        plan.content_height,
        plan.nodes[1].rect.y + plan.nodes[1].rect.height
    );
}

#[test]
fn planner_keeps_paragraph_wrapped_html_heading_height_for_viewer_surface() {
    let input = input_with_font_size(
        vec![node(
            KmmNodeKind::Paragraph,
            r#"<h1 align="center">KatanA Desktop</h1>"#,
            Vec::new(),
        )],
        14,
    );

    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert_html_heading_node(&plan.nodes[0]);
    assert_eq!(31.5, plan.nodes[0].rect.height);
}

#[test]
fn planner_keeps_raw_block_html_heading_height_for_viewer_surface() {
    let input = input_with_font_size(
        vec![node(
            KmmNodeKind::RawBlock {
                reason: "html".to_string(),
            },
            r#"<h1 align="center">KatanA Desktop</h1>"#,
            Vec::new(),
        )],
        14,
    );

    let plan = ViewerNodePlanner::create(&input, 0.0);

    assert_html_heading_node(&plan.nodes[0]);
    assert_eq!("KatanA Desktop", plan.nodes[0].text);
    assert_eq!(31.5, plan.nodes[0].rect.height);
}

fn html_heading_followed_by_paragraph() -> crate::ViewerInput {
    input_with_font_size(
        vec![
            node(
                KmmNodeKind::HtmlBlock(HtmlBlockRole::Generic),
                r#"<h1 align="center">KatanA Desktop</h1>"#,
                Vec::new(),
            ),
            node(
                KmmNodeKind::Paragraph,
                "after",
                vec![node(
                    KmmNodeKind::Text(katana_markdown_model::TextSpan {
                        text: "after".to_string(),
                    }),
                    "after",
                    Vec::new(),
                )],
            ),
        ],
        14,
    )
}

fn assert_html_heading_node(node: &super::ViewerNode) {
    assert_eq!(
        ViewerNodeKind::Html {
            role: ViewerHtmlRole::Heading {
                level: 1,
                alignment: ViewerHtmlAlignment::Center,
            }
        },
        node.kind
    );
}
