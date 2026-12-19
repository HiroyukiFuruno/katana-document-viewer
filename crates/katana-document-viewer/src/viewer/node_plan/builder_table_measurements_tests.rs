use super::html_height_test_support::{input_with_nodes, node, table_row};
use super::{ViewerNodePlanner, ViewerTableMeasurementError, ViewerTableRowMetrics};
use katana_markdown_model::{HeadingNode, KmmNodeKind, TableNode, TextSpan};
use std::collections::BTreeMap;

fn fixture() -> crate::ViewerInput {
    input_with_nodes(vec![
        node(
            KmmNodeKind::Table(TableNode {
                alignments: Vec::new(),
                rows: vec![table_row(&["A"]), table_row(&["---"]), table_row(&["B"])],
            }),
            "table",
            Vec::new(),
        ),
        node(
            KmmNodeKind::Paragraph,
            "after",
            vec![node(
                KmmNodeKind::Text(TextSpan {
                    text: "after".to_string(),
                }),
                "after",
                Vec::new(),
            )],
        ),
    ])
}

#[test]
fn measured_table_changes_the_following_position_and_preserves_export_layout()
-> Result<(), Box<dyn std::error::Error>> {
    let input = fixture();
    let original = ViewerNodePlanner::create(&input, 0.0);
    let before_export = ViewerNodePlanner::create_export_surface(&input, 0.0);
    let rows = ViewerTableRowMetrics::try_new(&[29.1, 37.0]).ok_or("invalid rows")?;
    assert_eq!(rows.rounded_heights(), &[30, 37]);
    let measurements = BTreeMap::from([("node-table".to_string(), rows)]);
    let measured = ViewerNodePlanner::create_with_table_rows(&input, 0.0, &measurements)?;
    assert_eq!(measured.nodes[0].rect.height, 67.0);
    assert_eq!(
        measured.nodes[1].rect.y - original.nodes[1].rect.y,
        67.0 - original.nodes[0].rect.height
    );
    assert_eq!(
        ViewerNodePlanner::create_export_surface(&input, 0.0),
        before_export
    );
    assert_eq!(
        ViewerNodePlanner::create_with_table_rows(&input, 0.0, &BTreeMap::new())?,
        original
    );
    Ok(())
}

#[test]
fn measured_layout_positions_heading_between_tables() {
    let table = |name: &str| {
        node(
            KmmNodeKind::Table(TableNode {
                alignments: Vec::new(),
                rows: vec![table_row(&["A"]), table_row(&["---"]), table_row(&["B"])],
            }),
            name,
            Vec::new(),
        )
    };
    let heading = node(
        KmmNodeKind::Heading(HeadingNode {
            level: 2,
            text: "Next".to_string(),
        }),
        "## Next",
        Vec::new(),
    );
    let input = input_with_nodes(vec![table("first"), heading, table("second")]);
    let metrics = crate::ViewerNodePlanMetrics::new(17.0, [30.0; 6]);
    let plan = ViewerNodePlanner::create_with_metrics(&input, 0.0, metrics);
    assert_eq!(plan.nodes.len(), 3);
    let first = &plan.nodes[0].rect;
    let heading = &plan.nodes[1].rect;
    let second = &plan.nodes[2].rect;
    assert_eq!(heading.y - (first.y + first.height), 23.0);
    assert_eq!(second.y - (heading.y + heading.height), 17.0);
}

#[test]
fn measurements_reject_invalid_values_and_overflow() {
    for height in [0.0, -1.0, f32::NAN, f32::INFINITY, 4_294_967_296.0] {
        assert!(ViewerTableRowMetrics::try_new(&[height]).is_none());
    }
    assert!(ViewerTableRowMetrics::try_new(&[2_147_483_648.0, 2_147_483_648.0]).is_none());
}

#[test]
fn planner_rejects_stale_measurements() -> Result<(), Box<dyn std::error::Error>> {
    let input = fixture();
    let one_row = ViewerTableRowMetrics::try_new(&[29.0]).ok_or("invalid row")?;
    let unknown = BTreeMap::from([("missing".to_string(), one_row.clone())]);
    assert_eq!(
        ViewerNodePlanner::create_with_table_rows(&input, 0.0, &unknown),
        Err(ViewerTableMeasurementError::UnknownTable(
            "missing".to_string()
        ))
    );
    let wrong_count = BTreeMap::from([("node-table".to_string(), one_row)]);
    assert_eq!(
        ViewerNodePlanner::create_with_table_rows(&input, 0.0, &wrong_count),
        Err(ViewerTableMeasurementError::RowCountMismatch {
            node_id: "node-table".to_string(),
            expected: 2,
            actual: 1
        })
    );
    Ok(())
}

#[test]
fn planner_rejects_metrics_for_a_table_rendered_as_a_paragraph()
-> Result<(), Box<dyn std::error::Error>> {
    let input = input_with_nodes(vec![node(
        KmmNodeKind::Table(TableNode {
            alignments: Vec::new(),
            rows: vec![table_row(&["A"])],
        }),
        "not-a-table",
        Vec::new(),
    )]);
    let rows = ViewerTableRowMetrics::try_new(&[29.0]).ok_or("invalid row")?;
    let measurements = BTreeMap::from([("node-not-a-table".to_string(), rows)]);
    assert_eq!(
        ViewerNodePlanner::create_with_table_rows(&input, 0.0, &measurements),
        Err(ViewerTableMeasurementError::UnplannedTable(
            "node-not-a-table".to_string()
        ))
    );
    Ok(())
}

#[test]
fn measured_text_and_table_rows_share_the_same_layout() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = fixture();
    input.snapshot.document.nodes.insert(
        0,
        node(
            KmmNodeKind::Heading(HeadingNode {
                level: 1,
                text: "Heading".to_string(),
            }),
            "# Heading",
            Vec::new(),
        ),
    );
    let metrics = crate::ViewerNodePlanMetrics::new(17.0, [31.0, 29.0, 27.0, 25.0, 23.0, 21.0]);
    let rows = ViewerTableRowMetrics::try_new(&[29.1, 37.0]).ok_or("invalid rows")?;
    let measurements = BTreeMap::from([("node-table".to_string(), rows)]);
    let plan =
        ViewerNodePlanner::create_with_metrics_and_table_rows(&input, 0.0, metrics, &measurements)?;
    assert_eq!(plan.nodes[0].rect.height, 31.0);
    assert_eq!(plan.nodes[1].rect.height, 67.0);
    assert!(plan.nodes[2].rect.y >= plan.nodes[1].rect.y + 67.0);
    Ok(())
}
