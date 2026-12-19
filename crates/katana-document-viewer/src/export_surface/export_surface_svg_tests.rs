use super::*;

const FONT_SCALE_TOLERANCE: f32 = 0.2;

#[test]
fn rasterize_keep_diagram_scale_under_original_max() {
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20"><rect width="20" height="20"/></svg>"#;
    let image = SurfaceSvgRasterizer::rasterize(svg, 100);

    assert!(image.is_some());
    assert_eq!(image.map(|image| image.image.width()).unwrap_or(0), 20);
}

#[test]
fn rasterize_keeps_small_svg_from_over_scaling() {
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20"><rect width="20" height="20"/></svg>"#;
    let image = SurfaceSvgRasterizer::rasterize(svg, 200);

    assert!(image.is_some());
    assert_eq!(image.map(|image| image.image.width()).unwrap_or(0), 20);
}

#[test]
fn export_surface_rasterize_keeps_layout_size_with_higher_density_pixels()
-> Result<(), Box<dyn std::error::Error>> {
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="80"><rect width="200" height="80"/></svg>"#;
    let image = SurfaceSvgRasterizer::rasterize_for_export_surface(svg, 50)
        .ok_or(std::io::Error::other("export surface SVG should rasterize"))?;

    assert_eq!(image.display_width_px(), 50);
    assert_eq!(image.display_height_px(), 20);
    assert_eq!(image.image.width(), 100);
    assert_eq!(image.image.height(), 40);
    Ok(())
}

#[test]
fn export_diagram_svg_viewport_follows_intrinsic_size_and_percentage_viewbox()
-> Result<(), Box<dyn std::error::Error>> {
    let sequence = r#"<svg xmlns="http://www.w3.org/2000/svg" width="650" height="373" viewBox="-50 -10 650 403"><rect width="10" height="10"/></svg>"#;
    let state = r#"<svg xmlns="http://www.w3.org/2000/svg" width="100%" style="max-width: 680px;" viewBox="4 4 680 394.6"><rect width="10" height="10"/></svg>"#;
    let sequence_image = SurfaceSvgRasterizer::rasterize_for_export_surface(sequence, 860)
        .ok_or(std::io::Error::other("sequence SVG should rasterize"))?;
    let state_image = SurfaceSvgRasterizer::rasterize_for_export_surface(state, 860)
        .ok_or(std::io::Error::other("state SVG should rasterize"))?;
    assert_eq!(
        (
            sequence_image.display_width_px(),
            sequence_image.display_height_px()
        ),
        (650, 373)
    );
    assert_eq!(
        (
            state_image.display_width_px(),
            state_image.display_height_px()
        ),
        (680, 395)
    );
    Ok(())
}

#[test]
fn export_svg_percentage_width_obeys_css_max_width() -> Result<(), Box<dyn std::error::Error>> {
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="100%" style="max-width:680px" viewBox="0 0 1000 400"><rect width="1000" height="400"/></svg>"#;
    let image = SurfaceSvgRasterizer::rasterize_for_export_surface(svg, 860)
        .ok_or(std::io::Error::other("SVG should rasterize"))?;
    assert_eq!(
        (image.display_width_px(), image.display_height_px()),
        (680, 272)
    );
    assert_eq!((image.image.width(), image.image.height()), (1360, 544));
    assert_eq!(image.image.get_pixel(1000, 400).0, [0, 0, 0, 255]);
    let constrained = SurfaceSvgRasterizer::rasterize_for_export_surface(svg, 500)
        .ok_or(std::io::Error::other("SVG should fit the available width"))?;
    assert_eq!(
        (
            constrained.display_width_px(),
            constrained.display_height_px()
        ),
        (500, 200)
    );
    let enlarged_svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="100%" style="max-width:680.5px" viewBox="0 0 200 100"><rect width="200" height="100"/></svg>"#;
    let enlarged = SurfaceSvgRasterizer::rasterize_for_export_surface(enlarged_svg, 860)
        .ok_or(std::io::Error::other("SVG should fill the CSS width"))?;
    assert_eq!(
        (enlarged.display_width_px(), enlarged.display_height_px()),
        (681, 341)
    );
    Ok(())
}

