use super::{CODE_FONT_ROLE, KucNodeFactory, KucNodeLabels};
use katana_document_viewer::{ViewerNode, ViewerNodeKind, ViewerTextSpan, ViewerTextStyle};
use katana_ui_core::atom::Text;
use katana_ui_core::render_model::{UiNode, UiTextSpan, UiTextSpanStyle, UiTextWrapMode};

const KATANA_LONG_MARKDOWN_HEADING_2_MIN_HEIGHT_PX: f32 = 47.0;
const KATANA_LONG_MARKDOWN_HEADING_2_TEXT_ROLE: &str = "heading-2-long";
const EXPORT_TEXT_MAX_CHARS: usize = 58;
const EXPORT_TEXT_WRAP_WIDTH_PX: u32 = 1168;
const EXPORT_TEXT_LAYOUT_FONT_SIZE_PX: f32 = 24.0;
const ASCII_TEXT_WIDTH_FACTOR: f32 = 0.58;
const SPACE_TEXT_WIDTH_FACTOR: f32 = 0.35;
const WIDE_TEXT_WIDTH_FACTOR: f32 = 1.0;

impl KucNodeFactory<'_> {
    pub(super) fn text_role_for_node(&self, node: &ViewerNode) -> &'static str {
        if self.export_surface {
            return KucNodeLabels::export_surface_text_role(&node.kind);
        }
        if Self::uses_katana_long_markdown_heading_2_metrics(node) {
            return KATANA_LONG_MARKDOWN_HEADING_2_TEXT_ROLE;
        }
        KucNodeLabels::text_role(&node.kind)
    }

    pub(super) fn font_role_for_node(&self, node: &ViewerNode) -> &'static str {
        if Self::is_inline_code_only_node(node) {
            return CODE_FONT_ROLE;
        }
        if self.export_surface {
            return KucNodeLabels::export_surface_font_role(&node.kind);
        }
        KucNodeLabels::font_role(&node.kind)
    }

    pub(super) fn text_label(node: &ViewerNode) -> String {
        if Self::is_normalizable_html_data_image_source(node) {
            return String::new();
        }
        if Self::is_html_image_source_recovery(node) {
            return node.text.clone();
        }
        if !matches!(node.kind, ViewerNodeKind::Table) && !node.spans.is_empty() {
            return node
                .spans
                .iter()
                .map(|span| span.text.as_str())
                .collect::<String>();
        }
        KucNodeLabels::label(node)
    }

    pub(super) fn text_with_role(&self, label: String, text_role: &'static str) -> UiNode {
        Text::new(label)
            .font_role(CODE_FONT_ROLE)
            .text_role(text_role)
            .selectable(self.interaction.selection_enabled)
            .into()
    }

    pub(super) fn text_wrap_for_node(node: &ViewerNode) -> UiTextWrapMode {
        if matches!(node.kind, ViewerNodeKind::Code { .. })
            || Self::is_html_image_source_recovery(node)
        {
            return UiTextWrapMode::NoWrap;
        }
        UiTextWrapMode::Wrap
    }

    pub(super) fn is_html_image_source_recovery(node: &ViewerNode) -> bool {
        matches!(node.kind, ViewerNodeKind::Html { .. })
            && katana_document_viewer::HtmlFragmentNormalizer::has_malformed_image_source_attribute(
                &node.source.raw.text,
            )
    }

    fn is_normalizable_html_data_image_source(node: &ViewerNode) -> bool {
        if !Self::is_html_image_source_recovery(node) {
            return false;
        }
        let normalized =
            katana_document_viewer::HtmlFragmentNormalizer::normalize(&node.source.raw.text);
        normalized.contains("data:image/svg+xml")
            && !katana_document_viewer::HtmlFragmentNormalizer::has_malformed_image_source_attribute(
                &normalized,
            )
    }

    pub(super) fn normalizable_html_data_image_source_spans(
        node: &ViewerNode,
    ) -> Option<Vec<UiTextSpan>> {
        if !Self::is_normalizable_html_data_image_source(node) {
            return None;
        }
        Some(vec![UiTextSpan {
            text: node.text.clone(),
            style: UiTextSpanStyle::default(),
            link_target: String::new(),
        }])
    }

    fn is_inline_code_only_node(node: &ViewerNode) -> bool {
        !node.spans.is_empty()
            && node
                .spans
                .iter()
                .all(|span| span.style.inline_code || span.text.trim().is_empty())
    }

    fn uses_katana_long_markdown_heading_2_metrics(node: &ViewerNode) -> bool {
        matches!(node.kind, ViewerNodeKind::Heading { level: 2 })
            && node.rect.height >= KATANA_LONG_MARKDOWN_HEADING_2_MIN_HEIGHT_PX
    }

    pub(super) fn text_spans(spans: &[ViewerTextSpan]) -> Vec<UiTextSpan> {
        spans
            .iter()
            .map(|span| UiTextSpan {
                text: span.text.clone(),
                style: Self::text_span_style(span.style),
                link_target: span.link_target.clone(),
            })
            .collect()
    }

    fn text_span_style(style: ViewerTextStyle) -> UiTextSpanStyle {
        UiTextSpanStyle {
            bold: style.bold,
            italic: style.italic,
            monospace: style.monospace,
            underline: style.underline,
            strikethrough: style.strikethrough,
            highlight: style.highlight,
            current_highlight: style.current_highlight,
            inline_code: style.inline_code,
            inline_math: style.inline_math,
            emoji: style.emoji,
            color_rgba: style.color_rgba,
        }
    }
}

#[path = "node_factory_text/export_wrapping.rs"]
mod export_wrapping;
