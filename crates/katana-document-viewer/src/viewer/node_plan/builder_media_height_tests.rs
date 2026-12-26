use super::fixtures::svg_artifact;
use super::{ViewerHeightMode, ViewerMediaHeight, ViewerNodeMetrics};
use crate::artifact::ArtifactFormat;
use crate::viewer::asset::ViewerAssetReference;
use crate::viewer::node_plan::planned_node::PlannedNode;
use crate::viewer::node_plan::types::{ViewerDiagramKind, ViewerNodeKind};
use crate::{ArtifactId, ViewerTypographyConfig};
use katana_markdown_model::{
    ByteRange, CodeBlockRole, DiagramKind, KmmNode, KmmNodeId, KmmNodeKind, LineColumn,
    LineColumnRange, RawSnippet, SourceSpan,
};

#[test]
fn interactive_content_width_preserves_text_padding() {
    assert_eq!(
        1256,
        ViewerMediaHeight::content_width(1280.0, ViewerHeightMode::InteractivePreview)
    );
}

#[test]
fn accordion_height_falls_back_for_non_accordion_plan() {
    let planned = PlannedNode {
        node_id: KmmNodeId("node-paragraph".to_string()),
        kind: ViewerNodeKind::Paragraph,
        source: source("paragraph"),
        text: "paragraph".to_string(),
        spans: Vec::new(),
        table_projection: None,
        reference: None,
    };
    let typography = ViewerTypographyConfig {
        preview_font_size: 14,
    };

    assert_eq!(
        ViewerNodeMetrics::body_line_height(typography) * 2.0,
        ViewerMediaHeight::accordion_or_default_height(&planned, typography, None)
    );
    let metrics = super::ViewerNodePlanMetrics::new(19.0, [30.0; 6]);
    assert_eq!(
        38.0,
        ViewerMediaHeight::accordion_or_default_height(&planned, typography, Some(&metrics))
    );
}

#[test]
fn export_content_width_keeps_page_padding() {
    assert_eq!(
        1168,
        ViewerMediaHeight::content_width(1280.0, ViewerHeightMode::ExportSurface)
    );
}

#[test]
fn interactive_diagram_height_uses_viewer_row_width_without_upscaling()
-> Result<(), Box<dyn std::error::Error>> {
    let artifact_id = ArtifactId("doc:gantt:Svg".to_string());
    let artifact = svg_artifact(artifact_id.clone(), 1520, 244);
    let node = diagram_kmm_node();
    let planned = diagram_planned_node(artifact_id);
    let height = ViewerMediaHeight::block_height(
        None,
        &[artifact],
        &node,
        &planned,
        ViewerTypographyConfig {
            preview_font_size: 14,
        },
        1280.0,
        ViewerHeightMode::InteractivePreview,
    );

    let expected = 244.0 * 1264.0 / 1520.0;

    assert!(
        (expected - height).abs() <= 0.01,
        "expected {expected}, actual {height}"
    );
    Ok(())
}

fn diagram_planned_node(artifact_id: ArtifactId) -> PlannedNode {
    PlannedNode {
        node_id: KmmNodeId("node-diagram".to_string()),
        kind: ViewerNodeKind::Diagram {
            kind: ViewerDiagramKind::Mermaid,
        },
        source: source("```mermaid\ngantt\n```"),
        text: String::new(),
        spans: Vec::new(),
        table_projection: None,
        reference: Some(ViewerAssetReference {
            node_id: KmmNodeId("node-diagram".to_string()),
            artifact_id,
            uri: crate::ArtifactUri("kdv://asset/doc:gantt:Svg".to_string()),
            format: ArtifactFormat::Svg,
        }),
    }
}

fn diagram_kmm_node() -> KmmNode {
    KmmNode {
        id: KmmNodeId("node-diagram".to_string()),
        kind: KmmNodeKind::CodeBlock(CodeBlockRole::Diagram {
            kind: DiagramKind::Mermaid,
        }),
        source: source("```mermaid\ngantt\n```"),
        children: Vec::new(),
    }
}

fn source(text: &str) -> SourceSpan {
    SourceSpan {
        byte_range: ByteRange {
            start: 0,
            end: text.len(),
        },
        line_column_range: LineColumnRange {
            start: LineColumn { line: 1, column: 1 },
            end: LineColumn {
                line: 1,
                column: text.len() + 1,
            },
        },
        raw: RawSnippet {
            text: text.to_string(),
        },
    }
}
