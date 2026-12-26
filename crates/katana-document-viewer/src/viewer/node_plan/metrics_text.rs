use super::{
    ALERT_VERTICAL_PADDING, BASE_BODY_FONT_SIZE, BODY_BLOCK_HEIGHT, BODY_MAX_CHARS,
    COMPACT_BODY_BLOCK_HEIGHT, COMPACT_BODY_FONT_SIZE, SURFACE_CONTENT_WIDTH, TEXT_BLOCK_PADDING,
    ViewerNodeMetrics, ViewerNodePlanMetrics, ViewerTypographyConfig,
};

impl ViewerNodeMetrics {
    pub(super) fn wrapped_body_height(
        text: &str,
        typography: ViewerTypographyConfig,
        content_width: usize,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> f32 {
        let max_chars = Self::body_max_chars(content_width);
        let line_count = text
            .lines()
            .map(|line| Self::wrapped_body_line_count(line, max_chars))
            .sum::<usize>()
            .max(1) as f32;
        let body_block_height =
            Self::scaled_text_height(BODY_BLOCK_HEIGHT, COMPACT_BODY_BLOCK_HEIGHT, typography);
        let line_height = metrics.map_or_else(
            || Self::body_line_height(typography),
            |metrics| metrics.body_row_height(),
        );
        (line_count * line_height + TEXT_BLOCK_PADDING).max(body_block_height)
    }

    pub(super) fn alert_block_height(
        label: &str,
        text: &str,
        typography: ViewerTypographyConfig,
        content_width: usize,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> f32 {
        let max_chars = Self::body_max_chars(content_width);
        let body = Self::alert_body_text(label, text);
        let body_line_count = Self::alert_body_line_count(body, max_chars);
        let line_count = body_line_count + 1;
        let line_height = metrics.map_or_else(
            || Self::body_line_height(typography),
            |metrics| metrics.body_row_height(),
        );
        line_count as f32 * line_height + ALERT_VERTICAL_PADDING
    }

    pub(super) fn alert_body_line_count(body: &str, max_chars: usize) -> usize {
        if body.trim().is_empty() {
            return 0;
        }
        body.lines()
            .map(|line| Self::wrapped_body_line_count(line, max_chars))
            .sum()
    }

    pub(super) fn alert_body_text<'a>(label: &str, text: &'a str) -> &'a str {
        let prefix = text.get(..label.len());
        let suffix = text.get(label.len()..);
        if let (Some(prefix), Some(suffix)) = (prefix, suffix)
            && prefix.eq_ignore_ascii_case(label)
            && let Some(body) = suffix.strip_prefix(':')
        {
            return body.trim_start();
        }
        if let Some((_, body)) = text.split_once('\n') {
            return body;
        }
        text
    }

    pub(super) fn wrapped_body_line_count(line: &str, max_chars: usize) -> usize {
        line.chars().count().div_ceil(max_chars).max(1)
    }

    pub(super) fn body_max_chars(content_width: usize) -> usize {
        content_width
            .saturating_mul(BODY_MAX_CHARS)
            .checked_div(SURFACE_CONTENT_WIDTH)
            .unwrap_or(BODY_MAX_CHARS)
            .max(1)
    }

    pub(super) fn body_scale(typography: ViewerTypographyConfig) -> f32 {
        f32::from(typography.preview_font_size) / BASE_BODY_FONT_SIZE
    }

    pub(super) fn scaled_text_height(
        default_height: f32,
        compact_height: f32,
        typography: ViewerTypographyConfig,
    ) -> f32 {
        let font_size = f32::from(typography.preview_font_size);
        if font_size <= COMPACT_BODY_FONT_SIZE {
            return compact_height;
        }
        if font_size >= BASE_BODY_FONT_SIZE {
            return default_height * Self::body_scale(typography);
        }
        let t =
            (font_size - COMPACT_BODY_FONT_SIZE) / (BASE_BODY_FONT_SIZE - COMPACT_BODY_FONT_SIZE);
        compact_height + (default_height - compact_height) * t
    }
}
