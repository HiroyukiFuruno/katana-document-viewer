use super::types::{ViewerHtmlRole, ViewerNodeKind, ViewerNodePlanMetrics};
use crate::viewer::code_block_metrics::ViewerCodeBlockMetrics;
use crate::viewer::settings_update::ViewerTypographyConfig;

const BASE_BODY_FONT_SIZE: f32 = 24.0;
const HEADING_1_BLOCK_HEIGHT: f32 = 92.0;
const HEADING_2_BLOCK_HEIGHT: f32 = 78.0;
const HEADING_DEFAULT_BLOCK_HEIGHT: f32 = 66.0;
const DIAGRAM_BLOCK_HEIGHT: f32 = 180.0;
const MEDIA_BLOCK_HEIGHT: f32 = 160.0;
const BADGE_ROW_BLOCK_HEIGHT: f32 = 46.0;
const SURFACE_CONTENT_WIDTH: usize = 1168;
const RULE_BLOCK_HEIGHT: f32 = 34.0;
const BODY_BLOCK_HEIGHT: f32 = 46.0;
const BODY_LINE_HEIGHT: f32 = 46.0;
const ALERT_VERTICAL_PADDING: f32 = 32.0;
const COMPACT_BODY_FONT_SIZE: f32 = 14.0;
const COMPACT_HEADING_1_BLOCK_HEIGHT: f32 = 43.0;
const COMPACT_HEADING_2_BLOCK_HEIGHT: f32 = 34.0;
const COMPACT_HEADING_DEFAULT_BLOCK_HEIGHT: f32 = 30.0;
const COMPACT_LONG_HEADING_2_EXTRA_HEIGHT: f32 = 13.0;
const LONG_HEADING_2_MIN_CHARS: usize = 64;
const COMPACT_BODY_BLOCK_HEIGHT: f32 = 20.0;
const COMPACT_BODY_LINE_HEIGHT: f32 = 23.0;
const BODY_MAX_CHARS: usize = 58;
const TEXT_BLOCK_PADDING: f32 = 0.0;

pub(super) struct ViewerNodeMetrics;

impl ViewerNodeMetrics {
    pub(super) fn block_height(
        kind: &ViewerNodeKind,
        text: &str,
        typography: ViewerTypographyConfig,
    ) -> f32 {
        Self::block_height_with_width(kind, text, typography, SURFACE_CONTENT_WIDTH)
    }

    pub(super) fn block_height_with_width(
        kind: &ViewerNodeKind,
        text: &str,
        typography: ViewerTypographyConfig,
        content_width: usize,
    ) -> f32 {
        Self::block_height_with_profile(kind, text, typography, content_width, None)
    }

