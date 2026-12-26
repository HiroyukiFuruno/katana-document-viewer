use crate::KucDiagramControlResolver;
use crate::preview::PreviewScene;
use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind, UiTextSpan};
use katana_ui_core_storybook::{UiTreeRenderArea, UiTreeSurfaceHost};

const NO_COLOR: [u8; 4] = [0, 0, 0, 0];

pub(crate) struct PreviewRequirementAssertions<'a> {
    scene: &'a PreviewScene,
}

impl<'a> PreviewRequirementAssertions<'a> {
    pub(crate) fn new(scene: &'a PreviewScene) -> Self {
        Self { scene }
    }

    pub(crate) fn assert_role(&self, role: &str) {
        assert!(self.count_role(self.scene.tree.root(), role) > 0, "{role}");
    }

    pub(crate) fn assert_style(&self, style: &str) {
        assert!(
            self.count_style(self.scene.tree.root(), style) > 0,
            "{style}"
        );
    }

    pub(crate) fn assert_indented_list_depths(&self) {
        assert!(
            self.has_list_margin(self.scene.tree.root(), 40),
            "list depth 1 must reach KUC as common margin"
        );
        assert!(
            self.has_list_margin(self.scene.tree.root(), 80),
            "list depth 2 must reach KUC as common margin"
        );
    }

    pub(crate) fn assert_kind(&self, kind: UiNodeKind) {
        assert!(
            self.count_kind(self.scene.tree.root(), kind) > 0,
            "{kind:?}"
        );
    }

    pub(crate) fn assert_action(&self, action: &str) {
        assert!(
            self.count_action(self.scene.tree.root(), action) > 0,
            "{action}"
        );
    }

    pub(crate) fn assert_internal_diagram_action(&self, action: &str) {
        assert!(self.count_internal_diagram_action(action) > 0, "{action}");
    }

    pub(crate) fn assert_link_span(&self) {
        assert!(self.has_link_span(self.scene.tree.root()));
    }

    pub(crate) fn assert_link_target(&self, target: &str) {
        assert!(
            self.has_link_target(self.scene.tree.root(), target),
            "{target}"
        );
    }

    pub(crate) fn assert_accessibility_label(&self, label: &str) {
        assert!(
            self.has_accessibility_label(self.scene.tree.root(), label),
            "{label}"
        );
    }

    pub(crate) fn assert_syntax_highlighted_code(&self) {
        assert!(
            self.has_syntax_highlighted_code(self.scene.tree.root()),
            "syntax-highlighted code spans must reach KUC"
        );
    }

    pub(crate) fn assert_strikethrough_span(&self, text: &str) {
        assert!(
            self.has_strikethrough_span(self.scene.tree.root(), text),
            "{text}"
        );
    }
}

#[path = "preview_requirement_matrix_assertions/node_counts_tests.rs"]
mod node_counts;

#[path = "preview_requirement_matrix_assertions/span_queries_tests.rs"]
mod span_queries;
