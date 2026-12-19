use super::super::{DiagramRenderRequest, KrrDiagramRenderEngine};
use crate::KdvThemeSnapshot;
use katana_markdown_model::DiagramKind;

#[test]
fn diagram_render_engine_rejects_raw_code_fallback_with_runtime_warning() {
    let theme = KdvThemeSnapshot::katana_light();
    let request = DiagramRenderRequest {
        node_id: "node-fallback",
        document_id: "doc-fallback",
        kind: DiagramKind::PlantUml,
        source: "@startuml\nAlice -> Bob\n@enduml".to_string(),
        theme: &theme,
    };
    let result = KrrDiagramRenderEngine::rendered_diagram_from_output(
        request,
        Ok(raw_code_fallback_output()),
    );
    assert_eq!(result.err().as_deref(), Some("libjvm was not found"));
}

#[test]
fn diagram_render_engine_reports_missing_dimensions_without_diagnostics() {
    let theme = KdvThemeSnapshot::katana_light();
    let request = DiagramRenderRequest {
        node_id: "node-fallback",
        document_id: "doc-fallback",
        kind: DiagramKind::PlantUml,
        source: "@startuml\nAlice -> Bob\n@enduml".to_string(),
        theme: &theme,
    };
    let mut output = raw_code_fallback_output();
    output.diagnostics.warnings.clear();
    let result = KrrDiagramRenderEngine::rendered_diagram_from_output(request, Ok(output));
    assert_eq!(
        result.err().as_deref(),
        Some("diagram renderer returned no SVG dimensions")
    );
}

fn raw_code_fallback_output() -> katana_render_runtime::RenderOutput {
    use katana_render_runtime::{RenderDiagnostics, RenderOutput, RendererProfile, RuntimeVersion};
    RenderOutput {
        svg: "```plantuml\n@startuml\nAlice -> Bob\n@enduml\n```".to_string(),
        width: 0.0,
        height: 0.0,
        view_box: String::new(),
        runtime: RuntimeVersion {
            name: "plantuml".into(),
            version: "test".into(),
            checksum: None,
        },
        profile: RendererProfile {
            id: "test".into(),
            description: None,
        },
        diagnostics: RenderDiagnostics {
            warnings: vec!["libjvm was not found".into()],
            errors: vec![],
        },
        cache_fingerprint: "test".into(),
    }
}
