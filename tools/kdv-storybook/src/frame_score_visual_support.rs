use super::{KATANA_REFERENCE_PREVIEW_FONT_SIZE, PREVIEW_HEIGHT, SURFACE_WIDTH};
use crate::catalog::StorybookFixture;
use crate::preview::PreviewBuilder;
use katana_document_viewer::{
    BuildProfile, BuildRequest, DiagramRenderingBackend, DocumentSnapshotFactory, DocumentSource,
    ExportFormat, ExportRequest, ForgePipeline, KdvThemeSnapshot, KrrDiagramRenderEngine,
    SourceKind, SourceRevision, SourceUri, ViewerTypographyConfig, ViewerViewport,
};
use katana_markdown_model::{KatanaMarkdownModel, MarkdownInput};
use katana_ui_core::render_model::UiNode;
use std::path::{Path, PathBuf};
#[path = "frame_score_export_input.rs"]
mod export_input;
pub(super) struct StorybookSurface {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) rgba: Vec<u8>,
}

impl StorybookSurface {
    pub(super) fn render_native_export(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let path = workspace_root()?.join(format!("assets/fixtures/{path}"));
        let source = std::fs::read_to_string(&path)?;
        let content = export_input::ExportScoreInputNormalizer::normalize(&source);
        let document = KatanaMarkdownModel::parse(MarkdownInput::from_content(
            path.display().to_string(),
            content.clone(),
        ))?;
        let snapshot = DocumentSnapshotFactory::from_kmm(
            DocumentSource {
                uri: SourceUri(format!("file://{}", path.display())),
                kind: SourceKind::Markdown,
                revision: SourceRevision("storybook-score".to_string()),
                content,
            },
            document,
        );
        let theme = KdvThemeSnapshot::katana_light();
        let pipeline = ForgePipeline::new(DiagramRenderingBackend::new(KrrDiagramRenderEngine));
        let graph = pipeline.build(&BuildRequest {
            snapshot,
            profile: BuildProfile::markdown_export(),
            theme: theme.clone(),
        })?;
        let output = pipeline.export(&ExportRequest {
            graph,
            format: ExportFormat::Png,
            theme,
        })?;
        let image = image::load_from_memory(&output.artifact.bytes.bytes)?.to_rgba8();
        Ok(Self {
            width: image.width(),
            height: image.height(),
            rgba: image.into_raw(),
        })
    }

    pub(super) fn render_scene(
        path: &str,
    ) -> Result<crate::preview::PreviewScene, Box<dyn std::error::Error>> {
        let fixture = StorybookFixture {
            label: path.to_string(),
            path: workspace_root()?.join(format!("assets/fixtures/{path}")),
        };
        PreviewBuilder::default().build_surface_with_export_reference_theme(
            &fixture,
            ViewerViewport {
                width: SURFACE_WIDTH as f32,
                height: PREVIEW_HEIGHT,
            },
            ViewerTypographyConfig {
                preview_font_size: KATANA_REFERENCE_PREVIEW_FONT_SIZE,
            },
        )
    }
}

fn action_count(node: &UiNode, action: &str) -> usize {
    usize::from(node.props().interaction.value == action)
        + node
            .children()
            .iter()
            .map(|child| action_count(child, action))
            .sum::<usize>()
}

pub(super) fn assert_no_overlay_controls(node: &UiNode, fixture: &str) {
    assert_eq!(
        0,
        action_count(node, "copy-code"),
        "export score surface must exclude code copy controls for {fixture}"
    );
    assert_eq!(
        0,
        action_count(node, "copy-source"),
        "export score surface must exclude diagram copy controls for {fixture}"
    );
    assert_eq!(
        0,
        action_count(node, "fullscreen"),
        "export score surface must exclude diagram fullscreen controls for {fixture}"
    );
    assert_eq!(
        0,
        action_count(node, "zoom-in"),
        "export score surface must exclude diagram zoom controls for {fixture}"
    );
    assert_eq!(
        0,
        action_count(node, "reset-view"),
        "export score surface must exclude diagram reset controls for {fixture}"
    );
    let mut host_actions = Vec::new();
    collect_host_actions(node, &mut host_actions);
    assert!(
        host_actions
            .iter()
            .all(|action| !action.starts_with("diagram:") && !action.starts_with("code:")),
        "export score surface must not include media overlay host actions for {fixture}: {host_actions:?}"
    );
}

fn collect_host_actions(node: &UiNode, actions: &mut Vec<String>) {
    actions.extend(
        node.props()
            .common
            .host_actions
            .iter()
            .map(|action| action.action_id.clone()),
    );
    for child in node.children() {
        collect_host_actions(child, actions);
    }
}

pub(super) fn workspace_root() -> Result<PathBuf, std::io::Error> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            std::io::Error::other("storybook crate must be under workspace tools directory")
        })
}
