use super::test_support::{
    input_with_nodes, long_list, node, node_at_line, text_node, text_node_at_line,
};
use super::{ViewerNodeKind, ViewerNodePlanMetrics, ViewerNodePlanner};
use katana_markdown_model::{CodeBlockRole, DiagramKind, KmmNodeId, KmmNodeKind};

#[test]
fn metrics_reject_non_positive_or_non_finite_rows() {
    assert!(ViewerNodePlanMetrics::try_new(0.0, [1.0; 6]).is_none());
    assert!(ViewerNodePlanMetrics::try_new(1.0, [f32::NAN; 6]).is_none());
    assert!(ViewerNodePlanMetrics::try_new(f32::INFINITY, [1.0; 6]).is_none());
    assert!(ViewerNodePlanMetrics::try_new(1.0, [1.0; 6]).is_some());
    assert!(ViewerNodePlanMetrics::try_new_with_newline_advance(1.0, [1.0; 6], 0.0).is_none());
}

#[test]
#[should_panic(expected = "viewer node plan metrics must be finite and positive")]
fn metrics_new_rejects_invalid_rows() {
    let _ = ViewerNodePlanMetrics::new(-1.0, [1.0; 6]);
}

#[test]
fn layout_metrics_expose_newline_and_section_gap() {
    let metrics = ViewerNodePlanMetrics::new_with_layout(20.0, [30.0; 6], 21.0, 4.0);
    assert_eq!(metrics.newline_advance(), 21.0);
    assert_eq!(metrics.heading_to_diagram_gap(1), Some(2.0));
    let without_spacing = ViewerNodePlanMetrics::new(20.0, [30.0; 6]);
    assert_eq!(without_spacing.heading_to_diagram_gap(1), None);
}

#[test]
fn measured_metrics_are_applied_by_the_same_plan() {
    let input = input_with_nodes(vec![
        node(
            KmmNodeKind::Heading(katana_markdown_model::HeadingNode {
                level: 1,
                text: "Heading".to_string(),
            }),
            "# Heading",
            Vec::new(),
        ),
        node(KmmNodeKind::Paragraph, "body", vec![text_node("body")]),
    ]);
    let metrics = ViewerNodePlanMetrics::new(17.0, [31.0, 29.0, 27.0, 25.0, 23.0, 21.0]);

    let plan = ViewerNodePlanner::create_with_metrics(&input, 0.0, metrics);

    assert_eq!(2, plan.nodes.len());
    assert_eq!(31.0, plan.nodes[0].rect.height);
    assert_eq!(17.0, plan.nodes[1].rect.height);
    assert_eq!(17.0, plan.nodes[1].rect.y - (31.0 + 17.0));
    assert_eq!(82.0, plan.content_height);
    assert!(matches!(
        plan.nodes[0].kind,
        ViewerNodeKind::Heading { level: 1 }
    ));
}

#[test]
fn measured_body_row_height_survives_soft_paragraph_merge() {
    let input = input_with_nodes(vec![
        node_at_line(
            KmmNodeKind::Paragraph,
            "first",
            vec![text_node_at_line("first", 1)],
            1,
        ),
        node_at_line(
            KmmNodeKind::Paragraph,
            "second",
            vec![text_node_at_line("second", 2)],
            2,
        ),
    ]);
    let metrics = ViewerNodePlanMetrics::new(20.281, [31.5, 28.75, 27.031, 26.0, 24.0, 22.0]);

    let plan = ViewerNodePlanner::create_with_metrics(&input, 0.0, metrics);

    assert_eq!(1, plan.nodes.len());
    assert!((plan.nodes[0].rect.height - 20.281).abs() < 0.001);
    assert!((plan.content_height - 20.281).abs() < 0.001);
}

#[test]
fn measured_body_row_height_is_used_for_list_wrapping() {
    let input = input_with_nodes(vec![node(
        KmmNodeKind::List(long_list()),
        "- item",
        Vec::new(),
    )]);
    let metrics = ViewerNodePlanMetrics::new(20.281, [31.5, 28.75, 27.031, 26.0, 24.0, 22.0]);

    let plan = ViewerNodePlanner::create_with_metrics(&input, 0.0, metrics);

    assert_eq!(1, plan.nodes.len());
    assert!((plan.nodes[0].rect.height - (8.0 * 20.281)).abs() < 0.001);
}

#[test]
fn measured_rule_to_heading_gap_includes_item_spacing() {
    let input = input_with_nodes(vec![
        node(KmmNodeKind::ThematicBreak, "---", Vec::new()),
        node(
            KmmNodeKind::Heading(katana_markdown_model::HeadingNode {
                level: 2,
                text: "Following heading".to_string(),
            }),
            "## Following heading",
            Vec::new(),
        ),
    ]);
    let metrics = ViewerNodePlanMetrics::new_with_layout(
        20.281,
        [31.5, 28.75, 27.031, 26.0, 24.0, 22.0],
        20.281,
        4.0,
    );

    let plan = ViewerNodePlanner::create_with_metrics(&input, 0.0, metrics);

    assert_eq!(2, plan.nodes.len());
    let rule = &plan.nodes[0].rect;
    let heading = &plan.nodes[1].rect;
    assert!((heading.y - (rule.y + rule.height + 24.281)).abs() < 0.001);
}

#[test]
fn measured_newline_advance_drives_diagram_to_heading_gap() {
    let input = input_with_nodes(vec![
        diagram_node("diagram"),
        node(
            KmmNodeKind::Heading(katana_markdown_model::HeadingNode {
                level: 2,
                text: "Following heading".to_string(),
            }),
            "## Following heading",
            Vec::new(),
        ),
    ]);
    let metrics = ViewerNodePlanMetrics::new_with_newline_advance(
        17.0,
        [31.0, 29.0, 27.0, 25.0, 23.0, 21.0],
        23.5,
    );

    let plan = ViewerNodePlanner::create_with_metrics(&input, 0.0, metrics);

    assert_eq!(2, plan.nodes.len());
    assert_eq!(
        29.5,
        plan.nodes[1].rect.y - (plan.nodes[0].rect.y + plan.nodes[0].rect.height)
    );
}

fn diagram_node(value: &str) -> katana_markdown_model::KmmNode {
    let mut node = node(
        KmmNodeKind::CodeBlock(CodeBlockRole::Diagram {
            kind: DiagramKind::Mermaid,
        }),
        &format!("```mermaid\n{value}\n```"),
        Vec::new(),
    );
    node.id = KmmNodeId(format!("node-{value}"));
    node
}
