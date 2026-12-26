use crate::KucViewerConfig;
use crate::catalog::{FixtureIoError, StorybookFixture};
use katana_document_viewer::KdvThemeSnapshot;
use katana_document_viewer::{
    DiagramViewportState, MarkdownSource, PreviewConfig, PreviewTheme, ViewerInteractionConfig,
    ViewerMode, ViewerSearchState, ViewerTaskState, ViewerTypographyConfig, ViewerViewport,
};
use katana_ui_core::render_model::{UiNode, UiNodeKind};
use katana_ui_core::theme::ThemeSnapshot;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

const STORYBOOK_WINDOW_ID: &str = "kdv-storybook";
const DOCUMENT_LINE_HEIGHT_RATIO: f32 = 23.0 / 14.0;

pub(crate) struct PreviewBuildSupport;

#[derive(Default)]
pub(crate) struct KucConfigState {
    pub(crate) diagram_viewports: BTreeMap<String, DiagramViewportState>,
    pub(crate) image_viewports: BTreeMap<String, DiagramViewportState>,
    pub(crate) task_state_overrides: BTreeMap<String, ViewerTaskState>,
    pub(crate) accordion_open_overrides: BTreeMap<String, bool>,
    pub(crate) copied_code_node_ids: BTreeSet<String>,
}

impl PreviewBuildSupport {
    pub(crate) fn count_image_surfaces(node: &UiNode) -> usize {
        usize::from(node.kind() == UiNodeKind::ImageSurface)
            + node
                .children()
                .iter()
                .map(Self::count_image_surfaces)
                .sum::<usize>()
    }

    pub(crate) fn source_for_fixture(
        fixture: &StorybookFixture,
    ) -> Result<MarkdownSource, Box<dyn std::error::Error>> {
        let source_path = fixture
            .path
            .canonicalize()
            .map_err(|err| FixtureIoError::new("canonicalize", &fixture.path, err))?;
        let document_id = Self::document_id_for_path(&source_path);
        let content = if Self::is_image_fixture(&source_path) {
            Self::file_uri_for_document_id(&document_id)
        } else {
            std::fs::read_to_string(&source_path)
                .map_err(|err| FixtureIoError::new("read", &source_path, err))?
        };
        Ok(MarkdownSource {
            content,
            document_id: Some(document_id),
        })
    }

    pub(crate) fn preview_config(
        viewport: ViewerViewport,
        scroll_y: f32,
        dark: bool,
        interaction: ViewerInteractionConfig,
        mode: ViewerMode,
        typography: ViewerTypographyConfig,
        search: ViewerSearchState,
    ) -> PreviewConfig {
        Self::preview_config_for_theme(
            viewport,
            scroll_y,
            Self::kdv_theme(dark),
            interaction,
            mode,
            typography,
            search,
        )
    }

    pub(crate) fn preview_config_for_theme(
        viewport: ViewerViewport,
        scroll_y: f32,
        theme: KdvThemeSnapshot,
        interaction: ViewerInteractionConfig,
        mode: ViewerMode,
        typography: ViewerTypographyConfig,
        search: ViewerSearchState,
    ) -> PreviewConfig {
        let interaction = Self::effective_interaction_for_mode(interaction, &mode);
        PreviewConfig {
            theme: PreviewTheme {
                name: theme.name.clone(),
                fingerprint: Self::theme_fingerprint(&theme),
            },
            mode,
            interaction,
            base_font_size: Some(f32::from(typography.preview_font_size)),
            line_height: Some(f32::from(typography.preview_font_size) * DOCUMENT_LINE_HEIGHT_RATIO),
            search,
            viewport,
            scroll_offset: scroll_y.max(0.0),
        }
    }

    fn effective_interaction_for_mode(
        mut interaction: ViewerInteractionConfig,
        mode: &ViewerMode,
    ) -> ViewerInteractionConfig {
        if *mode == ViewerMode::Slideshow {
            interaction.code_controls_enabled = false;
        }
        interaction
    }

    pub(crate) fn kuc_config(
        config: &PreviewConfig,
        theme: ThemeSnapshot,
        typography: ViewerTypographyConfig,
        state: KucConfigState,
    ) -> Result<KucViewerConfig, String> {
        Ok(KucViewerConfig::new(STORYBOOK_WINDOW_ID, config.viewport)
            .theme(Self::with_document_typography(theme, typography))
            .interaction(config.interaction.clone())
            .diagram_viewports(state.diagram_viewports)
            .image_viewports(state.image_viewports)
            .task_state_overrides(state.task_state_overrides)
            .accordion_open_overrides(state.accordion_open_overrides)
            .copied_code_node_ids(state.copied_code_node_ids))
    }

    pub(crate) fn with_document_typography(
        mut theme: ThemeSnapshot,
        typography: ViewerTypographyConfig,
    ) -> ThemeSnapshot {
        set_font_size(
            &mut theme,
            "document-body",
            f32::from(typography.preview_font_size),
            katana_ui_core::theme::FontFamily::Proportional,
        );
        set_font_size(
            &mut theme,
            "document-export-body",
            f32::from(typography.preview_font_size),
            katana_ui_core::theme::FontFamily::Proportional,
        );
        set_font_size(
            &mut theme,
            "document-code",
            f32::from(typography.preview_font_size.saturating_sub(2).max(10)),
            katana_ui_core::theme::FontFamily::Monospace,
        );
        set_font_size(
            &mut theme,
            "code",
            f32::from(typography.preview_font_size.saturating_sub(2).max(10)),
            katana_ui_core::theme::FontFamily::Monospace,
        );
        theme
    }
}

fn set_font_size(
    theme: &mut ThemeSnapshot,
    name: &str,
    size: f32,
    family: katana_ui_core::theme::FontFamily,
) {
    if let Some(font) = theme.fonts.iter_mut().find(|font| font.name == name) {
        font.size = size;
        return;
    }
    theme.fonts.push(katana_ui_core::theme::FontToken {
        name: name.to_string(),
        family,
        size,
        weight: 400,
    });
}

#[cfg(test)]
#[path = "preview_build_support_tests.rs"]
mod tests;

#[path = "preview_build_support/identity.rs"]
mod identity;
