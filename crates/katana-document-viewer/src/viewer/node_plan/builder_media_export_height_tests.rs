use super::super::super::types::ViewerDiagramKind;
use super::super::fixtures::{diagram_planned_node, svg_artifact};
use super::{ViewerHeightMode, ViewerMediaHeight};
use crate::ArtifactId;
#[test]
fn export_surface_diagram_height_keeps_export_width() -> Result<(), Box<dyn std::error::Error>> {
    let artifact_id = ArtifactId("doc:wide-diagram:Svg".to_string());
    let artifact = svg_artifact(artifact_id.clone(), 1200, 600);
    let planned = diagram_planned_node(artifact_id);

    assert_eq!(
        464.0,
        ViewerMediaHeight::diagram_height(
            &[artifact],
            &planned,
            ViewerDiagramKind::Mermaid,
            1252,
            ViewerHeightMode::ExportSurface,
        )
        .ok_or("diagram height")?
    );
    Ok(())
}

#[test]
fn export_surface_diagram_height_does_not_apply_interactive_minimum_container()
-> Result<(), Box<dyn std::error::Error>> {
    let artifact_id = ArtifactId("doc:short-diagram:Svg".to_string());
    let artifact = svg_artifact(artifact_id.clone(), 40, 20);
    let planned = diagram_planned_node(artifact_id);

    assert_eq!(
        54.0,
        ViewerMediaHeight::diagram_height(
            &[artifact],
            &planned,
            ViewerDiagramKind::Mermaid,
            1252,
            ViewerHeightMode::ExportSurface,
        )
        .ok_or("diagram height")?
    );
    Ok(())
}

#[test]
fn image_and_svg_heights_use_materialized_surface_dimensions()
-> Result<(), Box<dyn std::error::Error>> {
    let artifact_id = ArtifactId("doc:image:Svg".to_string());
    let artifact = svg_artifact(artifact_id.clone(), 80, 40);
    let planned = diagram_planned_node(artifact_id);

    assert_eq!(
        Some(74.0),
        ViewerMediaHeight::image_height(std::slice::from_ref(&artifact), &planned),
        "non-diagram images retain the shared media margin"
    );
    assert_eq!(
        Some(54.0),
        ViewerMediaHeight::svg_height(&[artifact], &planned, 40),
        "math and generic SVG surfaces retain the shared media margin"
    );
    Ok(())
}
