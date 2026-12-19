use crate::backend::diagram::KrrDiagramInputFactory;
use crate::export_html_ops::ExportHtmlOps;
use crate::forge::RenderedDiagram;
use crate::forge_diagram_render_types::{
    DiagramRenderCacheOptions, DiagramRenderEngine, DiagramRenderRequest, KrrDiagramRenderEngine,
};
use katana_markdown_model::DiagramKind;
use katana_render_runtime::markdown::{
    drawio_renderer::{DRAWIO_JS_CHECKSUM, DRAWIO_JS_VERSION},
    mermaid_renderer::{MERMAID_JS_CHECKSUM, MERMAID_JS_VERSION},
    plantuml_renderer::{PLANTUML_JAR_CHECKSUM, PLANTUML_JAR_VERSION},
};
use katana_render_runtime::{
    DrawioRenderer, MermaidRenderer, PlantUmlRenderer, RenderContext, Renderer,
};
use std::sync::{Mutex, MutexGuard};

static KRR_PLANTUML_RENDER_LOCK: Mutex<()> = Mutex::new(());

impl DiagramRenderEngine for KrrDiagramRenderEngine {
    fn cache_options(&self) -> DiagramRenderCacheOptions {
        DiagramRenderCacheOptions {
            dpi: 96,
            renderer_options: krr_renderer_cache_options(),
        }
    }

    fn render(&self, request: DiagramRenderRequest<'_>) -> Result<RenderedDiagram, String> {
        let context = RenderContext {
            document_id: Some(request.document_id.to_string()),
            theme: Some(request.theme.krr_theme_for_diagram(&request.kind)),
            ..RenderContext::default()
        };
        let input =
            KrrDiagramInputFactory::create(request.kind.clone(), request.source.clone(), context);
        match crate::render_runtime::KrrRuntimePath::resolve(input.kind) {
            Ok(runtime_path) => {
                let rendered = match request.kind {
                    DiagramKind::Mermaid => {
                        MermaidRenderer::with_runtime_path(runtime_path).render(&input)
                    }
                    DiagramKind::DrawIo => {
                        DrawioRenderer::with_runtime_path(runtime_path).render(&input)
                    }
                    DiagramKind::PlantUml => with_krr_plantuml_render_lock(|| {
                        PlantUmlRenderer::with_runtime_path(runtime_path).render(&input)
                    }),
                };
                Self::rendered_diagram_from_output(request, rendered)
            }
            Err(error) => Err(krr_error_message(error)),
        }
    }
}

fn krr_renderer_cache_options() -> String {
    format!(
        "kdv={};mermaid={}:{};drawio={}:{};plantuml={}:{}",
        env!("CARGO_PKG_VERSION"),
        MERMAID_JS_VERSION,
        MERMAID_JS_CHECKSUM,
        DRAWIO_JS_VERSION,
        DRAWIO_JS_CHECKSUM,
        PLANTUML_JAR_VERSION,
        PLANTUML_JAR_CHECKSUM
    )
}

impl KrrDiagramRenderEngine {
    pub(super) fn rendered_diagram_from_output(
        request: DiagramRenderRequest<'_>,
        rendered: Result<katana_render_runtime::RenderOutput, katana_render_runtime::RenderError>,
    ) -> Result<RenderedDiagram, String> {
        match rendered {
            Ok(output) => {
                Self::validate_render_output(&output)?;
                Ok(RenderedDiagram {
                    node_id: request.node_id.to_string(),
                    kind: ExportHtmlOps::diagram_kind_label(&request.kind).to_string(),
                    svg: output.svg,
                })
            }
            Err(error) => Err(krr_error_message(error)),
        }
    }

    fn validate_render_output(output: &katana_render_runtime::RenderOutput) -> Result<(), String> {
        if output.diagnostics.errors.is_empty()
            && !output.svg.trim().is_empty()
            && output.width.is_finite()
            && output.height.is_finite()
            && output.width > 0.0
            && output.height > 0.0
        {
            return Ok(());
        }
        let diagnostics = output
            .diagnostics
            .errors
            .iter()
            .chain(&output.diagnostics.warnings)
            .cloned()
            .collect::<Vec<_>>();
        Err(if diagnostics.is_empty() && output.svg.trim().is_empty() {
            "diagram renderer returned empty SVG".to_string()
        } else if diagnostics.is_empty() {
            "diagram renderer returned no SVG dimensions".to_string()
        } else {
            diagnostics.join("; ")
        })
    }
}

pub(super) fn with_krr_plantuml_render_lock<T>(render: impl FnOnce() -> T) -> T {
    let _guard = krr_plantuml_render_guard();
    render()
}

fn krr_plantuml_render_guard() -> MutexGuard<'static, ()> {
    recover_mutex_guard(&KRR_PLANTUML_RENDER_LOCK)
}

pub(super) fn recover_mutex_guard<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(error) => error.into_inner(),
    }
}

fn krr_error_message(error: impl std::fmt::Display) -> String {
    error.to_string()
}
