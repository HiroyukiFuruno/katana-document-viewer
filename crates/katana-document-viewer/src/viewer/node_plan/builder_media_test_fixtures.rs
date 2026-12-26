use super::super::types::{ViewerDiagramKind, ViewerNodeKind};

use crate::artifact::{ArtifactFormat, ArtifactId, ArtifactUri};
use crate::viewer::asset::ViewerAssetReference;
use crate::{ArtifactBytes, ArtifactDiagnostics, ArtifactFactory, DocumentId, SourceRevision};
use katana_markdown_model::{
    ByteRange, KmmNodeId, LineColumn, LineColumnRange, RawSnippet, SourceSpan,
};

pub(super) fn svg_artifact(artifact_id: ArtifactId, width: u32, height: u32) -> crate::Artifact {
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"><rect width="{width}" height="{height}"/></svg>"#
    );
    ArtifactFactory::image_asset_with_id(
        artifact_id,
        ArtifactFormat::Svg,
        DocumentId("doc".to_string()),
        SourceRevision("rev".to_string()),
        ArtifactBytes {
            bytes: svg.into_bytes(),
        },
        "test",
        ArtifactDiagnostics {
            entries: Vec::new(),
        },
    )
}
pub(super) fn diagram_planned_node(
    artifact_id: ArtifactId,
) -> super::super::planned_node::PlannedNode {
    super::super::planned_node::PlannedNode {
        node_id: KmmNodeId("node-diagram".to_string()),
        kind: ViewerNodeKind::Diagram {
            kind: ViewerDiagramKind::Mermaid,
        },
        source: source("```mermaid\nA-->B\n```"),
        text: String::new(),
        spans: Vec::new(),
        table_projection: None,
        reference: Some(ViewerAssetReference {
            node_id: KmmNodeId("node-diagram".to_string()),
            artifact_id,
            uri: ArtifactUri("kdv://asset/doc:diagram:Svg".to_string()),
            format: ArtifactFormat::Svg,
        }),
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

pub(super) fn assert_near(expected: f32, actual: f32) {
    assert!(
        (expected - actual).abs() <= 0.01,
        "expected {expected}, actual {actual}"
    );
}
