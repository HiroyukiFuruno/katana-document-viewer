use super::super::super::types::ViewerDiagramKind;
use super::super::fixtures::assert_near;
use super::super::fixtures::{diagram_planned_node, svg_artifact};
use super::{ViewerHeightMode, ViewerMediaHeight};
use crate::ArtifactId;
#[test]
fn svg_layout_height_scales_intrinsic_surface_to_display_max_width() {
    assert_eq!(
        20.0,
        ViewerMediaHeight::scaled_height_to_max_width(200, 80, 50)
    );
}

#[test]
fn diagram_height_uses_katana_minimum_container_height() -> Result<(), Box<dyn std::error::Error>> {
    let artifact_id = ArtifactId("doc:diagram:Svg".to_string());
    let artifact = svg_artifact(artifact_id.clone(), 40, 20);
    let planned = diagram_planned_node(artifact_id);

    assert_eq!(
        145.0,
        ViewerMediaHeight::diagram_height(
            &[artifact],
            &planned,
            ViewerDiagramKind::Mermaid,
            1252,
            ViewerHeightMode::InteractivePreview,
        )
        .ok_or("diagram height")?
    );
    Ok(())
}

#[test]
fn interactive_diagram_height_uses_viewer_width_for_wide_diagram()
-> Result<(), Box<dyn std::error::Error>> {
    let artifact_id = ArtifactId("doc:wide-diagram:Svg".to_string());
    let artifact = svg_artifact(artifact_id.clone(), 1200, 600);
    let planned = diagram_planned_node(artifact_id);

    assert_eq!(
        600.0,
        ViewerMediaHeight::diagram_height(
            &[artifact],
            &planned,
            ViewerDiagramKind::Mermaid,
            1252,
            ViewerHeightMode::InteractivePreview,
        )
        .ok_or("diagram height")?
    );
    Ok(())
}

#[test]
fn interactive_diagram_height_uses_same_1187px_content_width_as_preview_target()
-> Result<(), Box<dyn std::error::Error>> {
    let artifact_id = ArtifactId("doc:gantt-content-width:Svg".to_string());
    let artifact = svg_artifact(artifact_id.clone(), 1520, 244);
    let planned = diagram_planned_node(artifact_id);

    assert_near(
        190.54474,
        ViewerMediaHeight::diagram_height(
            &[artifact],
            &planned,
            ViewerDiagramKind::Mermaid,
            1187,
            ViewerHeightMode::InteractivePreview,
        )
        .ok_or("diagram height")?,
    );
    Ok(())
}

#[test]
fn interactive_diagram_height_uses_katana_reference_width_cap_for_large_viewports()
-> Result<(), Box<dyn std::error::Error>> {
    let artifact_id = ArtifactId("doc:large-diagram:Svg".to_string());
    let artifact = svg_artifact(artifact_id.clone(), 1600, 1200);
    let planned = diagram_planned_node(artifact_id);

    assert_near(
        948.0,
        ViewerMediaHeight::diagram_height(
            &[artifact],
            &planned,
            ViewerDiagramKind::Mermaid,
            3000,
            ViewerHeightMode::InteractivePreview,
        )
        .ok_or("diagram height")?,
    );
    Ok(())
}
