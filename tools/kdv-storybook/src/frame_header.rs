use super::{FrameRenderRequest, StorybookFrameRenderer};
use crate::canvas::Canvas;
use crate::catalog::StorybookFixture;
use crate::frame_status::StorybookFrameStatus;
use crate::layout::{HEADER_HEIGHT, SIDEBAR_WIDTH, preview_content_width};
use crate::palette::StorybookPalette;
use crate::preview::PreviewScene;

impl StorybookFrameRenderer {
    pub(crate) fn draw_header(
        canvas: &mut Canvas,
        request: &FrameRenderRequest<'_>,
        palette: StorybookPalette,
    ) {
        canvas.fill_rect(
            SIDEBAR_WIDTH,
            0,
            request.width.saturating_sub(SIDEBAR_WIDTH),
            HEADER_HEIGHT,
            palette.header(),
        );
        let fixture = &request.fixtures[request.selected_index];
        let header_label = Self::fit_header_label(
            Self::header_document_label(fixture, request.scene),
            preview_content_width(request.width),
        );
        canvas.draw_text(SIDEBAR_WIDTH + 16, 14, &header_label, palette.text());
        if preview_content_width(request.width) < 420 {
            return;
        }
        let theme = if request.dark { "dark" } else { "light" };
        canvas.draw_text(
            request.width.saturating_sub(240),
            14,
            &format!(
                "{theme} {}",
                StorybookFrameStatus::viewer_mode_label(request.scene)
            ),
            palette.text(),
        );
    }

    pub(crate) fn fit_header_label(label: String, available_width: usize) -> String {
        const APPROX_HEADER_CHAR_WIDTH: usize = 8;
        const HEADER_SIDE_PADDING: usize = 32;
        let max_chars = available_width
            .saturating_sub(HEADER_SIDE_PADDING)
            .checked_div(APPROX_HEADER_CHAR_WIDTH)
            .unwrap_or(0);
        if max_chars == 0 || label.chars().count() <= max_chars {
            return label;
        }
        let keep = max_chars.saturating_sub(1).max(1);
        let mut truncated = label.chars().take(keep).collect::<String>();
        truncated.push('…');
        truncated
    }

    pub(crate) fn header_document_label(
        fixture: &StorybookFixture,
        scene: Option<&PreviewScene>,
    ) -> String {
        if !fixture.label.trim().is_empty() {
            return fixture.label.clone();
        }
        scene
            .map(|scene| scene.document_id.clone())
            .unwrap_or_else(|| "document".to_string())
    }
}

#[cfg(test)]
mod header_tests {
    use super::StorybookFrameRenderer;

    #[test]
    fn narrow_header_label_is_truncated_inside_preview_width() {
        let label =
            StorybookFrameRenderer::fit_header_label("katana/sample_basic.md".to_string(), 284);

        assert_eq!("katana/sample_basic.md", label);

        let long = StorybookFrameRenderer::fit_header_label(
            "katana/very/deep/path/with/a/long/document-name.md".to_string(),
            284,
        );

        assert!(long.ends_with('…'));
        assert!(long.chars().count() <= 31);
    }
}
