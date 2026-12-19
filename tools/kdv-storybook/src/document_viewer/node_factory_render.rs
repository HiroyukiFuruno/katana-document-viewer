use super::{
    Alignment, Divider, KATANA_HTML_PARENT_ROW_EXTRA_PX, KATANA_HTML_TOP_ADJUSTMENT_PX,
    KucNodeFactory, Row, Text, UiBorder, UiDimension, UiEdgeInsets, UiNode, ViewerHtmlRole,
    ViewerNode, ViewerNodeKind,
};

impl<'a> KucNodeFactory<'a> {
    pub(crate) fn viewer_node(&self, node: &ViewerNode) -> UiNode {
        let rendered = match &node.kind {
            ViewerNodeKind::Diagram { .. } | ViewerNodeKind::Image | ViewerNodeKind::Math => {
                self.media_node(node)
            }
            ViewerNodeKind::Code { .. } => self.code_node(node),
            ViewerNodeKind::Html {
                role: ViewerHtmlRole::Accordion,
            } => self.accordion_node(node),
            ViewerNodeKind::Html { .. } => self.html_node(node),
            ViewerNodeKind::Rule => {
                let rule_line_offset_px = node.rule_line_offset_px;
                let divider: UiNode = Divider::new("horizontal rule").into();
                let common = divider.props().common.clone().padding(UiEdgeInsets {
                    top: UiDimension::Px(rule_line_offset_px),
                    ..UiEdgeInsets::default()
                });
                divider
                    .width(UiDimension::Px(Self::rule_width(self.content_width)))
                    .common(common)
                    .border(UiBorder::solid(
                        if self.export_surface { 2 } else { 1 },
                        0,
                        "document.rule.border",
                    ))
            }
            ViewerNodeKind::Alert { .. } => self.alert_node(node),
            ViewerNodeKind::Table => self.table_node(node),
            ViewerNodeKind::List => self.list_node(node),
            ViewerNodeKind::BlockQuote => self.blockquote_node(node),
            ViewerNodeKind::FootnoteDefinition { .. } => self.footnote_node(node),
            _ => self.text_node(node),
        };
        self.hover_node_if_needed(self.node_with_viewer_height(rendered, node), node)
    }

    pub(super) fn html_node(&self, node: &ViewerNode) -> UiNode {
        self.html_badge_row_node(node)
            .or_else(|| self.html_image_node(node))
            .unwrap_or_else(|| self.text_node(node))
    }

    pub(super) fn text_node(&self, node: &ViewerNode) -> UiNode {
        let recovery_spans = Self::normalizable_html_data_image_source_spans(node);
        let export_wrapped_spans = self.export_wrapped_paragraph_spans(node);
        let export_wrapped_label = self.export_wrapped_centered_html_label(node);
        let mut text = Text::new(
            export_wrapped_spans
                .as_ref()
                .map(|spans| {
                    spans
                        .iter()
                        .map(|span| span.text.as_str())
                        .collect::<String>()
                })
                .or_else(|| export_wrapped_label.clone())
                .unwrap_or_else(|| Self::text_label(node)),
        )
        .font_role(self.font_role_for_node(node))
        .text_role(self.text_role_for_node(node))
        .wrap(Self::text_wrap_for_node(node))
        .selectable(self.interaction.selection_enabled);
        if let Some(spans) = recovery_spans {
            text = text.text_spans(spans);
        } else if let Some(spans) = export_wrapped_spans {
            text = text.text_spans(spans);
        } else if export_wrapped_label.is_none()
            && !node.spans.is_empty()
            && !Self::is_html_image_source_recovery(node)
        {
            text = text.text_spans(Self::text_spans(&node.spans));
        }
        if self.plain_single_row_fit(node) {
            text = text.wrap(katana_ui_core::render_model::UiTextWrapMode::NoWrap);
        }
        let rendered: UiNode = text.into();
        let rendered = self.html_margin_node(rendered, node);
        let rendered = self.markdown_content_origin_node(rendered, node);
        let rendered = self.centered_link_row_node(rendered, node);
        if node.spans.iter().any(|span| !span.link_target.is_empty()) {
            return rendered
                .stable_node_id(node.node_id.0.clone())
                .stable_state_id(node.node_id.0.clone());
        }
        rendered
    }

    pub(super) fn markdown_content_origin_node(
        &self,
        ui_node: UiNode,
        node: &ViewerNode,
    ) -> UiNode {
        if self.export_surface
            || !matches!(
                node.kind,
                ViewerNodeKind::Heading { .. } | ViewerNodeKind::Paragraph
            )
        {
            return ui_node;
        }
        ui_node.margin(UiEdgeInsets {
            left: UiDimension::Px(node.rect.x.round().max(0.0) as u16),
            ..UiEdgeInsets::default()
        })
    }

    pub(super) fn centered_link_row_node(&self, ui_node: UiNode, node: &ViewerNode) -> UiNode {
        if self.export_surface
            || !matches!(
                node.kind,
                ViewerNodeKind::Html {
                    role: ViewerHtmlRole::Centered
                }
            )
            || !node.spans.iter().any(|span| !span.link_target.is_empty())
        {
            return ui_node;
        }
        UiNode::from(Row::new().align(Alignment::Center).child(ui_node))
            .height(UiDimension::Px(self.interactive_html_parent_row_height()))
    }

    pub(super) fn interactive_html_parent_row_height(&self) -> u16 {
        // 計画と異なる固定行高を使うとリンク行ごとに後続の見出しがずれる。
        if cfg!(any(target_os = "linux", target_os = "windows"))
            && let Some(metrics) = self.viewer_node_plan_metrics
        {
            let height = metrics.body_row_height()
                + f32::from(KATANA_HTML_TOP_ADJUSTMENT_PX)
                + KATANA_HTML_PARENT_ROW_EXTRA_PX;
            return if cfg!(target_os = "windows") {
                height.ceil() as u16
            } else {
                height.round() as u16
            };
        }
        (f32::from(self.typography.preview_font_size) * 1.5
            + f32::from(KATANA_HTML_TOP_ADJUSTMENT_PX)
            + KATANA_HTML_PARENT_ROW_EXTRA_PX)
            .ceil()
            .min(f32::from(u16::MAX)) as u16
    }

    pub(super) fn html_margin_node(&self, ui_node: UiNode, node: &ViewerNode) -> UiNode {
        if !matches!(node.kind, ViewerNodeKind::Html { .. }) || node.html_margin_left_px == 0 {
            return ui_node;
        }
        let common = ui_node.props().common.clone().margin(UiEdgeInsets {
            left: UiDimension::Px(node.html_margin_left_px),
            ..UiEdgeInsets::default()
        });
        ui_node.common(common)
    }
}
