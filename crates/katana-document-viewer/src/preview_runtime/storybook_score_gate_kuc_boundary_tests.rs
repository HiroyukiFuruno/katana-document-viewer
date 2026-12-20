use super::{assert_contains_all, effective_justfile, recipe_body, workspace_root};

#[test]
fn storybook_kuc_smoke_uses_the_registry_resolved_storybook_consumer()
-> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let script = std::fs::read_to_string(root.join("scripts/storybook-kuc-smoke.sh"))?;

    assert_contains_all(
        "storybook-kuc-smoke.sh",
        &script,
        &[
            "test -p kdv-storybook --locked document_viewer",
            "test -p katana-document-viewer --locked --lib document_surface",
            "test -p katana-document-viewer --locked asset_loader",
            "test -p katana-document-viewer --locked direct_",
        ],
    );
    assert!(
        !script.contains("../katana-ui-core")
            && !script.contains("katana-ui-core-storybook --locked"),
        "storybook smoke must exercise the registry-resolved KDV consumer, not a sibling KUC checkout"
    );

    Ok(())
}
#[test]
fn storybook_link_footnote_gate_keeps_real_pointer_jump_tests()
-> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let justfile = effective_justfile(&root)?;
    let link_footnote_check = recipe_body(&justfile, "storybook-link-footnote-check-core")?;

    for required in [
        "storybook_window_footnote_reference_click_jumps_to_definition",
        "storybook_window_footnote_backlink_click_jumps_to_reference",
        "storybook_window_sample_footnote",
    ] {
        assert!(
            link_footnote_check.contains(required),
            "storybook-link-footnote-check-core must include `{required}`"
        );
    }
    Ok(())
}
#[test]
fn storybook_slideshow_screenshot_smoke_keeps_close_stage_evidence()
-> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let justfile = effective_justfile(&root)?;
    let slideshow_smoke = recipe_body(&justfile, "storybook-slideshow-screenshot-smoke")?;
    let window_slideshow_smoke =
        recipe_body(&justfile, "storybook-window-slideshow-screenshot-smoke")?;

    assert!(
        slideshow_smoke.contains("target/kdv-storybook-slideshow-smoke-close.png"),
        "storybook-slideshow-screenshot-smoke must verify close stage screenshot"
    );
    assert!(
        window_slideshow_smoke.contains("target/kdv-storybook-window-slideshow-smoke-close.png"),
        "storybook-window-slideshow-screenshot-smoke must verify close stage screenshot"
    );
    Ok(())
}
#[test]
fn storybook_kuc_visual_gate_keeps_presentation_downscale_quality_contract()
-> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let justfile = effective_justfile(&root)?;
    let visual_check = recipe_body(&justfile, "storybook-kuc-visual-check-core")?;

    assert!(
        visual_check.contains("window_loop_delegates_window_presentation_to_kuc")
            && visual_check.contains(
                "scaled_logical_frame_buffer_is_presented_through_kuc_at_window_buffer_size"
            )
            && visual_check.contains("presented_file_tree_selection_pixels_click_the_same_rows"),
        "storybook-kuc-visual-check-core must include KUC presentation downscale quality tests"
    );
    Ok(())
}
#[test]
fn storybook_media_control_gate_keeps_diagram_min_height_contract()
-> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let justfile = effective_justfile(&root)?;
    let media_check = recipe_body(&justfile, "storybook-media-control-clickability-check-core")?;
    let full_media_check = recipe_body(
        &justfile,
        "storybook-media-control-clickability-check-full-core",
    )?;
    assert_diagram_controls(media_check);
    assert_icon_recipes(
        "storybook-media-control-clickability-check-core",
        media_check,
    );
    assert_icon_recipes(
        "storybook-media-control-clickability-check-full-core",
        full_media_check,
    );
    assert_diagram_smoke(&justfile)
}

