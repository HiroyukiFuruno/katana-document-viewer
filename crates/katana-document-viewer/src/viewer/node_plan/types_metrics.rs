/// Optional physical row metrics supplied by a renderer integration.
///
/// The planner keeps the values as neutral scalars so the KUC font types do
/// not cross the viewer API boundary.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewerNodePlanMetrics {
    body_row_height: f32,
    heading_row_heights: [f32; 6],
    newline_advance: f32,
    item_spacing_y: Option<f32>,
}

impl ViewerNodePlanMetrics {
    pub fn new(body_row_height: f32, heading_row_heights: [f32; 6]) -> Self {
        assert!(
            Self::values_are_valid(body_row_height, heading_row_heights),
            "viewer node plan metrics must be finite and positive"
        );
        Self {
            body_row_height,
            heading_row_heights,
            newline_advance: body_row_height,
            item_spacing_y: None,
        }
    }

    /// Creates metrics with the measured advance of one CommonMark newline.
    ///
    /// The scalar is renderer-neutral; integrations may derive it from their
    /// native `label("\\n")` layout without exposing renderer types here.
    pub fn new_with_newline_advance(
        body_row_height: f32,
        heading_row_heights: [f32; 6],
        newline_advance: f32,
    ) -> Self {
        assert!(
            Self::values_are_valid_with_newline(
                body_row_height,
                heading_row_heights,
                newline_advance,
            ),
            "viewer node plan metrics must be finite and positive"
        );
        Self {
            body_row_height,
            heading_row_heights,
            newline_advance,
            item_spacing_y: None,
        }
    }

    /// Creates metrics that reproduce the section cursor transition used by
    /// the native Markdown renderer. The planner keeps the rounding inputs as
    /// neutral scalars and does not expose renderer types.
    pub fn new_with_layout(
        body_row_height: f32,
        heading_row_heights: [f32; 6],
        newline_advance: f32,
        item_spacing_y: f32,
    ) -> Self {
        assert!(
            Self::values_are_valid_with_layout(
                body_row_height,
                heading_row_heights,
                newline_advance,
                item_spacing_y,
            ),
            "viewer node plan layout metrics must be finite and positive"
        );
        Self {
            body_row_height,
            heading_row_heights,
            newline_advance,
            item_spacing_y: Some(item_spacing_y),
        }
    }

    pub fn try_new_with_newline_advance(
        body_row_height: f32,
        heading_row_heights: [f32; 6],
        newline_advance: f32,
    ) -> Option<Self> {
        Self::values_are_valid_with_newline(body_row_height, heading_row_heights, newline_advance)
            .then_some(Self {
                body_row_height,
                heading_row_heights,
                newline_advance,
                item_spacing_y: None,
            })
    }

    pub fn try_new(body_row_height: f32, heading_row_heights: [f32; 6]) -> Option<Self> {
        Self::values_are_valid(body_row_height, heading_row_heights)
            .then(|| Self::new(body_row_height, heading_row_heights))
    }

    pub fn heading_row_height(self, level: u8) -> f32 {
        self.heading_row_heights[level.saturating_sub(1).min(5) as usize]
    }

    pub fn body_row_height(self) -> f32 {
        self.body_row_height
    }

    pub fn newline_advance(self) -> f32 {
        self.newline_advance
    }

    pub fn diagram_to_heading_gap(self, level: u8) -> f32 {
        self.newline_advance + (self.heading_row_height(level) - self.body_row_height) / 2.0
    }

    pub fn rule_to_heading_gap(self) -> Option<f32> {
        Some(self.newline_advance + self.item_spacing_y?)
    }

    /// Derives the heading-to-diagram gap from the complete section advance.
    /// The rounding mirrors egui's `Rect::round_ui` in logical coordinates.
    pub fn heading_to_diagram_gap(self, level: u8) -> Option<f32> {
        let heading_height = self.heading_row_height(level);
        let section_advance = self.section_transition_advance(level)?;
        Some(section_advance - heading_height - self.diagram_to_heading_gap(level))
    }

    /// Returns the full cursor advance measured from one diagram section to
    /// the next diagram section through its heading.
    pub(crate) fn section_transition_advance(self, level: u8) -> Option<f32> {
        let spacing = self.item_spacing_y?;
        let heading_height = self.heading_row_height(level);
        const GUI_ROUNDING: f32 = 1.0 / 32.0;
        Some(
            ((self.body_row_height + heading_height) / GUI_ROUNDING).round() * GUI_ROUNDING
                + 2.0 * spacing,
        )
    }

    fn values_are_valid(body_row_height: f32, heading_row_heights: [f32; 6]) -> bool {
        Self::values_are_valid_with_newline(body_row_height, heading_row_heights, body_row_height)
    }

    fn values_are_valid_with_newline(
        body_row_height: f32,
        heading_row_heights: [f32; 6],
        newline_advance: f32,
    ) -> bool {
        body_row_height.is_finite()
            && body_row_height > 0.0
            && newline_advance.is_finite()
            && newline_advance > 0.0
            && heading_row_heights
                .into_iter()
                .all(|height| height.is_finite() && height > 0.0)
    }

    fn values_are_valid_with_layout(
        body_row_height: f32,
        heading_row_heights: [f32; 6],
        newline_advance: f32,
        item_spacing_y: f32,
    ) -> bool {
        Self::values_are_valid_with_newline(body_row_height, heading_row_heights, newline_advance)
            && item_spacing_y.is_finite()
            && item_spacing_y >= 0.0
    }
}
