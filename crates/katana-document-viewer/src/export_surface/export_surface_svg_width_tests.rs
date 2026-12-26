use super::percentage_svg_css_max_width;

#[test]
fn invalid_css_pixel_width_returns_none() {
    let svg = r#"<svg width="100%" style="max-width:invalidpx"></svg>"#;

    assert_eq!(percentage_svg_css_max_width(svg, 800), None);
}

#[test]
fn css_width_without_pixel_suffix_returns_none() {
    let svg = r#"<svg width="100%" style="max-width:120"></svg>"#;

    assert_eq!(percentage_svg_css_max_width(svg, 800), None);
}
