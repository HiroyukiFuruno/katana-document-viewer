use super::{
    SCORE_CONTROL_DISABLED_SNIPPETS, SCORE_OVERLAY_CONTROL_SNIPPETS, ScoreSurfaceSources,
    assert_contains_all, normalize_newlines, recipe_body,
};

pub(super) fn score_surface_sources(
    root: &std::path::Path,
) -> Result<ScoreSurfaceSources, Box<dyn std::error::Error>> {
    Ok(ScoreSurfaceSources {
        preview_crop_tests: super::rust_source_bundle::RustSourceBundle::resolve(
            &root.join("tools/kdv-storybook/src/frame_score_preview_crop_tests.rs"),
            root,
        )?
        .source,
        visual_tests: super::rust_source_bundle::RustSourceBundle::resolve(
            &root.join("tools/kdv-storybook/src/frame_score_visual_tests.rs"),
            root,
        )?
        .source,
        preview_build_methods: std::fs::read_to_string(
            root.join("tools/kdv-storybook/src/preview_build_methods.rs"),
        )?,
        surface_parity_tests: super::rust_source_bundle::RustSourceBundle::resolve(
            &root.join("tools/kdv-storybook/src/frame_surface_parity_tests.rs"),
            root,
        )?
        .source,
    })
}
pub(super) fn assert_score_controls_disabled(sources: &ScoreSurfaceSources) {
    for (label, source) in [
        ("preview crop score", sources.preview_crop_tests.as_str()),
        (
            "export score surface",
            sources.preview_build_methods.as_str(),
        ),
        ("surface parity", sources.surface_parity_tests.as_str()),
    ] {
        assert_contains_all(label, source, SCORE_CONTROL_DISABLED_SNIPPETS);
    }
}
pub(super) fn assert_overlay_controls_rejected(sources: &ScoreSurfaceSources) {
    for (label, source) in [
        ("preview crop score", sources.preview_crop_tests.as_str()),
        ("export score surface", sources.visual_tests.as_str()),
    ] {
        assert!(
            source.contains("assert_no_overlay_controls"),
            "{label} must reject Storybook overlay controls in score surfaces"
        );
        assert_contains_all(label, source, SCORE_OVERLAY_CONTROL_SNIPPETS);
    }
}
pub(super) fn assert_active_release_recipes(
    root: &std::path::Path,
    justfile: &str,
) -> Result<(), String> {
    assert_release_contract_recipe(
        root,
        recipe_body(justfile, "release-verify")?,
        recipe_body(justfile, "release-contract-check")?,
    );
    assert_release_source_recipe(
        recipe_body(justfile, "release-contract-source-check")?,
        recipe_body(justfile, "_check")?,
    );
    assert!(recipe_body(justfile, "check")?.contains("{{VERIFICATION_STATE}} run --stage check"));
    Ok(())
}
pub(super) fn assert_release_contract_recipe(
    root: &std::path::Path,
    release_verify: &str,
    release_contract: &str,
) {
    assert!(
        release_verify.contains("release-contract-check"),
        "release-verify must enforce the active target release contract before package/publish"
    );
    assert!(
        release_contract.contains("release-contract-source-check")
            && release_contract.contains("browser_session_adapter_contract"),
        "release-contract-check must enforce its source prerequisite and browser-session adapter contract"
    );
    assert!(
        root.join("scripts/release/verify-release-contract.py")
            .is_file(),
        "release contract script must exist"
    );
}
pub(super) fn assert_release_source_recipe(source_contract: &str, normal_check: &str) {
    assert!(
        source_contract.contains("scripts/release/verify-release-contract.py")
            && source_contract.contains("--self-test")
            && source_contract.contains("--target-version"),
        "the source prerequisite must self-test and validate the active release contract"
    );
    assert!(
        normal_check.starts_with("_check: release-contract-source-check "),
        "normal checks must enforce the release source contract before building"
    );
}
pub(super) fn assert_legacy_release_dod_recipe(root: &std::path::Path, release_dod: &str) {
    assert!(
        release_dod.contains("scripts/release/assert-viewer-recovery-dod.py")
            && release_dod.contains("--self-test"),
        "legacy Storybook UI releases must retain the viewer recovery DoD"
    );
    assert!(
        root.join("scripts/release/assert-viewer-recovery-dod.py")
            .is_file(),
        "legacy viewer recovery DoD script must exist"
    );
}
pub(super) fn acceptance_script_required_source_artifacts(
    source: &str,
) -> std::collections::BTreeSet<String> {
    let source = normalize_newlines(source);
    let Some((_, after_start)) = source.split_once("required=(\n") else {
        return std::collections::BTreeSet::new();
    };
    let Some((body, _)) = after_start.split_once("\n)") else {
        return std::collections::BTreeSet::new();
    };

    body.lines()
        .map(str::trim)
        .filter(|line| line.starts_with("target/"))
        .map(str::to_owned)
        .collect()
}
pub(super) fn release_dod_required_source_artifacts(
    source: &str,
) -> std::collections::BTreeSet<String> {
    source
        .lines()
        .filter_map(quoted_python_path)
        .filter(|path| {
            path.starts_with("target/kdv-storybook-window-")
                || *path == "target/acceptance/kdv-storybook-scroll-performance.txt"
        })
        .map(str::to_owned)
        .collect()
}
pub(super) fn quoted_python_path(line: &str) -> Option<&str> {
    let (_, after_first_quote) = line.split_once('"')?;
    let (path, _) = after_first_quote.split_once('"')?;
    Some(path)
}
pub(super) fn assert_hover_screenshot_artifact_contract(
    root: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let window_loop =
        std::fs::read_to_string(root.join("tools/kdv-storybook/src/window_loop/text_capture.rs"))?;
    let compact: String = window_loop.split_whitespace().collect();
    assert!(
        compact
            .contains("write_stage_canvas_png(&self.args.screenshot_output,\"hover\",&hovered,)")
            && compact.contains("write_canvas_png(&self.args.screenshot_output,&base,)"),
        "hover screenshot smoke must write base to the primary artifact and hover to the stage artifact"
    );
    Ok(())
}
pub(super) fn assert_live_acceptance_doc_contract(
    root: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let acceptance_doc = std::fs::read_to_string(root.join(
        "openspec/changes/archive/2026-09-28-v0-2-0-markdown-viewer-kuc-integration/storybook-user-acceptance.md",
    ))?;
    let current_acceptance_section = acceptance_doc
        .split("## Evidence")
        .next()
        .unwrap_or(acceptance_doc.as_str());
    assert!(
        acceptance_doc.contains("/opt/homebrew/bin/rtk just storybook-live-acceptance-artifact")
            && acceptance_doc.contains("headless live-acceptance artifact")
            && acceptance_doc.contains("KUC 実 UI tree")
            && acceptance_doc.contains("Dark toggle typed action")
            && acceptance_doc.contains("human acceptance の代替ではない"),
        "storybook-user-acceptance.md must document the live acceptance artifact aid"
    );
    assert!(
        !current_acceptance_section.contains("live OS artifact")
            && !current_acceptance_section.contains("CoreGraphics")
            && !current_acceptance_section.contains("screencapture"),
        "storybook-user-acceptance.md current contract must not describe OS-window live artifact capture as the current acceptance aid"
    );
    Ok(())
}
