use super::*;

#[test]
fn diagram_display_scale_keeps_katana_intrinsic_viewer_size() {
    assert_eq!(
        1.0,
        super::VIEWER_DIAGRAM_DISPLAY_SCALE,
        "diagram display size preserves the KatanA intrinsic size while avoiding a hard 640px cap"
    );
}

#[test]
fn svg_artifact_rasterizes_to_ui_independent_rgba_surface() -> Result<(), Box<dyn std::error::Error>>
{
    let artifact = image_artifact(
        ArtifactId("doc:diagram:Svg".to_string()),
        ArtifactFormat::Svg,
        svg().as_bytes().to_vec(),
    );

    let surface = ViewerImageSurfaceFactory::from_artifact(&artifact, 200)?;

    assert!(surface.fingerprint.starts_with("doc:diagram:Svg:bytes="));
    assert_svg_surface_contract(&surface);
    Ok(())
}

fn assert_svg_surface_contract(surface: &super::ViewerImageSurface) {
    assert!(surface.fingerprint.contains(":scale=200:"));
    assert!(
        surface
            .fingerprint
            .contains(":renderer=image-surface-resvg-usvg-system-embedded-epaint-fonts-v3")
    );
    assert_eq!(80, surface.width);
    assert_eq!(40, surface.height);
    assert_eq!(40.0, surface.display_width);
    assert_eq!(20.0, surface.display_height);
    assert_eq!(200, surface.content_scale);
    assert_eq!(40, surface.logical_width());
    assert_eq!(20, surface.logical_height());
    assert_eq!(80 * 40 * 4, surface.rgba.len());
}

#[test]
fn invalid_svg_returns_error_instead_of_fallback_surface() {
    let result = ViewerImageSurfaceFactory::from_svg_str("bad", "<svg><rect>", 200);

    assert_eq!(Err(ViewerImageSurfaceError::InvalidSvg), result);
}

#[test]
fn generated_svg_str_uses_high_density_surface_with_original_logical_size()
-> Result<(), Box<dyn std::error::Error>> {
    let surface = ViewerImageSurfaceFactory::from_svg_str("generated", svg(), 200)?;

    assert_eq!(80, surface.width);
    assert_eq!(40, surface.height);
    assert_eq!(40.0, surface.display_width);
    assert_eq!(20.0, surface.display_height);
    assert_eq!(200, surface.content_scale);
    assert_eq!(40, surface.logical_width());
    assert_eq!(20, surface.logical_height());
    Ok(())
}

#[test]
fn wide_svg_str_keeps_katana_retina_surface_before_display_scaling()
-> Result<(), Box<dyn std::error::Error>> {
    let surface = ViewerImageSurfaceFactory::from_svg_str("wide", wide_svg(), 50)?;

    assert_eq!(400, surface.width);
    assert_eq!(160, surface.height);
    assert_eq!(200, surface.content_scale);
    assert_eq!(200, surface.logical_width());
    assert_eq!(80, surface.logical_height());
    Ok(())
}

#[test]
fn diagram_svg_artifact_keeps_katana_display_size_with_retina_raster_density()
-> Result<(), Box<dyn std::error::Error>> {
    let artifact = image_artifact(
        ArtifactId("doc:diagram:Svg".to_string()),
        ArtifactFormat::Svg,
        svg().as_bytes().to_vec(),
    );

    let surface = ViewerImageSurfaceFactory::from_diagram_artifact(&artifact, 200)?;
    let effective_scale = surface.width as f32 / surface.display_width;

    assert_near(40.0, surface.display_width);
    assert_near(20.0, surface.display_height);
    assert!(surface.content_scale >= 200);
    assert!(
        effective_scale >= 2.0,
        "diagram SVG must remain retina at fixed KatanA viewer size: physical={} displayed={}",
        surface.width,
        surface.display_width
    );
    Ok(())
}

#[test]
fn diagram_svg_artifact_fits_wide_diagram_to_katana_preview_width_without_losing_retina_density()
-> Result<(), Box<dyn std::error::Error>> {
    let artifact = image_artifact(
        ArtifactId("doc:diagram:wide-svg".to_string()),
        ArtifactFormat::Svg,
        wide_svg().as_bytes().to_vec(),
    );

    let surface = ViewerImageSurfaceFactory::from_diagram_artifact(&artifact, 50)?;

    assert_eq!(400, surface.width);
    assert_eq!(160, surface.height);
    assert_near(50.0, surface.display_width);
    assert_near(20.0, surface.display_height);
    assert_eq!(200, surface.content_scale);
    assert_eq!(50, surface.logical_width());
    assert_eq!(20, surface.logical_height());
    Ok(())
}

#[test]
fn diagram_svg_artifact_keeps_fixed_display_scale_when_scaled_width_fits_preview()
-> Result<(), Box<dyn std::error::Error>> {
    let artifact = image_artifact(
        ArtifactId("doc:diagram:slightly-wide-svg".to_string()),
        ArtifactFormat::Svg,
        wide_svg().as_bytes().to_vec(),
    );

    let surface = ViewerImageSurfaceFactory::from_diagram_artifact(&artifact, 190)?;

    assert_eq!(400, surface.width);
    assert_eq!(160, surface.height);
    assert_near(190.0, surface.display_width);
    assert_near(76.0, surface.display_height);
    Ok(())
}

#[test]
fn fullscreen_diagram_svg_artifact_keeps_katana_logical_size_with_retina_surface()
-> Result<(), Box<dyn std::error::Error>> {
    let artifact = image_artifact(
        ArtifactId("doc:diagram:fullscreen-svg".to_string()),
        ArtifactFormat::Svg,
        wide_svg().as_bytes().to_vec(),
    );

    let normal = ViewerImageSurfaceFactory::from_diagram_artifact(&artifact, 190)?;
    let fullscreen = ViewerImageSurfaceFactory::from_fullscreen_diagram_artifact(&artifact, 190)?;

    assert_near(190.0, normal.display_width);
    assert_near(200.0, fullscreen.display_width);
    assert_near(80.0, fullscreen.display_height);
    assert!(
        fullscreen.content_scale >= 200,
        "fullscreen SVG must keep retina-ready physical pixels without rewriting the KatanA logical display size"
    );
    Ok(())
}

#[test]
fn diagram_svg_artifact_caps_large_viewport_display_width_to_katana_reference_pane_width()
-> Result<(), Box<dyn std::error::Error>> {
    let artifact = image_artifact(
        ArtifactId("doc:diagram:large-svg".to_string()),
        ArtifactFormat::Svg,
        large_svg().as_bytes().to_vec(),
    );

    let surface = ViewerImageSurfaceFactory::from_diagram_artifact(&artifact, 3000)?;

    assert_near(
        super::VIEWER_DIAGRAM_DISPLAY_MAX_WIDTH as f32,
        surface.display_width,
    );
    assert_near(948.0, surface.display_height);
    Ok(())
}
