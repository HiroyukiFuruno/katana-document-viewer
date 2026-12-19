use super::super::html_badge_parser::HtmlBadgeRow;
use super::{BadgeRenderMetrics, EXPORT_BADGE_ROW_HEIGHT, KucNodeFactory, svg::row_width};

#[test]
fn badge_surface_uses_shields_like_dimensions() -> Result<(), Box<dyn std::error::Error>> {
    let row =
        HtmlBadgeRow::parse(r#"<img src="https://img.shields.io/badge/License-MIT-blue.svg">"#)
            .ok_or("badge row")?;
    let metrics = BadgeRenderMetrics::from_preview_font_size(24);

    assert_eq!(46, EXPORT_BADGE_ROW_HEIGHT);
    assert_eq!(26, metrics.height);
    assert_eq!(107, row_width(&row, metrics));
    Ok(())
}

#[test]
fn sample_fixture_badge_row_matches_katana_export_width() -> Result<(), Box<dyn std::error::Error>>
{
    let row = HtmlBadgeRow::parse(
        r##"<a href="#"><img src="https://img.shields.io/badge/License-MIT-blue.svg"></a>
<a href="#"><img src="https://img.shields.io/badge/CI-passing-brightgreen.svg"></a>
<a href="#"><img src="https://img.shields.io/badge/platform-macOS-lightgrey"></a>"##,
    )
    .ok_or("badge row")?;
    let metrics = BadgeRenderMetrics::from_preview_font_size(24);

    assert_eq!(361, row_width(&row, metrics));
    Ok(())
}

#[test]
fn export_surface_badge_metrics_match_kdv_export_surface() {
    let factory = KucNodeFactory::new(&[], 860).export_surface(true);
    let metrics = factory.badge_render_metrics();

    assert_eq!(26, metrics.height);
    assert_eq!(10, metrics.vertical_margin);
}

#[test]
fn sample_fixture_badge_row_matches_katana_preview_width() -> Result<(), Box<dyn std::error::Error>>
{
    let row = HtmlBadgeRow::parse(
        r##"<a href="#"><img src="https://img.shields.io/badge/License-MIT-blue.svg"></a>
<a href="#"><img src="https://img.shields.io/badge/CI-passing-brightgreen.svg"></a>
<a href="#"><img src="https://img.shields.io/badge/platform-macOS-lightgrey"></a>"##,
    )
    .ok_or("badge row")?;
    let metrics = BadgeRenderMetrics::from_preview_font_size(14);

    assert_eq!(270, row_width(&row, metrics));
    Ok(())
}

#[test]
fn preview_badge_metrics_match_katana_reference_vertical_band() {
    let metrics = BadgeRenderMetrics::from_preview_font_size(14);

    assert_eq!(20, metrics.height);
    assert_eq!(0, metrics.vertical_margin);
    assert_eq!(20, metrics.height);
}