fn assert_diagram_smoke(justfile: &str) -> Result<(), Box<dyn std::error::Error>> {
    let diagram_smoke = recipe_body(justfile, "storybook-window-diagram-screenshot-smoke")?;
    let drawio_smoke = recipe_body(justfile, "storybook-window-drawio-diagram-screenshot-smoke")?;

    for recipe in [diagram_smoke, drawio_smoke] {
        assert!(
            !recipe.contains("hover-copy-source") && !recipe.contains("copy-source.png"),
            "real window diagram smoke must match KatanA normal diagram controls without default copy-source overlay"
        );
    }
    Ok(())
}
pub(super) struct ScoreSurfaceSources {
    pub(super) preview_crop_tests: String,
    pub(super) visual_tests: String,
    pub(super) preview_build_methods: String,
    pub(super) surface_parity_tests: String,
}
pub(super) const SCORE_CONTROL_DISABLED_SNIPPETS: &[&str] = &[
    "image_controls_enabled: false",
    "diagram_controls_enabled: false",
    "code_controls_enabled: false",
];
pub(super) const SCORE_OVERLAY_CONTROL_SNIPPETS: &[&str] = &[
    "copy-code",
    "copy-source",
    "fullscreen",
    "zoom-in",
    "reset-view",
];
pub(super) const LINUX_EMOJI_FONT_PIN_REQUIRED_SNIPPETS: &[&str] =
    &[".github/scripts/install-linux-render-dependencies.sh"];
pub(super) const LINUX_EMOJI_INSTALL_SCRIPT_REQUIRED_SNIPPETS: &[&str] = &[
    "emoji_version='2.047-0ubuntu0.24.04.1'",
    "emoji_package_url=\"https://archive.ubuntu.com/ubuntu/pool/main/f/fonts-noto-color-emoji/${emoji_package}_${emoji_version}_all.deb\"",
    "emoji_package_sha256='b102b62ce6a7313315223cff5e052bdf8fc0ad162c9e961ce0dc2202bc139ce2'",
    "emoji_font_sha256='93cdc4ee9aa40e2afceecc63da0ca05ec7aab4bec991ece51a6b52389f48a477'",
    "curl --fail --location --silent --show-error",
    "sudo dpkg --install",
    "fonts-noto-cjk graphviz imagemagick xvfb xclip",
    "libfreetype6-dev libfontconfig1-dev",
    "KUC_PINNED_LINUX_EMOJI_SHA256=${emoji_font_sha256}",
];

fn assert_diagram_controls(media_check: &str) {
    assert!(
        media_check.contains("diagram_controls_keep_katana_min_container_height_for_short_surface"),
        "storybook-media-control-clickability-check-core must include KUC diagram min-height tests"
    );
    assert!(
        media_check.contains("diagram_controls_use_katana_icon_preset_by_default"),
        "storybook-media-control-clickability-check-core must include KatanA diagram control icon preset tests"
    );
    assert!(
        media_check.contains("diagram_control_icons_can_be_overridden_from_host_config"),
        "storybook-media-control-clickability-check-core must include external media control icon override tests"
    );
    assert!(
        media_check
            .contains("storybook_window_diagram_controls_survive_continuous_kuc_hit_sequence_without_asset_reload"),
        "storybook-media-control-clickability-check-core must include continuous KUC hit diagram control tests"
    );
    assert!(
        media_check.contains(
            "storybook_window_fullscreen_diagram_overlay_controls_dispatch_from_kuc_hits"
        ),
        "storybook-media-control-clickability-check-core must include fullscreen overlay KUC hit diagram control tests"
    );
}

fn assert_icon_recipes(recipe_name: &str, recipe: &str) {
    assert!(
        recipe.contains("every_diagram_control_uses_katana_icon_asset_source"),
        "{recipe_name} must include KatanA diagram control icon source tests"
    );
    assert!(
        recipe.contains("diagram_control_buttons_keep_transparent_base_in_dark_and_light"),
        "{recipe_name} must include KDV light and dark diagram control rendering tests"
    );
    assert!(
        recipe.contains("kuc_default_diagram_control_icons_match_katana_asset_files"),
        "{recipe_name} must include exact KatanA asset file parity for KUC default diagram icons"
    );
    assert!(
        recipe.contains("diagram_control_icons_render_as_katana_glyphs_not_blocky_squares"),
        "{recipe_name} must include rendered KDV diagram icon pixel-shape tests"
    );
    assert!(
        recipe.contains("diagram_controls_follow_katana_top_and_grid_layout"),
        "{recipe_name} must include KatanA 28px / 2px diagram controller grid layout tests"
    );
}
