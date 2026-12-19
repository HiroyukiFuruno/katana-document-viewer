use super::super::html_badge_parser::{HtmlBadge, HtmlBadgeRow};
use super::glyphs::shields_text_width;
use super::{
    BADGE_CORNER_RADIUS, BADGE_LABEL_BACKGROUND, BADGE_TEXT_COLOR, BadgeRenderMetrics,
    SHIELDS_BADGE_HEIGHT, SHIELDS_BADGE_HORIZONTAL_PADDING, SHIELDS_BADGE_TEXT_BASELINE,
    SHIELDS_BADGE_TEXT_SCALE,
};

pub(super) fn badge_row_svg(
    row: &HtmlBadgeRow,
    surface_width: u32,
    metrics: BadgeRenderMetrics,
) -> String {
    let mut x = surface_width.saturating_sub(row_width(row, metrics)) / 2;
    let mut badges = String::new();
    for badge in &row.badges {
        badges.push_str(&badge_svg(badge, x, metrics));
        x += badge_width(badge, metrics) + metrics.horizontal_gap;
    }
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{surface_width}" height="{surface_height}" viewBox="0 0 {surface_width} {surface_height}">{badges}</svg>"##,
        surface_height = metrics.surface_height,
    )
}

fn badge_svg(badge: &HtmlBadge, x: u32, metrics: BadgeRenderMetrics) -> String {
    let y = metrics.vertical_margin;
    let scale = metrics.shields_scale();
    let label_width = badge_label_width(badge);
    let message_width = badge_message_width(badge);
    let native_width = label_width + message_width;
    let clip_id = format!("html-badge-clip-{x}");
    format!(
        r##"<g transform="translate({x} {y}) scale({scale})"><clipPath id="{clip_id}"><rect width="{native_width}" height="{height}" rx="{BADGE_CORNER_RADIUS}" ry="{BADGE_CORNER_RADIUS}"/></clipPath><g clip-path="url(#{clip_id})"><rect width="{label_width}" height="{height}" fill="{BADGE_LABEL_BACKGROUND}"/><rect x="{label_width}" width="{message_width}" height="{height}" fill="{color}"/></g>{label}{message}</g>"##,
        height = SHIELDS_BADGE_HEIGHT,
        color = badge.color,
        label = badge_text(&badge.label, 1, label_width),
        message = badge_text(&badge.message, label_width.saturating_sub(1), message_width),
    )
}

fn badge_text(text: &str, margin: u32, text_width: u32) -> String {
    if text.is_empty() {
        return String::new();
    }
    let x = SHIELDS_BADGE_TEXT_SCALE / 2 * (margin * 2 + text_width);
    let text_length = (text_width.saturating_sub(SHIELDS_BADGE_HORIZONTAL_PADDING * 2))
        * SHIELDS_BADGE_TEXT_SCALE;
    format!(
        r#"<g fill="{BADGE_TEXT_COLOR}" text-anchor="middle" font-family="Verdana,Geneva,DejaVu Sans,sans-serif" text-rendering="geometricPrecision" font-size="110"><g transform="scale(.1)"><text x="{x}" y="{text_y}" textLength="{text_length}">{}</text></g></g>"#,
        escape_text(text),
        text_y = SHIELDS_BADGE_TEXT_BASELINE * SHIELDS_BADGE_TEXT_SCALE,
    )
}

pub(super) fn row_width(row: &HtmlBadgeRow, metrics: BadgeRenderMetrics) -> u32 {
    let badge_widths = row
        .badges
        .iter()
        .map(|badge| badge_width(badge, metrics))
        .sum::<u32>();
    let gap_count = row.badges.len().saturating_sub(1) as u32;
    badge_widths + gap_count * metrics.horizontal_gap
}

fn badge_width(badge: &HtmlBadge, metrics: BadgeRenderMetrics) -> u32 {
    scale_shields_width(
        badge_label_width(badge) + badge_message_width(badge),
        metrics,
    )
}

fn badge_label_width(badge: &HtmlBadge) -> u32 {
    if badge.label.is_empty() {
        return 0;
    }
    badge_segment_width(&badge.label)
}

fn badge_message_width(badge: &HtmlBadge) -> u32 {
    badge_segment_width(&badge.message)
}

fn badge_segment_width(label: &str) -> u32 {
    shields_text_width(label).saturating_add(SHIELDS_BADGE_HORIZONTAL_PADDING * 2)
}

fn scale_shields_width(width: u32, metrics: BadgeRenderMetrics) -> u32 {
    (width as f32 * metrics.shields_scale()).round() as u32
}

fn escape_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
