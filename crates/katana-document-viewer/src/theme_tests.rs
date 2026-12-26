use super::KdvThemeSnapshot;

#[test]
fn katana_export_reference_keeps_document_light_and_blocks_dark() {
    let theme = KdvThemeSnapshot::katana_export_reference();
    assert_eq!(theme.background, "#ffffff");
    assert_eq!(theme.text, "#333333");
    assert_eq!(theme.code_background, "#f6f8fa");
    assert_eq!(theme.code_border, "#d0d7de");
    assert_eq!(theme.table_header_background, "#f3f3f3");
    assert_eq!(theme.table_even_row_background, "#ffffff");
    assert_eq!(theme.diagram_fill, "#fff2cc");
    assert_eq!(theme.diagram_stroke, "#d6b656");
    assert_eq!(theme.diagram_arrow, "#555555");
    assert_eq!(theme.mermaid_theme, "default");
}
#[test]
fn katana_dark_diagram_tokens_match_katana_reference_preset() {
    let theme = KdvThemeSnapshot::katana_dark();
    assert_eq!(theme.diagram_background, "transparent");
    assert_eq!(theme.diagram_text, "#E0E0E0");
    assert_eq!(theme.diagram_fill, "#2d2d2d");
    assert_eq!(theme.diagram_stroke, "#888888");
    assert_eq!(theme.diagram_arrow, "#aaaaaa");
    assert_eq!(theme.mermaid_theme, "dark");
}
#[test]
fn katana_krr_theme_matches_katana_diagram_backend_preset_specific_tokens() {
    let dark = KdvThemeSnapshot::katana_dark().krr_theme();
    assert_eq!(dark.drawio_label_color, "#1A1A1A");
    assert_eq!(dark.plantuml_class_bg, "#2D2D2D");
    assert_eq!(dark.plantuml_note_bg, "#3A3A3A");
    assert_eq!(dark.plantuml_note_text, "#E0E0E0");
    assert_eq!(dark.preview_text, "#E0E0E0");
    let light = KdvThemeSnapshot::katana_light().krr_theme();
    assert_eq!(light.drawio_label_color, "#333333");
    assert_eq!(light.plantuml_class_bg, "#FEFECE");
    assert_eq!(light.plantuml_note_bg, "#FBFB77");
    assert_eq!(light.plantuml_note_text, "#333333");
    assert_eq!(light.preview_text, "#333333");
}
#[test]
fn katana_dark_mermaid_theme_uses_app_preview_text_like_katana_viewer() {
    let dark = KdvThemeSnapshot::katana_dark()
        .krr_theme_for_diagram(&katana_markdown_model::DiagramKind::Mermaid);
    assert_eq!(dark.text, "#d4d4d4");
    assert_eq!(dark.preview_text, "#d4d4d4");
    assert_eq!(dark.plantuml_note_text, "#E0E0E0");
}
#[test]
fn export_table_tokens_derive_from_custom_document_surface_when_left_on_preset_defaults() {
    let mut theme = KdvThemeSnapshot::katana_light();
    theme.background = "#101820".to_string();
    theme.code_background = "#162534".to_string();
    theme.code_border = "#31475f".to_string();
    assert_eq!(theme.export_table_border(), "#31475f");
    assert_eq!(theme.export_table_header_background(), "#0078d4");
    assert_eq!(theme.export_table_header_text(), "#101820");
    assert_eq!(theme.export_table_even_row_background(), "#101820");
}
#[test]
fn export_table_tokens_keep_explicit_table_values() {
    let mut theme = KdvThemeSnapshot::katana_light();
    theme.background = "#101820".to_string();
    theme.code_background = "#162534".to_string();
    theme.code_border = "#31475f".to_string();
    theme.table_border = "#010203".to_string();
    theme.table_header_background = "#020304".to_string();
    theme.table_even_row_background = "#030405".to_string();
    assert_eq!(theme.export_table_border(), "#010203");
    assert_eq!(theme.export_table_header_background(), "#020304");
    assert_eq!(theme.export_table_header_text(), "#242424");
    assert_eq!(theme.export_table_even_row_background(), "#030405");
}
#[test]
fn default_export_table_header_uses_theme_accent() {
    let light = KdvThemeSnapshot::katana_light();
    let dark = KdvThemeSnapshot::katana_dark();
    assert_eq!(light.export_table_header_background(), light.alert_note);
    assert_eq!(dark.export_table_header_background(), dark.alert_note);
    assert_eq!(light.export_table_header_text(), light.background);
    assert_eq!(dark.export_table_header_text(), dark.background);
}
