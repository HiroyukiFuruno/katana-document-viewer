use super::adapter_slideshow;
use super::adapter_types::{KucViewerAdapter, KucViewerPlan};
use crate::document_viewer::config::KucViewerConfig;
use crate::document_viewer::node_factory::KucNodeFactory;
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::{PreviewOutput, ViewerNode, ViewerNodeKind, ViewerTableProjection};
use katana_document_viewer::{ViewerNodePlan, ViewerNodePlanner};
use katana_ui_core::atom::Text;
use katana_ui_core::layout::{Column, ScrollArea, ScrollAxis};
use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind, UiTree};
use katana_ui_core::surface::{PaintRequest, SurfaceMetrics};
use katana_ui_core_storybook::UiTreeRenderArea;

const EMPTY_VIEWER_TEXT: &str = "empty document";

impl KucViewerAdapter {
    pub fn render(&self, output: &PreviewOutput, config: &KucViewerConfig) -> KucViewerPlan {
        let node_plan = Self::node_plan(output, config);
        let (viewer_child, added_height) = Self::viewer_child(output, &node_plan, config);
        let content_height = Self::content_height(output, &node_plan, config) + added_height;
        let paint_request =
            Self::paint_request(config, output, &node_plan, content_height, viewer_child);
        KucViewerPlan {
            paint_request,
            node_plan,
            content_height,
        }
    }

    fn node_plan(output: &PreviewOutput, config: &KucViewerConfig) -> ViewerNodePlan {
        if output.input.viewport == config.viewport {
            return Self::node_plan_for_input(output, &output.input, config.export_surface);
        }
        let mut input = output.input.clone();
        input.viewport = config.viewport;
        Self::node_plan_for_input(output, &input, config.export_surface)
    }

    fn node_plan_for_input(
        output: &PreviewOutput,
        input: &katana_document_viewer::ViewerInput,
        export_surface: bool,
    ) -> ViewerNodePlan {
        if export_surface {
            return ViewerNodePlanner::create_export_surface(input, output.scroll_offset);
        }
        ViewerNodePlanner::create(input, output.scroll_offset)
    }

    fn paint_request(
        config: &KucViewerConfig,
        output: &PreviewOutput,
        node_plan: &ViewerNodePlan,
        content_height: f32,
        viewer_child: UiNode,
    ) -> PaintRequest {
        PaintRequest::new(config.window_id.clone(), Self::metrics(config)).with_tree(Self::tree(
            config,
            output,
            node_plan,
            content_height,
            viewer_child,
        ))
    }

    fn metrics(config: &KucViewerConfig) -> SurfaceMetrics {
        SurfaceMetrics::new(
            config.viewport.width,
            config.viewport.height,
            config.scale_factor,
            config.dpi,
        )
    }

    fn tree(
        config: &KucViewerConfig,
        output: &PreviewOutput,
        node_plan: &ViewerNodePlan,
        content_height: f32,
        viewer_child: UiNode,
    ) -> UiTree {
        let scroll: UiNode = ScrollArea::new()
            .axis(ScrollAxis::Vertical)
            .viewport(
                Self::logical_extent(config.viewport.width),
                Self::logical_extent(config.viewport.height),
            )
            .content_extent(
                Self::logical_extent(config.viewport.width),
                Self::logical_extent(content_height),
            )
            .offset(0, Self::logical_extent(output.scroll_offset))
            .child(viewer_child)
            .into();
        let viewer = Self::fullscreen_diagram_child(config, output, node_plan).unwrap_or(scroll);
        UiTree::new(
            adapter_slideshow::viewer_root_with_controls(viewer, output, config)
                .theme(&config.theme),
        )
    }

    fn viewer_child(
        output: &PreviewOutput,
        node_plan: &ViewerNodePlan,
        config: &KucViewerConfig,
    ) -> (UiNode, f32) {
        if node_plan.nodes.is_empty() {
            return (Text::new(EMPTY_VIEWER_TEXT).into(), 0.0);
        }
        let node_factory = Self::node_factory(
            output,
            config,
            Self::content_width(config.viewport.width, config),
            Self::media_content_width(config.viewport.width, config),
        );
        let mut column = Column::new();
        let mut cursor_y = 0.0;
        let mut added_height = 0.0;
        for (index, node) in node_plan.nodes.iter().enumerate() {
            column = Self::append_gap_from_plan(column, node.rect.y - cursor_y);
            let node_ui = node_factory.viewer_node(node);
            let node_ui = if !config.export_surface
                && matches!(node.kind, ViewerNodeKind::Heading { .. })
                && node_plan
                    .nodes
                    .get(index + 1)
                    .is_some_and(|next| matches!(next.kind, ViewerNodeKind::Table))
            {
                // 折り返しで自然高が計画高を超える場合も、見出しと表の重なりを防ぐ。
                let area = UiTreeRenderArea {
                    x: 0,
                    y: 0,
                    width: Self::content_width(config.viewport.width, config) as usize,
                    height: u16::MAX as usize,
                    scroll_y: 0.0,
                };
                let natural_height =
                    KucThemeBridge::document_host(config.theme.clone(), output.input.typography)
                        .document_node_hits(&node_ui, area)
                        .iter()
                        .filter(|hit| hit.node_id.as_str() == node.node_id.0)
                        .map(|hit| hit.rect.height)
                        .max()
                        .unwrap_or(0);
                let height = node.rect.height.max(natural_height as f32);
                added_height += height - node.rect.height;
                UiNode::new(UiNodeKind::Stack, "")
                    .height(Self::logical_height(height))
                    .child(node_ui)
            } else {
                node_ui
            };
            column = column.child(node_ui);
            cursor_y = node.rect.y + node.rect.height;
        }
        (Self::viewer_content_node(column, config), added_height)
    }

