use super::{FrameRenderRequest, StorybookFrameRenderer, fullscreen_area, preview_area};
use crate::canvas::{Canvas, SurfaceArea};
use crate::frame_status::StorybookFrameStatus;
use crate::layout::preview_status_y;
use crate::palette::StorybookPalette;
use crate::preview::PreviewScene;
use katana_ui_core::render_model::UiNodeId;

impl StorybookFrameRenderer {
    pub(crate) fn draw_preview(
        canvas: &mut Canvas,
        request: &FrameRenderRequest<'_>,
        palette: StorybookPalette,
    ) {
        if let Some(scene) = request.scene
            && scene.fullscreen_diagram_active()
        {
            let area = fullscreen_area(request);
            canvas.fill_rect(
                0,
                0,
                request.width,
                request.height,
                palette.preview_background(),
            );
            Self::render_preview_content_direct(
                canvas,
                scene,
                area,
                request.hovered_node_id,
                request.hovered_action_node_id,
                request.animation_phase,
            );
            return;
        }
        let area = preview_area(request);
        canvas.fill_rect(
            area.x,
            area.y,
            area.width,
            area.height,
            palette.preview_background(),
        );
        if let Some(scene) = request.scene {
            Self::render_preview_content_direct(
                canvas,
                scene,
                area,
                request.hovered_node_id,
                request.hovered_action_node_id,
                request.animation_phase,
            );
            StorybookFrameStatus::draw(
                canvas,
                scene,
                area.x,
                preview_status_y(request.height),
                palette,
                request.last_command_label,
            );
        }
    }

    pub(crate) fn draw_preview_direct(
        canvas: &mut Canvas,
        request: &FrameRenderRequest<'_>,
        palette: StorybookPalette,
    ) {
        if let Some(scene) = request.scene
            && scene.fullscreen_diagram_active()
        {
            let area = fullscreen_area(request);
            canvas.fill_rect(
                0,
                0,
                request.width,
                request.height,
                palette.preview_background(),
            );
            Self::render_preview_content_direct(
                canvas,
                scene,
                area,
                request.hovered_node_id,
                request.hovered_action_node_id,
                request.animation_phase,
            );
            return;
        }
        let area = preview_area(request);
        canvas.fill_rect(
            area.x,
            area.y,
            area.width,
            area.height,
            palette.preview_background(),
        );
        if let Some(scene) = request.scene {
            Self::render_preview_content_direct(
                canvas,
                scene,
                area,
                request.hovered_node_id,
                request.hovered_action_node_id,
                request.animation_phase,
            );
            StorybookFrameStatus::draw(
                canvas,
                scene,
                area.x,
                preview_status_y(request.height),
                palette,
                request.last_command_label,
            );
        }
    }

    pub(crate) fn render_preview_content_direct(
        canvas: &mut Canvas,
        scene: &PreviewScene,
        area: SurfaceArea,
        hovered_node_id: Option<&str>,
        hovered_action_node_id: Option<&UiNodeId>,
        animation_phase: u16,
    ) {
        let slideshow_scroll_y = Self::slideshow_scroll_y(scene, area.scroll_y);
        let hovered_node_id = hovered_node_id.map(UiNodeId::from);
        let staged_tree = if hovered_node_id.is_some()
            || hovered_action_node_id.is_some()
            || animation_phase != 0
            || slideshow_scroll_y > 0
        {
            let hover_surface_tree = scene
                .tree
                .with_hover_surface_for_node_id(hovered_node_id.as_ref());
            let hovered_tree = hover_surface_tree.with_hovered_node_id(hovered_action_node_id);
            let animated_tree = hovered_tree.with_animation_phase(animation_phase);
            Some(if slideshow_scroll_y > 0 {
                animated_tree.with_scroll_area_offset_y(slideshow_scroll_y)
            } else {
                animated_tree
            })
        } else {
            None
        };
        let render_root = staged_tree
            .as_ref()
            .map_or_else(|| scene.tree.root(), |tree| tree.root());
        crate::frame_ui_surface::render_document_ui_tree_with_theme(
            canvas,
            render_root,
            SurfaceArea {
                x: area.x,
                y: area.y,
                width: area.width,
                height: area.height,
                scroll_y: Self::render_scroll_delta(scene, area.scroll_y),
            },
            &scene.theme,
            scene.typography,
            scene.export_surface,
            scene.document_typography,
        );
    }

    pub(crate) fn render_scroll_delta(scene: &PreviewScene, requested_scroll_y: f32) -> f32 {
        if scene.mode == katana_document_viewer::ViewerMode::Slideshow {
            return 0.0;
        }
        Self::remaining_scroll_delta(scene, requested_scroll_y)
    }

    pub(crate) fn slideshow_scroll_y(scene: &PreviewScene, requested_scroll_y: f32) -> u32 {
        if scene.mode != katana_document_viewer::ViewerMode::Slideshow {
            return 0;
        }
        requested_scroll_y.round().max(0.0) as u32
    }

    pub(crate) fn remaining_scroll_delta(scene: &PreviewScene, requested_scroll_y: f32) -> f32 {
        let tree_offset = scene.tree.root().props().scroll_area.offset_y as f32;
        (requested_scroll_y - tree_offset).max(0.0)
    }
}