#[test]
fn percentage_svg_css_width_requires_an_eligible_root() {
    let valid =
        r#"<svg width="100%" style="fill:red; max-width: 321.5px" viewBox="0 0 1000 400"/>"#;
    assert_eq!(super::percentage_svg_css_max_width(valid, 860), Some(321.5));
    let with_metadata = format!("<?xml version=\"1.0\"?><!-- diagram -->{valid}");
    assert_eq!(
        super::percentage_svg_css_max_width(&with_metadata, 200),
        Some(200.0)
    );
    assert_eq!(
        super::percentage_svg_css_max_width("<!-- no svg -->", 860),
        None
    );
    let fixed_width = valid.replace("100%", "100");
    assert_eq!(super::percentage_svg_css_max_width(&fixed_width, 860), None);
    let fixed_height = valid.replace("width=\"100%\"", "width=\"100%\" height=\"40\"");
    assert_eq!(
        super::percentage_svg_css_max_width(&fixed_height, 860),
        None
    );
    let css_width = valid.replace("fill:red", "width:200px");
    assert_eq!(super::percentage_svg_css_max_width(&css_width, 860), None);
    let relative_max = valid.replace("321.5px", "50%");
    assert_eq!(
        super::percentage_svg_css_max_width(&relative_max, 860),
        None
    );
}

#[test]
fn rasterize_keeps_fractional_svg_display_size_for_viewer_layout() {
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-8 -8 324.9855 524.3"><rect width="10" height="10"/></svg>"#;
    let image = SurfaceSvgRasterizer::rasterize(svg, 1000);
    assert!(image.is_some(), "svg should rasterize");
    let Some(image) = image else {
        return;
    };

    assert_eq!(324.9855, image.display_width);
    assert_eq!(524.3, image.display_height);
}

#[test]
fn rasterize_keeps_root_font_size_as_css_unit_for_ex_sizing() {
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="8.704ex" height="1.912ex"><text x="0" y="10">E = mc^2</text></svg>"#;
    let root_font_size = 24.0;
    let small =
        SurfaceSvgRasterizer::rasterize_with_root_font_size(svg, 1000, Some(root_font_size));
    let large =
        SurfaceSvgRasterizer::rasterize_with_root_font_size(svg, 1000, Some(root_font_size * 2.0));
    assert!(small.is_some());
    assert!(large.is_some());
    let small = small
        .map(|image| image.image)
        .unwrap_or(RgbaImage::new(1, 1));
    let large = large
        .map(|image| image.image)
        .unwrap_or(RgbaImage::new(1, 1));

    assert!(large.width() > small.width());
    assert!(large.height() > small.height());
    assert!(((large.width() as f32 / small.width() as f32) - 2.0).abs() < FONT_SCALE_TOLERANCE,);
}

#[test]
fn preprocess_for_rasterizer_appends_root_font_size_to_svg_style_if_missing() {
    let raw = r#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"><rect/></svg>"#;
    let processed = super::preprocess_for_rasterizer(raw, Some(16.0));

    assert!(
        processed.contains("style=\"font-size:16px;\""),
        "missing css root font-size injection: {processed}"
    );
}

#[test]
fn preprocess_for_rasterizer_keeps_existing_svg_style() {
    let raw = r#"<svg xmlns="http://www.w3.org/2000/svg" style="color:#000" width="10" height="10"><rect/></svg>"#;
    let processed = super::preprocess_for_rasterizer(raw, Some(16.0));

    assert!(processed.contains("color:#000"));
    assert!(processed.contains("font-size:16px"));
}

#[test]
fn rasterize_rejects_invalid_svg() {
    assert!(SurfaceSvgRasterizer::rasterize("<svg><rect>", 100).is_none());
}

#[test]
fn logical_extent_falls_back_to_one_for_invalid_values() {
    assert_eq!(super::logical_extent(0.0), 1.0);
    assert_eq!(super::logical_extent(-12.0), 1.0);
    assert_eq!(super::logical_extent(f32::NAN), 1.0);
    assert_eq!(super::logical_extent(f32::INFINITY), 1.0);
}