    fn fullscreen_diagram_child(
        config: &KucViewerConfig,
        output: &PreviewOutput,
        node_plan: &ViewerNodePlan,
    ) -> Option<UiNode> {
        let node = Self::fullscreen_diagram_node(config, node_plan)?;
        let viewport_width = Self::logical_extent(config.viewport.width);
        let viewport_height = Self::logical_extent(config.viewport.height);
        Some(
            Self::node_factory(output, config, viewport_width, viewport_width)
                .fullscreen_viewport_size(viewport_width, viewport_height)
                .viewer_node(node)
                .width(UiDimension::Px(
                    viewport_width.min(u32::from(u16::MAX)) as u16
                ))
                .height(UiDimension::Px(
                    viewport_height.min(u32::from(u16::MAX)) as u16
                )),
        )
    }

    fn fullscreen_diagram_node<'a>(
        config: &KucViewerConfig,
        node_plan: &'a ViewerNodePlan,
    ) -> Option<&'a ViewerNode> {
        let node_id = config
            .diagram_viewports
            .iter()
            .find_map(|(node_id, state)| state.fullscreen_open.then_some(node_id))?;
        node_plan.nodes.iter().find(|node| {
            node.node_id.0 == *node_id && matches!(node.kind, ViewerNodeKind::Diagram { .. })
        })
    }

    fn node_factory<'a>(
        output: &'a PreviewOutput,
        config: &'a KucViewerConfig,
        content_width: u32,
        media_max_width: u32,
    ) -> KucNodeFactory<'a> {
        KucNodeFactory::new(&output.input.artifacts, content_width)
            .table_projections(ViewerTableProjection::from_input(&output.input))
            .with_media_max_width(media_max_width)
            .typography(output.input.typography)
            .interaction(config.interaction.clone())
            .diagram_viewports(&config.diagram_viewports)
            .image_viewports(&config.image_viewports)
            .task_state_overrides(&config.task_state_overrides)
            .copied_code_node_ids(&config.copied_code_node_ids)
            .media_control_icons(&config.media_control_icons)
            .accordion_open_overrides(&config.accordion_open_overrides)
            .hovered_node_id(config.hovered_node_id.as_deref())
            .viewer_background(config.theme.color("background"))
            .table_backgrounds(
                config.theme.color("table-header-background"),
                config.theme.color("table-even-row-background"),
            )
            .export_surface(config.export_surface)
    }
}

#[cfg(test)]
mod tests {
    use super::{KucViewerAdapter, KucViewerConfig};
    use katana_document_viewer::ViewerViewport;
    use katana_ui_core::theme::ThemeSnapshot;

    #[test]
    fn preview_content_and_media_width_split_matches_katana_preview_contract() {
        let config = KucViewerConfig::new(
            "preview",
            ViewerViewport {
                width: 1280.0,
                height: 720.0,
            },
        );

        assert_eq!(1280, KucViewerAdapter::content_width(1280.0, &config));
        assert_eq!(1280, KucViewerAdapter::media_content_width(1280.0, &config));
        assert_eq!(0, KucViewerAdapter::padding_horizontal(&config));
        assert_eq!(0, KucViewerAdapter::padding_right(&config));
    }

    #[test]
    fn interactive_content_roi_has_no_internal_top_padding() {
        let light = KucViewerConfig::new(
            "preview-light",
            ViewerViewport {
                width: 1280.0,
                height: 720.0,
            },
        );
        let dark = KucViewerConfig::new(
            "preview-dark",
            ViewerViewport {
                width: 1280.0,
                height: 720.0,
            },
        )
        .theme(ThemeSnapshot::dark());

        assert_eq!(0, KucViewerAdapter::padding_top(&light));
        assert_eq!(0, KucViewerAdapter::padding_top(&dark));
    }

    #[test]
    fn export_content_width_keeps_document_page_padding() {
        let mut config = KucViewerConfig::new(
            "export",
            ViewerViewport {
                width: 1280.0,
                height: 720.0,
            },
        );
        config.export_surface = true;

        assert_eq!(1168, KucViewerAdapter::content_width(1280.0, &config));
        assert_eq!(56, KucViewerAdapter::padding_top(&config));
        assert_eq!(56, KucViewerAdapter::padding_right(&config));
    }
}
