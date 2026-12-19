use super::super::html_badge_parser::HtmlBadgeRow;
use super::{
    BadgeRenderMetrics,
    glyphs::shields_text_width,
    surface::badge_image_surface,
    svg::{badge_row_svg, row_width},
};
use katana_document_viewer::{ViewerImageSurface, ViewerImageSurfaceFactory};
use katana_ui_core::render_model::UiNode;

#[test]
fn wide_badge_row_preserves_svg_display_size_after_texture_resize()
-> Result<(), Box<dyn std::error::Error>> {
    const WIDTH: u32 = 1187;
    let row =
        HtmlBadgeRow::parse(r#"<img src="https://img.shields.io/badge/License-MIT-blue.svg">"#)
            .ok_or("badge row")?;
    let metrics = BadgeRenderMetrics::from_preview_font_size(14);
    let svg = badge_row_svg(&row, WIDTH, metrics);
    let surface = ViewerImageSurfaceFactory::from_svg_str("wide-badge-row", &svg, WIDTH)?;
    assert_eq!(
        (2048, 35, 173),
        (surface.width, surface.height, surface.content_scale)
    );

    let image = UiNode::from(badge_image_surface(surface).ok_or("badge image surface")?);
    let props = &image.props().image_surface;
    assert_eq!(
        (1_187_000, 20_000),
        (props.display_width_milli, props.display_height_milli)
    );
    Ok(())
}

#[test]
fn renders_badge_row_as_svg() -> Result<(), Box<dyn std::error::Error>> {
    let row =
        HtmlBadgeRow::parse(r#"<img src="https://img.shields.io/badge/License-MIT-blue.svg">"#)
            .ok_or("badge row")?;
    let metrics = BadgeRenderMetrics::from_preview_font_size(24);
    let svg = badge_row_svg(&row, row_width(&row, metrics), metrics);

    assert!(svg.contains("License"));
    assert!(svg.contains("#007bc0"));
    assert!(svg.contains("MIT"));
    assert!(svg.contains(r#"height="46""#));
    assert!(svg.contains(r#"scale(1.3)"#));
    assert!(svg.contains(r#"font-size="110""#));
    assert!(svg.contains(r#"textLength="410""#));
    assert!(svg.contains("<clipPath"));
    assert!(svg.contains(r#"rx="3""#));
    assert!(!svg.contains("stroke="));
    Ok(())
}

#[test]
fn shields_width_metrics_match_the_source_svg_for_mixed_glyphs()
-> Result<(), Box<dyn std::error::Error>> {
    let row = HtmlBadgeRow::parse(
        r##"<img src="https://img.shields.io/badge/License-MIT-blue.svg">
<img src="https://img.shields.io/badge/CI-passing-brightgreen.svg">
<img src="https://img.shields.io/badge/platform-macOS-lightgrey.svg">"##,
    )
    .ok_or("badge row")?;
    let metrics = BadgeRenderMetrics::from_preview_font_size(14);
    let svg = badge_row_svg(&row, row_width(&row, metrics), metrics);

    assert!(svg.contains(r##"<rect width="51" height="20" fill="#555555"/>"##));
    assert!(svg.contains(r##"<rect x="51" width="31" height="20" fill="#007bc0"/>"##));
    assert!(svg.contains(r##"<rect width="23" height="20" fill="#555555"/>"##));
    assert!(svg.contains(r##"<rect x="23" width="51" height="20" fill="#44cc11"/>"##));
    assert!(svg.contains(r##"<rect width="57" height="20" fill="#555555"/>"##));
    assert!(svg.contains(r##"<rect x="57" width="49" height="20" fill="#9f9f9f"/>"##));
    assert_eq!(11, shields_text_width("\u{10ffff}"));
    Ok(())
}

#[test]
fn badge_svg_escapes_text_while_preserving_shields_text_length()
-> Result<(), Box<dyn std::error::Error>> {
    let row =
        HtmlBadgeRow::parse(r#"<img src="https://img.shields.io/badge/R%26D-1.0%25-blue.svg">"#)
            .ok_or("badge row")?;
    let metrics = BadgeRenderMetrics::from_preview_font_size(14);
    let svg = badge_row_svg(&row, row_width(&row, metrics), metrics);

    assert!(svg.contains("R&amp;D"));
    assert!(svg.contains("1.0%"));
    assert!(svg.contains("textLength"));
    Ok(())
}

#[test]
fn badge_segment_presence_matches_badge_maker_for_empty_text()
-> Result<(), Box<dyn std::error::Error>> {
    let message_only =
        HtmlBadgeRow::parse(r#"<img src="https://img.shields.io/badge/-message-blue.svg">"#)
            .ok_or("message-only badge row")?;
    let empty_message =
        HtmlBadgeRow::parse(r#"<img src="https://img.shields.io/badge/label--blue.svg">"#)
            .ok_or("empty-message badge row")?;
    let metrics = BadgeRenderMetrics::from_preview_font_size(14);
    let svg = badge_row_svg(&empty_message, row_width(&empty_message, metrics), metrics);

    assert_eq!(59, row_width(&message_only, metrics));
    assert_eq!(48, row_width(&empty_message, metrics));
    assert!(!svg.contains(r#"textLength="10"></text>"#));
    Ok(())
}

#[test]
fn badge_surface_has_rounded_transparent_corners() -> Result<(), Box<dyn std::error::Error>> {
    let row =
        HtmlBadgeRow::parse(r#"<img src="https://img.shields.io/badge/License-MIT-blue.svg">"#)
            .ok_or("badge row")?;
    let metrics = BadgeRenderMetrics::from_preview_font_size(14);
    let width = row_width(&row, metrics);
    let svg = badge_row_svg(&row, width, metrics);
    let surface = ViewerImageSurfaceFactory::from_svg_str("badge-test", &svg, width)?;

    assert!(alpha_at(&surface, 0, metrics.vertical_margin) < 128);
    assert!(alpha_at(&surface, 4, metrics.vertical_margin + metrics.height / 2) > 200);
    Ok(())
}

fn alpha_at(surface: &ViewerImageSurface, x: u32, y: u32) -> u8 {
    let scaled_x = logical_to_surface_pixel(x, surface.content_scale);
    let scaled_y = logical_to_surface_pixel(y, surface.content_scale);
    let offset = ((scaled_y * surface.width + scaled_x) * 4 + 3) as usize;
    surface.rgba[offset]
}

fn logical_to_surface_pixel(value: u32, content_scale: u32) -> u32 {
    value.saturating_mul(content_scale.max(1)) / 100
}
