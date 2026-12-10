use super::test_support::{input_with_nodes, node};
use super::{ViewerNodePlanMetrics, ViewerNodePlanner};
use crate::artifact::{
    ArtifactBytes, ArtifactDiagnostics, ArtifactFactory, ArtifactFormat, ArtifactId,
};
use crate::{DocumentId, SourceRevision};
use katana_markdown_model::{CodeBlockRole, DiagramKind, KmmNodeId, KmmNodeKind, TextSpan};

#[test]
fn layout_metrics_match_captured_mac_and_linux_section_advances()
-> Result<(), Box<dyn std::error::Error>> {
    let linux = ViewerNodePlanMetrics::new_with_layout(
        20.281,
        [31.5, 28.750, 27.031, 26.0, 24.0, 22.0],
        20.281,
        4.0,
    );
    let mac = ViewerNodePlanMetrics::new_with_layout(
        21.0,
        [31.5, 29.781, 28.031, 26.0, 24.0, 22.0],
        21.0,
        4.0,
    );

    // Captured KatanA section transitions are Linux 55.5 and Mac 57.0.
    // The <= 0.25 tolerance covers physical glyph/galley pixel rounding,
    // which is separate from egui's 1/32 logical `round_ui` quantization.
    assert_section_advance(&linux, 55.5, "Linux")?;
    assert_section_advance(&mac, 57.0, "macOS")?;
    Ok(())
}

fn assert_section_advance(
    metrics: &ViewerNodePlanMetrics,
    expected: f32,
    platform: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let actual = metrics
        .section_transition_advance(3)
        .ok_or_else(|| format!("missing {platform} section advance"))?;
    assert!((actual - expected).abs() <= 0.25);
    Ok(())
}

#[test]
fn measured_metrics_preserve_long_heading_extra_row() {
    let long_title = "This is a deliberately long level two heading that keeps the existing wrapped row allocation";
    let input = input_with_nodes(vec![node(
        KmmNodeKind::Heading(katana_markdown_model::HeadingNode {
            level: 2,
            text: long_title.to_string(),
        }),
        &format!("## {long_title}"),
        Vec::new(),
    )]);
    let metrics = ViewerNodePlanMetrics::new(17.0, [31.0, 29.0, 27.0, 25.0, 23.0, 21.0]);

    let plan = ViewerNodePlanner::create_with_metrics(&input, 0.0, metrics);

    assert!(plan.nodes[0].rect.height > metrics.heading_row_height(2));
}

#[test]
fn metrics_do_not_change_artifact_visibility_or_export_entry_shape() {
    let input = input_with_nodes(vec![node(
        KmmNodeKind::Text(TextSpan {
            text: "plain".to_string(),
        }),
        "plain",
        Vec::new(),
    )]);
    let metrics = ViewerNodePlanMetrics::new(17.0, [31.0, 29.0, 27.0, 25.0, 23.0, 21.0]);

    let default_plan = ViewerNodePlanner::create_export_surface(&input, 0.0);
    let measured_plan = ViewerNodePlanner::create_export_surface_with_metrics(&input, 0.0, metrics);

    assert_eq!(
        default_plan.visible_artifact_ids,
        measured_plan.visible_artifact_ids
    );
    assert_eq!(
        default_plan.near_viewport_artifact_ids,
        measured_plan.near_viewport_artifact_ids
    );
    assert_eq!(default_plan.asset_requests, measured_plan.asset_requests);
}

#[test]
fn metrics_keep_diagram_visibility_consistent_at_scroll_boundary() {
    let mut input = input_with_nodes(vec![diagram_node("first"), diagram_node("second")]);
    input.viewport.height = 150.0;
    input.artifacts = vec![
        diagram_artifact(&input, "first"),
        diagram_artifact(&input, "second"),
    ];
    let metrics = ViewerNodePlanMetrics::new(17.0, [31.0, 29.0, 27.0, 25.0, 23.0, 21.0]);

    let default_plan = ViewerNodePlanner::create(&input, 0.0);
    let measured_plan = ViewerNodePlanner::create_with_metrics(&input, 0.0, metrics);

    assert_eq!(
        default_plan.visible_artifact_ids,
        measured_plan.visible_artifact_ids
    );
    assert_eq!(
        default_plan.near_viewport_artifact_ids,
        measured_plan.near_viewport_artifact_ids
    );
    assert_eq!(default_plan.asset_requests, measured_plan.asset_requests);
    assert_visible_diagrams_match_positions(&default_plan, input.viewport.height);
}

fn assert_visible_diagrams_match_positions(plan: &crate::ViewerNodePlan, viewport_height: f32) {
    assert!(plan.nodes.iter().all(|node| node.artifact_id.is_some()));
    assert_eq!(
        plan.visible_artifact_ids,
        plan.nodes
            .iter()
            .filter(|node| node.rect.y < viewport_height)
            .filter_map(|node| node.artifact_id.clone())
            .collect::<Vec<_>>()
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

fn diagram_artifact(input: &crate::ViewerInput, suffix: &str) -> crate::Artifact {
    ArtifactFactory::image_asset_with_id(
        ArtifactId(format!("{}:node-{suffix}:Svg", input.snapshot.id.0)),
        ArtifactFormat::Svg,
        DocumentId(input.snapshot.id.0.clone()),
        SourceRevision(input.snapshot.revision.0.clone()),
        ArtifactBytes {
            bytes: br#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20"/></svg>"#.to_vec(),
        },
        "metrics-test",
        ArtifactDiagnostics { entries: Vec::new() },
    )
}
