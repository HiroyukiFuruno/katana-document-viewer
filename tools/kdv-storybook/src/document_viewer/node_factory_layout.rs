use super::{
    KucNodeFactory, KucThemeBridge, UiDimension, UiNode, UiNodeKind, UiVisualRole, ViewerHtmlRole,
    ViewerNode, ViewerNodeKind,
};

impl<'a> KucNodeFactory<'a> {
    pub(super) fn plain_single_row_fit(&self, node: &ViewerNode) -> bool {
        if !cfg!(any(target_os = "linux", target_os = "windows"))
            || self.export_surface
            || !matches!(node.kind, ViewerNodeKind::Paragraph)
            || node.spans.is_empty()
            || node.text.contains('\n')
            || !node
                .spans
                .iter()
                .all(|span| span.style == Default::default() && span.link_target.is_empty())
            || node
                .spans
                .iter()
                .map(|s| s.text.as_str())
                .collect::<String>()
                != node.text
            || !self
                .viewer_node_plan_metrics
                .is_some_and(|m| node.rect.height >= m.body_row_height() * 1.75)
        {
            return false;
        }
        if let Some(fits) = self.plain_fit_by_id.borrow().get(&node.node_id.0).copied() {
            return fits;
        }
        let available = node.rect.width.min(self.content_width as f32);
        let advance = KucThemeBridge::measure_body_advance(&node.text, self.typography);
        let fits = self.measured_advance_fits(advance, available);
        self.plain_fit_by_id
            .borrow_mut()
            .insert(node.node_id.0.clone(), fits);
        fits
    }

    fn measured_advance_fits(&self, advance: Result<f32, String>, available: f32) -> bool {
        match advance {
            Ok(value) if value.is_finite() => value > 0.0 && value <= available,
            Ok(_) => {
                *self.measurement_error.borrow_mut() = Some("KUC body width is not finite".into());
                false
            }
            Err(error) => {
                *self.measurement_error.borrow_mut() = Some(error);
                false
            }
        }
    }

    pub(crate) fn take_measurement_error(&self) -> Option<String> {
        self.measurement_error.borrow_mut().take()
    }

    pub(super) fn node_with_viewer_height(&self, ui_node: UiNode, node: &ViewerNode) -> UiNode {
        let width = self.viewer_width_for_node(node, ui_node.kind());
        if ui_node.kind() == UiNodeKind::Text && self.plain_single_row_fit(node) {
            return Self::interactive_text_with_viewer_height(
                ui_node,
                node,
                width,
                UiDimension::Px(self.body_line_height.ceil() as u16),
            );
        }
        if ui_node.kind() == UiNodeKind::Text
            && matches!(node.kind, ViewerNodeKind::Paragraph)
            && !self.export_surface
            && let Some(height) = self.interactive_paragraph_height(node)
        {
            return Self::interactive_text_with_viewer_height(ui_node, node, width, height);
        }
        let common = ui_node
            .props()
            .common
            .clone()
            .semantic_node_id(node.node_id.0.clone());
        let ui_node = ui_node.common(common);
        if matches!(node.kind, ViewerNodeKind::Code { .. }) {
            return ui_node
                .stable_node_id(node.node_id.0.clone())
                .stable_state_id(node.node_id.0.clone());
        }
        if (ui_node.kind() == UiNodeKind::Text
            || matches!(node.kind, ViewerNodeKind::List)
            || Self::uses_native_interactive_html_height(node))
            && !self.export_surface
        {
            let ui_node = ui_node.width(width);
            if ui_node.kind() == UiNodeKind::Text && matches!(node.kind, ViewerNodeKind::Paragraph)
            {
                return ui_node
                    .height(Self::viewer_height(node))
                    .stable_node_id(node.node_id.0.clone())
                    .stable_state_id(node.node_id.0.clone());
            }
            return ui_node
                .stable_node_id(node.node_id.0.clone())
                .stable_state_id(node.node_id.0.clone());
        }
        let height = self.viewer_height_for_rendered_node(&ui_node, node);
        if Self::uses_media_row_wrapper(&ui_node, node) {
            return Self::media_row_wrapper(ui_node, node, width, height);
        }
        ui_node
            .width(width)
            .height(height)
            .stable_node_id(node.node_id.0.clone())
            .stable_state_id(node.node_id.0.clone())
    }

    pub(super) fn interactive_paragraph_height(&self, node: &ViewerNode) -> Option<UiDimension> {
        let source_line_height = self.source_body_line_height();
        let source_lines = node.rect.height / source_line_height;
        let rounded_lines = source_lines.round();
        if rounded_lines < 1.0 || (source_lines - rounded_lines).abs() > 0.01 {
            if node.source.line_column_range.end.line > node.source.line_column_range.start.line {
                // soft-wrap 後も KDV が計画した複数行段落は、host hit を計画高へ固定する。
                return Some(Self::viewer_height(node));
            }
            return None;
        }
        // KDV の確定行数を KUC の本文 baseline へ渡し、OS の font 幅による再折返し差を除く。
        let height = rounded_lines * self.body_line_height;
        Some(UiDimension::Px(
            height.ceil().min(f32::from(u16::MAX)) as u16
        ))
    }

    pub(super) fn uses_native_interactive_html_height(node: &ViewerNode) -> bool {
        matches!(
            node.kind,
            ViewerNodeKind::Html {
                role: ViewerHtmlRole::BadgeRow
            }
        ) || (matches!(
            node.kind,
            ViewerNodeKind::Html {
                role: ViewerHtmlRole::Centered
            }
        ) && node.spans.iter().any(|span| !span.link_target.is_empty()))
    }

    pub(super) fn uses_media_row_wrapper(ui_node: &UiNode, node: &ViewerNode) -> bool {
        matches!(node.kind, ViewerNodeKind::Diagram { .. })
            && ui_node.kind() == UiNodeKind::ImageSurface
            && matches!(
                ui_node.props().visual_role,
                UiVisualRole::MediaFrame | UiVisualRole::ExportMediaFrame
            )
    }
}

#[cfg(test)]
mod tests {
    use super::KucNodeFactory;

    #[test]
    fn width_measurement_failure_is_preserved_for_the_adapter() {
        let factory = KucNodeFactory::new(&[], 100);
        assert!(!factory.measured_advance_fits(Err("font error".into()), 100.0));
        assert_eq!(
            factory.take_measurement_error().as_deref(),
            Some("font error")
        );
        assert_eq!(factory.take_measurement_error(), None);
        assert!(!factory.measured_advance_fits(Ok(f32::NAN), 100.0));
        assert_eq!(
            factory.take_measurement_error().as_deref(),
            Some("KUC body width is not finite")
        );
        assert!(factory.measured_advance_fits(Ok(90.0), 100.0));
        assert!(!factory.measured_advance_fits(Ok(101.0), 100.0));
    }
}
