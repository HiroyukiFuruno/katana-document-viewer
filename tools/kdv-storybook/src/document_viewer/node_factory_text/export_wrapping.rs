use super::{
    ASCII_TEXT_WIDTH_FACTOR, EXPORT_TEXT_LAYOUT_FONT_SIZE_PX, EXPORT_TEXT_MAX_CHARS,
    EXPORT_TEXT_WRAP_WIDTH_PX, KucNodeFactory, SPACE_TEXT_WIDTH_FACTOR, UiTextSpan, ViewerNode,
    ViewerNodeKind, ViewerTextSpan, WIDE_TEXT_WIDTH_FACTOR,
};

impl KucNodeFactory<'_> {
    pub(in super::super) fn export_wrapped_centered_html_label(
        &self,
        node: &ViewerNode,
    ) -> Option<String> {
        if !self.export_surface
            || !matches!(
                node.kind,
                ViewerNodeKind::Html {
                    role: katana_document_viewer::ViewerHtmlRole::Centered
                }
            )
            || node.text.chars().count() <= EXPORT_TEXT_MAX_CHARS
        {
            return None;
        }
        // KDV export は centered HTML の長文を58文字単位で行へ分割する。
        // KUC側にも同じ明示改行を渡し、広いhost幅で一行へ戻ることを防ぐ。
        Some(
            node.text
                .chars()
                .collect::<Vec<_>>()
                .chunks(EXPORT_TEXT_MAX_CHARS)
                .map(|chunk| chunk.iter().collect::<String>())
                .collect::<Vec<_>>()
                .join("\n"),
        )
    }

    pub(in super::super) fn export_wrapped_paragraph_spans(
        &self,
        node: &ViewerNode,
    ) -> Option<Vec<UiTextSpan>> {
        if !self.export_surface
            || !matches!(node.kind, ViewerNodeKind::Paragraph)
            || node.spans.is_empty()
        {
            return None;
        }
        let mut line_width = 0;
        let mut wrapped = Vec::new();
        for span in &node.spans {
            for segment in Self::export_text_segments(span) {
                let segment_width = Self::export_text_width(&segment.text);
                if line_width > 0 && line_width + segment_width > EXPORT_TEXT_WRAP_WIDTH_PX {
                    wrapped.push(UiTextSpan {
                        text: "\n".to_string(),
                        style: Self::text_span_style(span.style),
                        link_target: String::new(),
                    });
                    line_width = 0;
                }
                if line_width == 0 && segment.text.trim().is_empty() {
                    continue;
                }
                line_width += segment_width;
                wrapped.push(UiTextSpan {
                    text: segment.text,
                    style: Self::text_span_style(segment.style),
                    link_target: segment.link_target,
                });
            }
        }
        Some(wrapped)
    }

    pub(super) fn export_text_segments(span: &ViewerTextSpan) -> Vec<ViewerTextSpan> {
        let mut segments = Vec::new();
        let mut current = String::new();
        for character in span.text.chars() {
            current.push(character);
            if character.is_whitespace() {
                segments.push(ViewerTextSpan {
                    text: std::mem::take(&mut current),
                    style: span.style,
                    link_target: span.link_target.clone(),
                });
            }
        }
        if !current.is_empty() {
            segments.push(ViewerTextSpan {
                text: current,
                style: span.style,
                link_target: span.link_target.clone(),
            });
        }
        segments
    }

    pub(super) fn export_text_width(text: &str) -> u32 {
        text.chars()
            .map(|character| {
                let factor = if character.is_ascii_whitespace() {
                    SPACE_TEXT_WIDTH_FACTOR
                } else if Self::is_east_asian_wide(character) {
                    WIDE_TEXT_WIDTH_FACTOR
                } else {
                    ASCII_TEXT_WIDTH_FACTOR
                };
                EXPORT_TEXT_LAYOUT_FONT_SIZE_PX * factor
            })
            .sum::<f32>()
            .ceil() as u32
    }

    pub(super) fn is_east_asian_wide(character: char) -> bool {
        matches!(
            character as u32,
            0x1100..=0x115F
                | 0x2329..=0x232A
                | 0x2E80..=0xA4CF
                | 0xAC00..=0xD7A3
                | 0xF900..=0xFAFF
                | 0xFE10..=0xFE19
                | 0xFE30..=0xFE6F
                | 0xFF00..=0xFF60
                | 0xFFE0..=0xFFE6
        )
    }
}
