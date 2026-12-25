use katana_document_viewer::{KdvThemeSnapshot, KrrMathRenderEngine};

#[test]
fn public_consumer_renders_math_and_rejects_empty_input() -> Result<(), String> {
    let theme = KdvThemeSnapshot::katana_light();
    let svg = KrrMathRenderEngine::render_display_svg("E = mc^2", &theme)?;
    assert!(svg.trim_start().starts_with("<svg") && svg.contains("</svg>"));
    let result = KrrMathRenderEngine::render_display_svg("", &theme);
    assert!(matches!(result, Err(message) if !message.is_empty()));
    Ok(())
}
