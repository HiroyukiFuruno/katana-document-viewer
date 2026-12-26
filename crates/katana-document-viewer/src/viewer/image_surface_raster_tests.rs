use super::*;

#[test]
fn diagram_svg_artifact_aligns_physical_width_to_retina_preview_target()
-> Result<(), Box<dyn std::error::Error>> {
    let artifact = image_artifact(
        ArtifactId("doc:diagram:odd-width".to_string()),
        ArtifactFormat::Svg,
        odd_width_svg().as_bytes().to_vec(),
    );

    let surface = ViewerImageSurfaceFactory::from_diagram_artifact(&artifact, 200)?;
    let retina_target_width = (surface.display_width.round() as u32).saturating_mul(2);

    assert!(
        surface.width >= retina_target_width,
        "diagram SVG should not be resampled again by the 2x Storybook canvas"
    );
    Ok(())
}

#[test]
fn diagram_svg_artifact_preserves_transparent_base_and_antialias_alpha()
-> Result<(), Box<dyn std::error::Error>> {
    let artifact = image_artifact(
        ArtifactId("doc:diagram:transparent-edge".to_string()),
        ArtifactFormat::Svg,
        antialias_edge_svg().as_bytes().to_vec(),
    );

    let surface = ViewerImageSurfaceFactory::from_diagram_artifact(&artifact, 200)?;
    let pixels = surface.rgba.as_chunks::<4>().0;
    let alpha_values: Vec<u8> = pixels.iter().map(|pixel| pixel[3]).collect();

    assert!(
        alpha_values.contains(&0),
        "diagram SVG must keep KatanA-style transparent base"
    );
    assert!(
        alpha_values.contains(&u8::MAX),
        "diagram SVG must keep opaque stroke/body pixels"
    );
    assert!(
        alpha_values
            .iter()
            .any(|alpha| (1..u8::MAX).contains(alpha)),
        "diagram SVG antialias edge alpha must survive raster/cache path"
    );
    Ok(())
}

#[test]
fn diagram_svg_artifact_with_background_matches_katana_texture_composite()
-> Result<(), Box<dyn std::error::Error>> {
    let background = [30, 30, 30, 255];
    let surface = background_surface(background)?;

    assert!(
        surface
            .fingerprint
            .contains(":background=1e1e1eff:renderer=")
    );
    assert_eq!(
        background,
        surface.rgba[0..4],
        "transparent SVG pixels should be composited over viewer background before texture resize"
    );
    assert!(
        surface
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .all(|pixel| pixel[3] == u8::MAX),
        "KatanA texture path composites diagram rgba to opaque preview background"
    );
    Ok(())
}

#[test]
fn export_surface_diagram_artifact_uses_export_raster_extent()
-> Result<(), Box<dyn std::error::Error>> {
    let artifact = image_artifact(
        ArtifactId("doc:diagram:wide-svg".to_string()),
        ArtifactFormat::Svg,
        wide_svg().as_bytes().to_vec(),
    );

    let surface = ViewerImageSurfaceFactory::from_export_surface_diagram_artifact(&artifact, 50)?;

    assert_eq!(50, surface.width);
    assert_eq!(20, surface.height);
    assert_eq!(50.0, surface.display_width);
    assert_eq!(20.0, surface.display_height);
    assert_eq!(100, surface.content_scale);
    assert_eq!(50, surface.logical_width());
    assert_eq!(20, surface.logical_height());
    Ok(())
}

#[test]
fn large_svg_surface_matches_katana_texture_side_limit() -> Result<(), Box<dyn std::error::Error>> {
    let surface = ViewerImageSurfaceFactory::from_svg_str("large", large_svg(), 1600)?;

    assert_eq!(2048, surface.width);
    assert_eq!(1536, surface.height);
    assert_eq!(1600.0, surface.display_width);
    assert_eq!(1200.0, surface.display_height);
    assert_eq!(128, surface.content_scale);
    assert_eq!(1600, surface.logical_width());
    assert_eq!(1200, surface.logical_height());
    Ok(())
}

#[test]
fn oversized_svg_surface_caps_at_katana_raster_edge() -> Result<(), Box<dyn std::error::Error>> {
    let surface = ViewerImageSurfaceFactory::from_svg_str("oversized", oversized_svg(), 5000)?;

    assert_eq!(2048, surface.width);
    assert_eq!(1024, surface.height);
    assert_eq!(5000.0, surface.display_width);
    assert_eq!(2500.0, surface.display_height);
    assert_eq!(41, surface.content_scale);
    assert_eq!(5000, surface.logical_width());
    assert_eq!(2500, surface.logical_height());
    Ok(())
}

#[test]
fn math_svg_artifact_uses_export_body_root_font_size() -> Result<(), Box<dyn std::error::Error>> {
    let artifact = image_artifact(
        ArtifactId("doc:math:Svg".to_string()),
        ArtifactFormat::Svg,
        math_svg().as_bytes().to_vec(),
    );

    let default_surface = ViewerImageSurfaceFactory::from_artifact(&artifact, 1000)?;
    let math_surface = ViewerImageSurfaceFactory::from_math_artifact(&artifact)?;

    assert!(math_surface.width > default_surface.width);
    assert!(math_surface.height > default_surface.height);
    Ok(())
}

#[test]
fn png_artifact_decodes_to_ui_independent_rgba_surface() -> Result<(), Box<dyn std::error::Error>> {
    let artifact = image_artifact(
        ArtifactId("doc:image:Png".to_string()),
        ArtifactFormat::Png,
        encode_png()?,
    );

    let surface = ViewerImageSurfaceFactory::from_artifact(&artifact, 200)?;

    assert!(surface.fingerprint.starts_with("doc:image:Png:bytes="));
    assert!(surface.fingerprint.contains(":scale=100:"));
    assert_eq!(1, surface.width);
    assert_eq!(1, surface.height);
    assert_eq!(100, surface.content_scale);
    assert_eq!(vec![255, 0, 0, 255], surface.rgba);
    Ok(())
}
