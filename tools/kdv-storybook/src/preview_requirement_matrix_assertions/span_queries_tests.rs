use super::*;

impl<'a> PreviewRequirementAssertions<'a> {
    pub(super) fn surface_width(&self) -> usize {
        self.scene
            .surface
            .as_ref()
            .map_or(800, |surface| surface.width.max(1) as usize)
    }

    pub(super) fn has_link_span(&self, node: &UiNode) -> bool {
        node.props()
            .text
            .spans
            .iter()
            .any(|span| !span.link_target.is_empty())
            || node
                .children()
                .iter()
                .any(|child| self.has_link_span(child))
    }

    pub(super) fn has_link_target(&self, node: &UiNode, target: &str) -> bool {
        node.props()
            .text
            .spans
            .iter()
            .any(|span| span.link_target == target)
            || node
                .children()
                .iter()
                .any(|child| self.has_link_target(child, target))
    }

    pub(super) fn has_accessibility_label(&self, node: &UiNode, label: &str) -> bool {
        node.props().accessibility_label == label
            || node
                .children()
                .iter()
                .any(|child| self.has_accessibility_label(child, label))
    }

    pub(super) fn has_syntax_highlighted_code(&self, node: &UiNode) -> bool {
        let is_code = node.props().text.role == "code";
        let has_colored_span = node.props().text.spans.iter().any(Self::is_syntax_span);
        is_code && has_colored_span
            || node
                .children()
                .iter()
                .any(|child| self.has_syntax_highlighted_code(child))
    }

    pub(super) fn has_strikethrough_span(&self, node: &UiNode, text: &str) -> bool {
        node.props()
            .text
            .spans
            .iter()
            .any(|span| span.text == text && span.style.strikethrough)
            || node
                .children()
                .iter()
                .any(|child| self.has_strikethrough_span(child, text))
    }

    pub(super) fn is_syntax_span(span: &UiTextSpan) -> bool {
        span.style.monospace && span.style.color_rgba != NO_COLOR
    }
}
