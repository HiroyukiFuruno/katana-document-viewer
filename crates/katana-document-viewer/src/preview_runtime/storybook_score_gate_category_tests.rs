use super::{
    assert_legacy_storybook_acceptance_contract, assert_overlay_controls_rejected,
    assert_release_contract_sources, assert_score_controls_disabled, effective_justfile,
    passing_evidence, recipe_body, score_surface_sources, workspace_root,
};

use super::{StorybookScoreEvidence, StorybookScoreReport};
#[test]
fn storybook_score_gate_uses_minimum_category_score() {
    let report = StorybookScoreReport {
        visual_score: 100,
        semantic_score: 99,
        interaction_score: 94,
        performance_score: 100,
        evidence: passing_evidence(),
    };

    assert_eq!(94, report.final_score());
    assert!(!report.is_pass());
}
#[test]
fn storybook_score_gate_passes_only_when_all_categories_are_at_least_95() {
    let report = StorybookScoreReport {
        visual_score: 95,
        semantic_score: 95,
        interaction_score: 95,
        performance_score: 95,
        evidence: passing_evidence(),
    };

    assert_eq!(95, report.final_score());
    assert!(report.is_pass());
}
#[test]
fn storybook_score_gate_rejects_scores_without_reference_and_runtime_evidence() {
    let report = StorybookScoreReport {
        visual_score: 100,
        semantic_score: 100,
        interaction_score: 100,
        performance_score: 100,
        evidence: StorybookScoreEvidence::default(),
    };

    assert!(!report.is_pass());
    assert_eq!(
        vec![
            "visual:katana-reference",
            "semantic:export-reference",
            "interaction:runtime-actions",
            "interaction:os-clipboard",
            "performance:budget-gate",
        ],
        report.missing_evidence()
    );
}
#[test]
fn storybook_check_recipe_keeps_all_score_category_gates() -> Result<(), Box<dyn std::error::Error>>
{
    let root = workspace_root()?;
    let justfile = effective_justfile(&root)?;
    let storybook_check = recipe_body(&justfile, "storybook-check")?;
    for required in ["storybook-registry-consumer-suite", "storybook-score-check"] {
        assert!(
            storybook_check.contains(required),
            "storybook-check must include `{required}`"
        );
    }

    let score_check = recipe_body(&justfile, "storybook-score-check")?;
    for &required in SCORE_CHECK_REQUIREMENTS {
        assert!(
            score_check.contains(required),
            "storybook-score-check must include `{required}`"
        );
    }
    Ok(())
}
#[test]
fn storybook_score_gate_keeps_interactive_controls_disabled_for_reference_comparison()
-> Result<(), Box<dyn std::error::Error>> {
    let sources = score_surface_sources(&workspace_root()?)?;

    assert_score_controls_disabled(&sources);
    assert_overlay_controls_rejected(&sources);
    Ok(())
}
#[test]
fn storybook_treeview_core_gate_keeps_window_hover_and_collapse_pixel_contracts()
-> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let justfile = effective_justfile(&root)?;
    let treeview_check = recipe_body(&justfile, "storybook-treeview-check-core")?;

    for required in [
        "rendered_file_tree_directory_hover_paints_kuc_row_background",
        "rendered_file_tree_directory_click_collapses_visible_rows_and_pixels",
    ] {
        assert!(
            treeview_check.contains(required),
            "storybook-treeview-check-core must include `{required}`"
        );
    }
    Ok(())
}
#[test]
fn release_verify_uses_the_active_target_release_contract() -> Result<(), Box<dyn std::error::Error>>
{
    let root = workspace_root()?;
    assert_release_contract_sources(&root)?;
    assert_legacy_storybook_acceptance_contract(&root)?;
    Ok(())
}

const SCORE_CHECK_REQUIREMENTS: &[&str] = &[
    "katana_reference_artifacts",
    "storybook_score_visual_uses_katana_preview_crop_reference",
    "storybook_sample_top_local_text_metrics_match_katana_reference",
    "storybook_score_visual_uses_katana_sample_diagrams_crop_reference",
    "storybook_sample_diagrams_local_svg_metrics_match_katana_reference",
    "storybook_score_visual_uses_katana_export_png_reference",
    "storybook_score_gate_keeps_interactive_controls_disabled_for_reference_comparison",
    "storybook_preview_crop_score_excludes_storybook_overlay_controls",
    "storybook_score_export_surface_excludes_overlay_controls",
    "storybook_score_audit",
    "fixture_score_matrix",
    "surface_equivalence",
    "storybook_frame_matches_export_surface_for_katana_viewer",
    "storybook_frame_matches_export_surface_for_katana_viewer -- --ignored --exact --test-threads=1",
    "storybook_frame_matches_export_surface_for_katana_viewer_diagrams -- --ignored --exact --test-threads=1",
    "storybook-entrypoint-check",
    "storybook-content-check-core",
    "storybook-emoji-check-core",
    "storybook-treeview-check-core",
    "storybook-interaction-check-core",
    "storybook-coordinate-contract-check-core",
    "storybook-hover-contract-check-core",
    "storybook-clipboard-smoke",
    "storybook-clipboard-keyboard-smoke",
    "storybook-clipboard-drag-smoke",
    "storybook-selection-contract-check-core",
    "storybook-selection-screenshot-smoke",
    "storybook-settings-contract-check-core",
    "storybook-window-smoke",
    "katana_intro_text_keeps_readable_frame_band_heights",
    "katana_language_link_underline_reaches_frame_pixels",
    "direct_html_margin_left_fixture_reaches_frame_pixels",
    "storybook-window-sidebar-screenshot-smoke",
    "storybook-window-sidebar-narrow-screenshot-smoke",
    "storybook-window-sidebar-large-screenshot-smoke",
    "storybook-window-hover-screenshot-smoke",
    "storybook-window-hover-wide-screenshot-smoke",
    "direct/html-margin-left.html",
    "storybook-window-footnote-screenshot-smoke",
    "storybook-window-selection-screenshot-smoke",
    "storybook-window-code-copy-screenshot-smoke",
    "storybook-kuc-visual-check-core",
    "storybook-performance-check-core",
    "storybook-media-control-clickability-check-full-core",
    "storybook-code-block-check-core",
    "storybook-diagram-load-check-core",
    "storybook-window-diagram-screenshot-smoke",
    "storybook-window-drawio-diagram-screenshot-smoke",
    "storybook-link-footnote-check-core",
    "storybook-slideshow-check-core",
    "storybook-slideshow-screenshot-smoke",
    "storybook-window-slideshow-screenshot-smoke",
    "storybook-search-check-core",
    "storybook-task-checkbox-check-core",
    "storybook-accordion-check-core",
    "storybook-toc-check-core",
    "storybook-unresolved-metadata-check-core",
    "storybook-scroll-resize-contract-check",
];
