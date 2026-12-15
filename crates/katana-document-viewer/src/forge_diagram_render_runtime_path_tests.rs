use super::super::{DiagramRenderEngine, DiagramRenderRequest, KrrDiagramRenderEngine};
use super::support::{must_render_error, with_runtime_env};
use crate::KdvThemeSnapshot;
use katana_markdown_model::DiagramKind;
use katana_render_runtime::{RenderDiagnostics, RenderOutput, RendererProfile, RuntimeVersion};

#[test]
fn plantuml_raw_fallback_is_reported_as_render_failure() {
    let theme = KdvThemeSnapshot::katana_light();
    let request = DiagramRenderRequest {
        node_id: "node-raw",
        document_id: "doc-raw",
        kind: DiagramKind::PlantUml,
        source: "@startuml\nAlice -> Bob\n@enduml".to_string(),
        theme: &theme,
    };
    let error = KrrDiagramRenderEngine::rendered_diagram_from_output(request, Ok(raw_output()));
    assert!(error.is_err_and(|message| message.contains("PlantUML runtime unavailable")));
}

#[test]
fn valid_svg_with_warning_and_no_viewbox_is_accepted() {
    let theme = KdvThemeSnapshot::katana_light();
    let request = DiagramRenderRequest {
        node_id: "node-valid",
        document_id: "doc-valid",
        kind: DiagramKind::PlantUml,
        source: "@startuml\nAlice -> Bob\n@enduml".to_string(),
        theme: &theme,
    };
    let mut output = raw_output();
    output.svg = "<svg width=\"20\" height=\"10\"></svg>".into();
    output.width = 20.0;
    output.height = 10.0;
    let result = KrrDiagramRenderEngine::rendered_diagram_from_output(request, Ok(output));
    assert!(result.is_ok_and(|diagram| diagram.svg.contains("<svg")));
}

#[test]
fn empty_render_output_without_diagnostics_is_rejected() {
    let theme = KdvThemeSnapshot::katana_light();
    let request = DiagramRenderRequest {
        node_id: "node-empty",
        document_id: "doc-empty",
        kind: DiagramKind::PlantUml,
        source: String::new(),
        theme: &theme,
    };
    let mut output = raw_output();
    output.svg.clear();
    output.width = 20.0;
    output.height = 10.0;
    output.diagnostics.warnings.clear();
    let result = KrrDiagramRenderEngine::rendered_diagram_from_output(request, Ok(output));
    assert!(result.is_err_and(|message| message.contains("empty SVG")));
}

#[test]
fn svg_output_with_error_diagnostic_is_rejected() {
    let theme = KdvThemeSnapshot::katana_light();
    let request = DiagramRenderRequest {
        node_id: "node-error",
        document_id: "doc-error",
        kind: DiagramKind::PlantUml,
        source: "@startuml\nAlice -> Bob\n@enduml".to_string(),
        theme: &theme,
    };
    let mut output = raw_output();
    output.svg = "<svg width=\"20\" height=\"10\"></svg>".into();
    output.width = 20.0;
    output.height = 10.0;
    output.diagnostics.errors.push("renderer failed".into());
    let result = KrrDiagramRenderEngine::rendered_diagram_from_output(request, Ok(output));
    assert!(
        result.is_err_and(|message| message.contains("renderer failed")
            && message.contains("PlantUML runtime unavailable"))
    );
}

#[test]
fn non_finite_render_dimensions_are_rejected() {
    let theme = KdvThemeSnapshot::katana_light();
    for (width, height) in [(f32::NAN, 10.0), (10.0, f32::INFINITY)] {
        let request = DiagramRenderRequest {
            node_id: "node-invalid-size",
            document_id: "doc-invalid-size",
            kind: DiagramKind::PlantUml,
            source: String::new(),
            theme: &theme,
        };
        let mut output = raw_output();
        output.width = width;
        output.height = height;
        assert!(KrrDiagramRenderEngine::rendered_diagram_from_output(request, Ok(output)).is_err());
    }
}

fn raw_output() -> RenderOutput {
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
            warnings: vec!["PlantUML runtime unavailable".into()],
            errors: Vec::new(),
        },
        cache_fingerprint: "test".into(),
    }
}

#[test]
fn diagram_render_engine_mermaid_requests_pass_through_renderer_path() -> Result<(), String> {
    with_runtime_env("MERMAID_JS", Some("/tmp/does-not-exist-mermaid.js"), || {
        let engine = KrrDiagramRenderEngine;
        let theme = KdvThemeSnapshot::katana_light();
        let request = DiagramRenderRequest {
            node_id: "node-2",
            document_id: "doc-2",
            kind: DiagramKind::Mermaid,
            source: "graph TD\nA-->B".to_string(),
            theme: &theme,
        };

        let output = must_render_error(engine.render(request))?;
        assert!(!output.is_empty());
        Ok(())
    })
}

#[test]
fn diagram_render_engine_mermaid_reports_runtime_resolution_failure() -> Result<(), String> {
    with_runtime_env("MERMAID_JS", Some(""), || {
        let engine = KrrDiagramRenderEngine;
        let theme = KdvThemeSnapshot::katana_light();
        let request = DiagramRenderRequest {
            node_id: "node-5",
            document_id: "doc-5",
            kind: DiagramKind::Mermaid,
            source: "graph TD\nA-->B".to_string(),
            theme: &theme,
        };

        let output = must_render_error(engine.render(request))?;
        assert!(output.contains("MERMAID_JS"));
        Ok(())
    })
}

#[test]
fn diagram_render_engine_drawio_requests_try_runtime_path_and_report_failure() -> Result<(), String>
{
    with_runtime_env("DRAWIO_JS", Some("/tmp/does-not-exist-drawio.js"), || {
        let engine = KrrDiagramRenderEngine;
        let theme = KdvThemeSnapshot::katana_light();
        let request = DiagramRenderRequest {
            node_id: "node-3",
            document_id: "doc-3",
            kind: DiagramKind::DrawIo,
            source: "<mxfile></mxfile>".to_string(),
            theme: &theme,
        };

        let output = must_render_error(engine.render(request))?;
        assert!(!output.is_empty());
        Ok(())
    })
}

#[test]
fn diagram_render_engine_plantuml_request_propagates_renderer_result() {
    let engine = KrrDiagramRenderEngine;
    let theme = KdvThemeSnapshot::katana_light();
    let request = DiagramRenderRequest {
        node_id: "node-4",
        document_id: "doc-4",
        kind: DiagramKind::PlantUml,
        source: "@startuml\nAlice -> Bob\n@enduml\n".to_string(),
        theme: &theme,
    };

    match engine.render(request) {
        Ok(rendered) => assert_eq!("node-4", rendered.node_id),
        Err(error) => assert!(!error.is_empty()),
    }
}