    pub(super) fn block_height_with_profile(
        kind: &ViewerNodeKind,
        text: &str,
        typography: ViewerTypographyConfig,
        content_width: usize,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> f32 {
        match kind {
            ViewerNodeKind::Heading { level } => {
                Self::heading_with_optional_metrics(*level, text, typography, metrics)
            }
            ViewerNodeKind::Code { .. } | ViewerNodeKind::Math => {
                Self::code_block_height(text, typography)
            }
            ViewerNodeKind::Diagram { .. } => DIAGRAM_BLOCK_HEIGHT,
            ViewerNodeKind::Table => {
                Self::wrapped_body_height(text, typography, content_width, metrics)
            }
            ViewerNodeKind::Image => MEDIA_BLOCK_HEIGHT,
            ViewerNodeKind::Html { role } => {
                Self::html_block_height(*role, text, typography, content_width, metrics)
            }
            ViewerNodeKind::Alert { label } => {
                Self::alert_block_height(label, text, typography, content_width, metrics)
            }
            ViewerNodeKind::Rule => RULE_BLOCK_HEIGHT,
            _ => Self::wrapped_body_height(text, typography, content_width, metrics),
        }
    }

    fn heading_with_optional_metrics(
        level: u8,
        text: &str,
        typography: ViewerTypographyConfig,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> f32 {
        metrics.map_or_else(
            || Self::markdown_heading_height(level, text, typography),
            |metrics| Self::markdown_heading_height_with_profile(level, text, typography, metrics),
        )
    }

    pub(super) fn body_line_height(typography: ViewerTypographyConfig) -> f32 {
        Self::scaled_text_height(BODY_LINE_HEIGHT, COMPACT_BODY_LINE_HEIGHT, typography)
    }

    #[cfg(test)]
    pub(super) fn default_typography() -> ViewerTypographyConfig {
        ViewerTypographyConfig {
            preview_font_size: BASE_BODY_FONT_SIZE as u16,
        }
    }

    fn html_block_height(
        role: ViewerHtmlRole,
        text: &str,
        typography: ViewerTypographyConfig,
        content_width: usize,
        metrics: Option<&ViewerNodePlanMetrics>,
    ) -> f32 {
        match role {
            ViewerHtmlRole::Heading { level, .. } => metrics.map_or_else(
                || Self::heading_height(level, typography),
                |metrics| metrics.heading_row_height(level),
            ),
            ViewerHtmlRole::BadgeRow => BADGE_ROW_BLOCK_HEIGHT,
            ViewerHtmlRole::Accordion => {
                metrics.map_or_else(
                    || Self::body_line_height(typography),
                    |metrics| metrics.body_row_height(),
                ) * 2.0
            }
            _ => Self::wrapped_body_height(text, typography, content_width, metrics),
        }
    }

    fn code_block_height(text: &str, typography: ViewerTypographyConfig) -> f32 {
        ViewerCodeBlockMetrics::block_height(text, typography)
    }

    fn heading_height(level: u8, typography: ViewerTypographyConfig) -> f32 {
        let (default_height, compact_height) = match level {
            1 => (HEADING_1_BLOCK_HEIGHT, COMPACT_HEADING_1_BLOCK_HEIGHT),
            2 => (HEADING_2_BLOCK_HEIGHT, COMPACT_HEADING_2_BLOCK_HEIGHT),
            _ => (
                HEADING_DEFAULT_BLOCK_HEIGHT,
                COMPACT_HEADING_DEFAULT_BLOCK_HEIGHT,
            ),
        };
        Self::scaled_text_height(default_height, compact_height, typography)
    }

    fn markdown_heading_height(level: u8, text: &str, typography: ViewerTypographyConfig) -> f32 {
        let base_height = Self::heading_height(level, typography);
        if level != 2 || text.chars().count() < LONG_HEADING_2_MIN_CHARS {
            return base_height;
        }
        base_height
            + COMPACT_LONG_HEADING_2_EXTRA_HEIGHT
                * (f32::from(typography.preview_font_size) / COMPACT_BODY_FONT_SIZE)
    }

    pub(super) fn markdown_heading_height_with_profile(
        level: u8,
        text: &str,
        typography: ViewerTypographyConfig,
        metrics: &ViewerNodePlanMetrics,
    ) -> f32 {
        metrics.heading_row_height(level) * Self::markdown_heading_height(level, text, typography)
            / Self::heading_height(level, typography)
    }

    fn wrapped_body_height(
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

    fn alert_block_height(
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

    fn alert_body_line_count(body: &str, max_chars: usize) -> usize {
        if body.trim().is_empty() {
            return 0;
        }
        body.lines()
            .map(|line| Self::wrapped_body_line_count(line, max_chars))
            .sum()
    }

    fn alert_body_text<'a>(label: &str, text: &'a str) -> &'a str {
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

    fn wrapped_body_line_count(line: &str, max_chars: usize) -> usize {
        line.chars().count().div_ceil(max_chars).max(1)
    }

    fn body_max_chars(content_width: usize) -> usize {
        content_width
            .saturating_mul(BODY_MAX_CHARS)
            .checked_div(SURFACE_CONTENT_WIDTH)
            .unwrap_or(BODY_MAX_CHARS)
            .max(1)
    }

    fn body_scale(typography: ViewerTypographyConfig) -> f32 {
        f32::from(typography.preview_font_size) / BASE_BODY_FONT_SIZE
    }

    fn scaled_text_height(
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

#[path = "metrics_table.rs"]
mod table;

#[cfg(test)]
mod tests {
    use super::{ViewerHtmlRole, ViewerNodeKind, ViewerNodeMetrics};
    use crate::viewer::settings_update::ViewerTypographyConfig;

    #[test]
    fn alert_height_uses_measured_body_rows_and_preserves_padding() {
        let typography = ViewerTypographyConfig {
            preview_font_size: 14,
        };
        let metrics = super::ViewerNodePlanMetrics::new(17.0, [30.0; 6]);
        let kind = ViewerNodeKind::Alert {
            label: "NOTE".to_string(),
        };
        let measured = ViewerNodeMetrics::block_height_with_profile(
            &kind,
            "NOTE: body",
            typography,
            1200,
            Some(&metrics),
        );
        let default = ViewerNodeMetrics::block_height_with_profile(
            &kind,
            "NOTE: body",
            typography,
            1200,
            None,
        );
        assert_eq!(measured, 2.0 * 17.0 + super::ALERT_VERTICAL_PADDING);
        assert_eq!(
            default,
            2.0 * ViewerNodeMetrics::body_line_height(typography) + super::ALERT_VERTICAL_PADDING
        );
    }

    #[test]
    fn html_heading_uses_measured_heading_row() {
        let typography = ViewerTypographyConfig {
            preview_font_size: 14,
        };
        let metrics = super::ViewerNodePlanMetrics::new(17.0, [30.0; 6]);
        let heading = ViewerNodeKind::Html {
            role: ViewerHtmlRole::Heading {
                level: 2,
                alignment: super::super::types::ViewerHtmlAlignment::Left,
            },
        };
        assert_eq!(
            ViewerNodeMetrics::block_height_with_profile(
                &heading,
                "heading",
                typography,
                1200,
                Some(&metrics),
            ),
            30.0
        );
    }

    #[test]
    fn html_accordion_uses_measured_body_rows() {
        let typography = ViewerTypographyConfig {
            preview_font_size: 14,
        };
        let metrics = super::ViewerNodePlanMetrics::new(17.0, [30.0; 6]);
        let accordion = ViewerNodeKind::Html {
            role: ViewerHtmlRole::Accordion,
        };
        assert_eq!(
            ViewerNodeMetrics::block_height_with_profile(
                &accordion,
                "body",
                typography,
                1200,
                Some(&metrics),
            ),
            34.0
        );
    }

    #[test]
    fn measured_heading_height_is_used_by_block_height() {
        let typography = ViewerTypographyConfig {
            preview_font_size: 14,
        };
        let metrics = super::ViewerNodePlanMetrics::new(20.0, [30.0; 6]);
        assert_eq!(
            30.0,
            ViewerNodeMetrics::block_height_with_profile(
                &ViewerNodeKind::Heading { level: 2 },
                "short",
                typography,
                80,
                Some(&metrics),
            ),
        );
    }

    #[test]
    fn markdown_heading_height_grows_for_long_level_2_title() {
        let typography = ViewerTypographyConfig {
            preview_font_size: 24,
        };
        let short = ViewerNodeMetrics::block_height(
            &ViewerNodeKind::Heading { level: 2 },
            "short",
            typography,
        );
        let long = ViewerNodeMetrics::block_height(
            &ViewerNodeKind::Heading { level: 2 },
            &"a".repeat(64),
            typography,
        );
        assert!(long > short);
    }

    #[test]
    fn math_uses_code_block_height_behavior() {
        let typography = ViewerTypographyConfig {
            preview_font_size: 24,
        };
        let code = ViewerNodeMetrics::block_height(
            &ViewerNodeKind::Code { language: None },
            "content",
            typography,
        );
        let math = ViewerNodeMetrics::block_height(&ViewerNodeKind::Math, "content", typography);
        assert_eq!(code, math);
    }

    #[test]
    fn diagram_and_generic_html_have_stable_block_heights() {
        let typography = ViewerNodeMetrics::default_typography();
        assert_eq!(
            180.0,
            ViewerNodeMetrics::block_height(
                &ViewerNodeKind::Diagram {
                    kind: crate::ViewerDiagramKind::Mermaid,
                },
                "graph TD",
                typography,
            )
        );
        assert!(
            ViewerNodeMetrics::block_height(
                &ViewerNodeKind::Html {
                    role: ViewerHtmlRole::Generic,
                },
                "generic html text",
                typography,
            ) > 0.0
        );
    }

    #[test]
    fn html_accordion_uses_double_line_height() {
        let typography = ViewerNodeMetrics::default_typography();
        let alert = ViewerNodeMetrics::block_height(
            &ViewerNodeKind::Html {
                role: ViewerHtmlRole::Accordion,
            },
            "raw",
            typography,
        );
        assert_eq!(2.0 * ViewerNodeMetrics::body_line_height(typography), alert);
    }

    #[test]
    fn alert_body_text_strips_label_prefix_when_matching() {
        assert_eq!(
            "body",
            ViewerNodeMetrics::alert_body_text("TIP", "TIP: body")
        );
    }

    #[test]
    fn alert_body_line_count_includes_wrapped_source_lines() {
        assert_eq!(
            5,
            ViewerNodeMetrics::alert_body_line_count("label: first\nsecond", 5)
        );
    }

    #[test]
    fn empty_alert_body_has_no_body_lines_and_newline_body_is_extracted() {
        assert_eq!(0, ViewerNodeMetrics::alert_body_line_count("   ", 5));
        assert_eq!(
            "body after title",
            ViewerNodeMetrics::alert_body_text("TIP", "different title\nbody after title")
        );
    }

    #[test]
    fn body_width_guard_respects_minimum_one_char() {
        assert_eq!(1, ViewerNodeMetrics::body_max_chars(0));
    }

    #[test]
    fn table_height_considers_content_width() {
        let typography = ViewerNodeMetrics::default_typography();
        let projection = crate::ViewerTableProjection {
            rows: vec![crate::ViewerTableRowProjection {
                cells: vec![crate::ViewerTableCellProjection {
                    text: "a,b,c,d".to_string(),
                    alignment: crate::ViewerTableAlignment::Unspecified,
                    vertical_alignment: crate::ViewerTableVerticalAlignment::Center,
                    row_span: 1,
                    column_span: 1,
                }],
            }],
            column_count: 1,
        };
        let narrow = ViewerNodeMetrics::table_block_height(&projection, typography, 10);
        let wide = ViewerNodeMetrics::table_block_height(&projection, typography, 1000);
        assert!(narrow >= wide);
    }

    #[test]
    fn table_without_typed_projection_uses_wrapped_body_height() {
        let typography = ViewerNodeMetrics::default_typography();
        let text = "a,b,c,d";
        let table = ViewerNodeMetrics::block_height_with_width(
            &ViewerNodeKind::Table,
            text,
            typography,
            10,
        );
        let body = ViewerNodeMetrics::block_height_with_width(
            &ViewerNodeKind::Paragraph,
            text,
            typography,
            10,
        );
        assert_eq!(table, body);
    }
}
