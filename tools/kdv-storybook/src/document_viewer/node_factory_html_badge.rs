use super::KucNodeFactory;
use super::html_badge_parser::HtmlBadgeRow;
use katana_document_viewer::{ViewerHtmlRole, ViewerNode, ViewerNodeKind};
use katana_ui_core::render_model::UiNode;

const INTERACTIVE_BADGE_ROW_HEIGHT: u32 = 29;
const INTERACTIVE_BADGE_DRAW_HEIGHT: u32 = 20;
const EXPORT_BADGE_ROW_HEIGHT: u32 = 46;
const SHIELDS_BADGE_HEIGHT: u32 = 20;
const SHIELDS_BADGE_HORIZONTAL_PADDING: u32 = 5;
const SHIELDS_BADGE_TEXT_BASELINE: u32 = 14;
const SHIELDS_BADGE_TEXT_SCALE: u32 = 10;
const BADGE_LABEL_BACKGROUND: &str = "#555555";
const BADGE_TEXT_COLOR: &str = "#ffffff";
const BADGE_CORNER_RADIUS: u32 = 3;
const COMPACT_FONT_SIZE: u16 = 14;
const FULL_FONT_SIZE: u16 = 24;
const COMPACT_BADGE_METRICS: BadgeRenderMetrics = BadgeRenderMetrics {
    row_height: INTERACTIVE_BADGE_ROW_HEIGHT,
    surface_height: INTERACTIVE_BADGE_DRAW_HEIGHT,
    height: INTERACTIVE_BADGE_DRAW_HEIGHT,
    vertical_margin: 0,
    horizontal_gap: 4,
};
const FULL_BADGE_METRICS: BadgeRenderMetrics = BadgeRenderMetrics {
    row_height: EXPORT_BADGE_ROW_HEIGHT,
    surface_height: EXPORT_BADGE_ROW_HEIGHT,
    height: 26,
    vertical_margin: 10,
    horizontal_gap: 10,
};

#[derive(Clone, Copy)]
struct BadgeRenderMetrics {
    row_height: u32,
    surface_height: u32,
    height: u32,
    vertical_margin: u32,
    horizontal_gap: u32,
}

impl BadgeRenderMetrics {
    fn from_preview_font_size(font_size: u16) -> Self {
        if font_size <= COMPACT_FONT_SIZE {
            return Self::compact();
        }
        if font_size >= FULL_FONT_SIZE {
            return Self::full();
        }
        Self::interpolate(Self::compact(), Self::full(), font_size)
    }

    fn compact() -> Self {
        COMPACT_BADGE_METRICS
    }

    fn full() -> Self {
        FULL_BADGE_METRICS
    }

    fn interpolate(compact: Self, full: Self, font_size: u16) -> Self {
        let span = (FULL_FONT_SIZE - COMPACT_FONT_SIZE) as f32;
        let ratio = (font_size - COMPACT_FONT_SIZE) as f32 / span;
        Self {
            row_height: interpolate_u32(compact.row_height, full.row_height, ratio),
            height: interpolate_u32(compact.height, full.height, ratio),
            surface_height: interpolate_u32(compact.surface_height, full.surface_height, ratio),
            vertical_margin: interpolate_u32(compact.vertical_margin, full.vertical_margin, ratio),
            horizontal_gap: interpolate_u32(compact.horizontal_gap, full.horizontal_gap, ratio),
        }
    }

    fn shields_scale(self) -> f32 {
        self.height as f32 / SHIELDS_BADGE_HEIGHT as f32
    }
}

impl<'a> KucNodeFactory<'a> {
    pub(super) fn html_badge_row_node(&self, node: &ViewerNode) -> Option<UiNode> {
        if !matches!(
            node.kind,
            ViewerNodeKind::Html {
                role: ViewerHtmlRole::BadgeRow
            }
        ) {
            return None;
        }
        let row = HtmlBadgeRow::parse(&node.source.raw.text)?;
        let metrics = self.badge_render_metrics();
        let width = self.content_width.max(svg::row_width(&row, metrics));
        let svg = svg::badge_row_svg(&row, width, metrics);
        let surface = katana_document_viewer::ViewerImageSurfaceFactory::from_svg_str(
            format!("html-badge-row:{}", node.node_id.0),
            &svg,
            width,
        )
        .ok()?;
        // 画像自体の寸法は変えず、リンク行と同じ高さを確保する。
        let height = if cfg!(target_os = "windows") && !self.export_surface {
            metrics
                .row_height
                .max(u32::from(self.interactive_html_parent_row_height()))
        } else {
            metrics.row_height
        };
        surface::html_badge_surface_node(node, surface, height)
    }

    fn badge_render_metrics(&self) -> BadgeRenderMetrics {
        if self.export_surface {
            return BadgeRenderMetrics::full();
        }
        BadgeRenderMetrics::from_preview_font_size(self.typography.preview_font_size)
    }
}

fn interpolate_u32(start: u32, end: u32, ratio: f32) -> u32 {
    (start as f32 + (end as f32 - start as f32) * ratio).round() as u32
}

#[path = "node_factory_html_badge_glyphs.rs"]
mod glyphs;
#[path = "node_factory_html_badge_surface.rs"]
mod surface;
#[path = "node_factory_html_badge_svg.rs"]
mod svg;

#[cfg(test)]
#[path = "node_factory_html_badge_tests_metrics.rs"]
mod tests_metrics;
#[cfg(test)]
#[path = "node_factory_html_badge_tests_render.rs"]
mod tests_render;
