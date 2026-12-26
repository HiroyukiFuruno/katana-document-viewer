use super::*;

#[test]
fn preview_config_uses_kuc_document_line_height_ratio() {
    let typography = ViewerTypographyConfig {
        preview_font_size: 14,
    };

    let config = PreviewBuildSupport::preview_config(
        ViewerViewport {
            width: 640.0,
            height: 320.0,
        },
        0.0,
        false,
        ViewerInteractionConfig::default(),
        ViewerMode::Document,
        typography,
        ViewerSearchState::default(),
    );

    assert_eq!(Some(14.0 * DOCUMENT_LINE_HEIGHT_RATIO), config.line_height);
}

#[test]
fn preview_config_hides_code_copy_controls_in_slideshow_like_katana() {
    let interaction = ViewerInteractionConfig {
        code_controls_enabled: true,
        ..Default::default()
    };

    let config = PreviewBuildSupport::preview_config(
        ViewerViewport {
            width: 640.0,
            height: 320.0,
        },
        0.0,
        false,
        interaction,
        ViewerMode::Slideshow,
        ViewerTypographyConfig::default(),
        ViewerSearchState::default(),
    );

    assert!(!config.interaction.code_controls_enabled);
}

#[test]
fn preview_config_keeps_code_copy_controls_in_document_mode() {
    let interaction = ViewerInteractionConfig {
        code_controls_enabled: true,
        ..Default::default()
    };

    let config = PreviewBuildSupport::preview_config(
        ViewerViewport {
            width: 640.0,
            height: 320.0,
        },
        0.0,
        false,
        interaction,
        ViewerMode::Document,
        ViewerTypographyConfig::default(),
        ViewerSearchState::default(),
    );

    assert!(config.interaction.code_controls_enabled);
}

#[test]
fn storybook_dark_theme_uses_katana_viewer_preview_tokens_for_diagrams() {
    let theme = PreviewBuildSupport::kdv_theme(true);

    assert_eq!(theme.background, "#1e1e1e");
    assert_eq!(theme.text, "#d4d4d4");
    assert_eq!(
        theme.background, theme.diagram_background,
        "storybook diagram render should use KatanA viewer preview background"
    );
    assert_eq!(
        theme.text, theme.diagram_text,
        "storybook diagram render should use KatanA viewer preview text"
    );
}

#[test]
fn preview_config_theme_fingerprint_tracks_diagram_render_tokens() {
    let viewport = ViewerViewport {
        width: 640.0,
        height: 320.0,
    };
    let dark = PreviewBuildSupport::kdv_theme(true);
    let mut changed = dark.clone();
    changed.diagram_text = "#ffffff".to_string();

    let baseline = PreviewBuildSupport::preview_config_for_theme(
        viewport,
        0.0,
        dark.clone(),
        ViewerInteractionConfig::default(),
        ViewerMode::Document,
        ViewerTypographyConfig::default(),
        ViewerSearchState::default(),
    );
    let changed = PreviewBuildSupport::preview_config_for_theme(
        viewport,
        0.0,
        changed,
        ViewerInteractionConfig::default(),
        ViewerMode::Document,
        ViewerTypographyConfig::default(),
        ViewerSearchState::default(),
    );

    assert_ne!(baseline.theme.fingerprint, changed.theme.fingerprint);
    assert!(baseline.theme.fingerprint.contains(&dark.diagram_text));
    assert!(
        baseline
            .theme
            .fingerprint
            .contains(&dark.diagram_background)
    );
}
