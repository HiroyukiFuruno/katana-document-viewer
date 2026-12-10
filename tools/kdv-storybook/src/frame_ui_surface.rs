use crate::canvas::SurfaceArea;
use crate::frame::FrameRenderRequest;
use crate::layout::{
    SIDEBAR_CONTENT_INSET, sidebar_content_height, sidebar_content_width, sidebar_content_x,
};
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::ViewerTypographyConfig;
use katana_ui_core::raster_host::UiTreeDocumentTypography;
use katana_ui_core::render_model::UiNode;
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::UiTreeSurfaceHost;
use std::cell::RefCell;

thread_local! {
    static DARK_RENDERER: RefCell<UiTreeSurfaceHost> =
        RefCell::new(UiTreeSurfaceHost::new(ThemeSnapshot::dark()));
    static LIGHT_RENDERER: RefCell<UiTreeSurfaceHost> =
        RefCell::new(UiTreeSurfaceHost::new(ThemeSnapshot::light()));
    static THEME_RENDERERS: RefCell<Vec<ThemeRendererCache>> = const { RefCell::new(Vec::new()) };
    static DOCUMENT_RENDERERS: RefCell<Vec<DocumentRendererCache>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn render_ui_tree_for_theme_flag(
    canvas: &mut crate::canvas::Canvas,
    root: &UiNode,
    area: SurfaceArea,
    dark: bool,
) {
    if dark {
        DARK_RENDERER.with(|renderer| renderer.borrow().render(canvas, root, area));
        return;
    }
    LIGHT_RENDERER.with(|renderer| renderer.borrow().render(canvas, root, area));
}

pub(crate) fn render_ui_tree_with_theme(
    canvas: &mut crate::canvas::Canvas,
    root: &UiNode,
    area: SurfaceArea,
    theme: &ThemeSnapshot,
) {
    if theme.eq(&ThemeSnapshot::dark()) {
        render_ui_tree_for_theme_flag(canvas, root, area, true);
        return;
    }
    if theme.eq(&ThemeSnapshot::light()) {
        render_ui_tree_for_theme_flag(canvas, root, area, false);
        return;
    }
    THEME_RENDERERS.with(|renderers| {
        let mut renderers = renderers.borrow_mut();
        let index = renderer_index(&mut renderers, theme);
        renderers[index].renderer.render(canvas, root, area);
    });
}

pub(crate) fn render_document_ui_tree_with_theme(
    canvas: &mut crate::canvas::Canvas,
    root: &UiNode,
    area: SurfaceArea,
    theme: &ThemeSnapshot,
    typography: ViewerTypographyConfig,
    export_surface: bool,
    document_typography: UiTreeDocumentTypography,
) {
    DOCUMENT_RENDERERS.with(|renderers| {
        let mut renderers = renderers.borrow_mut();
        let index = document_renderer_index(
            &mut renderers,
            theme,
            typography,
            export_surface,
            document_typography,
        );
        renderers[index].renderer.render(canvas, root, area);
    });
}

pub(crate) fn sidebar_area(request: &FrameRenderRequest<'_>) -> SurfaceArea {
    SurfaceArea {
        x: sidebar_content_x(),
        y: SIDEBAR_CONTENT_INSET,
        width: sidebar_content_width(),
        height: sidebar_content_height(request.height),
        scroll_y: 0.0,
    }
}

fn renderer_index(renderers: &mut Vec<ThemeRendererCache>, theme: &ThemeSnapshot) -> usize {
    if let Some(index) = renderers.iter().position(|cached| cached.theme.eq(theme)) {
        return index;
    }
    renderers.push(ThemeRendererCache {
        theme: theme.clone(),
        renderer: UiTreeSurfaceHost::new(theme.clone()),
    });
    renderers.len() - 1
}

struct ThemeRendererCache {
    theme: ThemeSnapshot,
    renderer: UiTreeSurfaceHost,
}

fn document_renderer_index(
    renderers: &mut Vec<DocumentRendererCache>,
    theme: &ThemeSnapshot,
    typography: ViewerTypographyConfig,
    export_surface: bool,
    document_typography: UiTreeDocumentTypography,
) -> usize {
    if let Some(index) = renderers.iter().position(|cached| {
        cached.theme.eq(theme)
            && cached.typography == typography
            && cached.export_surface == export_surface
    }) {
        return index;
    }
    renderers.push(DocumentRendererCache {
        theme: theme.clone(),
        typography,
        export_surface,
        renderer: if export_surface {
            KucThemeBridge::document_host_for_surface(theme.clone(), typography, true)
        } else {
            KucThemeBridge::document_host_with_typography(theme.clone(), document_typography)
        },
    });
    renderers.len() - 1
}

struct DocumentRendererCache {
    theme: ThemeSnapshot,
    typography: ViewerTypographyConfig,
    export_surface: bool,
    renderer: UiTreeSurfaceHost,
}

#[cfg(test)]
mod tests {
    use super::{DocumentRendererCache, document_renderer_index};
    use katana_document_viewer::ViewerTypographyConfig;
    use katana_ui_core::theme::ThemeSnapshot;

    #[test]
    fn document_renderer_cache_reuses_only_matching_surface_configuration() {
        let mut renderers = Vec::<DocumentRendererCache>::new();
        let theme = ThemeSnapshot::dark();
        let typography = ViewerTypographyConfig::default();

        let default_doc_typography =
            katana_ui_core::raster_host::UiTreeDocumentTypography::default();
        let first = document_renderer_index(
            &mut renderers,
            &theme,
            typography,
            false,
            default_doc_typography,
        );
        let repeated = document_renderer_index(
            &mut renderers,
            &theme,
            typography,
            false,
            default_doc_typography,
        );
        let other_typography = document_renderer_index(
            &mut renderers,
            &theme,
            ViewerTypographyConfig {
                preview_font_size: typography.preview_font_size + 1,
            },
            false,
            default_doc_typography,
        );
        let export = document_renderer_index(
            &mut renderers,
            &theme,
            typography,
            true,
            default_doc_typography,
        );

        assert_eq!(first, repeated);
        assert_ne!(first, other_typography);
        assert_ne!(first, export);
        assert_eq!(3, renderers.len());
    }
}
