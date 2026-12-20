use super::{
    LIVE_ACCEPTANCE_RECIPE_REQUIRED_SNIPPETS, LIVE_ACCEPTANCE_SCRIPT_REQUIRED_SNIPPETS,
    acceptance_artifact_source_graph::AcceptanceSources, assert_contains_all,
    assert_live_acceptance_doc_contract, assert_publish_script_requires_clean_token,
    assert_release_publish_recipe, effective_justfile, recipe_body, workspace_root,
};

pub(super) fn assert_reference_score_artifact_recipe(
    justfile: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let recipe = recipe_body(justfile, "storybook-reference-score-artifact")?;
    assert_contains_all(
        "storybook-reference-score-artifact recipe",
        recipe,
        &[
            "KDV_STORYBOOK_PREVIEW_CROP_DUMP_DIR=\"{{REPO_ROOT}}/target/acceptance/preview-crop-reference\"",
            "storybook_score_visual_uses_katana_",
        ],
    );
    Ok(())
}
#[test]
fn storybook_live_acceptance_artifact_is_reproducible_from_just()
-> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let justfile = effective_justfile(&root)?;
    let recipe = recipe_body(&justfile, "storybook-live-acceptance-artifact")?;

    assert_contains_all(
        "storybook-live-acceptance-artifact recipe",
        recipe,
        LIVE_ACCEPTANCE_RECIPE_REQUIRED_SNIPPETS,
    );

    let (_, script) = AcceptanceSources::read_script_source_bundle(
        &root.join("scripts/release/generate-storybook-live-acceptance-artifact.sh"),
        false,
    )
    .map_err(std::io::Error::other)?;
    assert_contains_all(
        "live acceptance artifact script",
        &script,
        LIVE_ACCEPTANCE_SCRIPT_REQUIRED_SNIPPETS,
    );
    assert_live_acceptance_doc_contract(&root)?;

    Ok(())
}
#[test]
fn release_publish_depends_on_release_check() -> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let justfile = effective_justfile(&root)?;
    let publish_script = std::fs::read_to_string(root.join("scripts/release/publish-crates.sh"))?;
    let release_publish = recipe_body(&justfile, "release-publish")?;

    assert_release_publish_recipe(&root, release_publish);
    assert_publish_script_requires_clean_token(&publish_script);
    Ok(())
}
#[test]
fn release_publish_retries_registry_failures_from_the_immutable_tag()
-> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let publish_script = std::fs::read_to_string(root.join("scripts/release/publish-crates.sh"))?;
    let recovery =
        std::fs::read_to_string(root.join(".github/workflows/release-publish-retry.yml"))?;

    assert_contains_all(
        "publish retry script",
        &publish_script,
        &[
            "PUBLISH_ATTEMPTS:-3",
            "PUBLISH_RETRY_DELAY_SECONDS:-10",
            "if is_published katana-document-viewer",
            "if cargo publish",
            "sleep \"${delay}\"",
        ],
    );
    assert_contains_all(
        "release publish recovery workflow",
        &recovery,
        &[
            "path: release-source",
            "ref: ${{ inputs.version }}",
            "git -C release-source rev-parse HEAD",
            "../release-tools/scripts/release/publish-crates.sh",
        ],
    );
    Ok(())
}
#[test]
fn release_scripts_do_not_depend_on_obsolete_preview_egui_package()
-> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let obsolete_script = root.join("scripts/release/verify-internal-dependencies.sh");
    assert!(
        !obsolete_script.exists(),
        "obsolete release script must not check removed katana-document-preview-egui package"
    );

    for script in [
        "scripts/release/publish-crates.sh",
        "scripts/release/verify-version.sh",
        "scripts/release/verify-release-target.py",
        "scripts/release/assert-viewer-recovery-dod.py",
    ] {
        let content = std::fs::read_to_string(root.join(script))?;
        assert!(
            !content.contains("katana-document-preview-egui")
                && !content.contains("katana-document-preview ="),
            "{script} must not depend on obsolete katana-document-preview-egui release metadata"
        );
    }

    Ok(())
}
#[test]
fn document_surface_boundary_requires_the_registry_kuc_artifact()
-> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let (_, script) = AcceptanceSources::read_script_source_bundle(
        &root.join("scripts/document-surface-boundary-check.sh"),
        false,
    )
    .map_err(std::io::Error::other)?;

    assert_registry_kuc_artifact_contract(&script);

    Ok(())
}
#[test]
fn document_surface_boundary_checks_kuc_optional_backends_from_the_resolved_graph()
-> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let (_, script) = AcceptanceSources::read_script_source_bundle(
        &root.join("scripts/document-surface-boundary-check.sh"),
        false,
    )
    .map_err(std::io::Error::other)?;

    assert_kuc_optional_backend_contract(&script)?;

    Ok(())
}
pub(super) fn assert_registry_kuc_artifact_contract(script: &str) {
    assert_contains_all(
        "document-surface-boundary-check.sh",
        script,
        &[
            "metadata --locked --format-version 1",
            "kuc_consumer_graph.py\" \"$kuc_version\"",
            "KUC_ROOT overrides are forbidden",
            "git|path",
        ],
    );
    for forbidden in [
        "resolve_cargo_package_root",
        "manifest_path",
        "kuc_core_source_root",
        "check_file_tree_facade_contract",
        "katana-ui-core-storybook --locked",
        "pub mod raster_host;",
    ] {
        assert!(
            !script.contains(forbidden),
            "unexpected KUC source inspection: {forbidden}"
        );
    }
}
pub(super) fn assert_kuc_optional_backend_contract(
    script: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    assert_contains_all(
        "document-surface-boundary-check.sh",
        script,
        &[
            "kuc_tree=",
            "\"$kuc_tree\" | grep -E \"$vendor_pattern\"",
            "raster-host",
            "FileTree::render",
            "SettingsList::new",
        ],
    );
    let root = workspace_root()?;
    let justfile = effective_justfile(&root)?;
    assert!(!justfile.contains("KUC_ROOT"));
    assert!(!justfile.contains("test -p katana-ui-core"));
    Ok(())
}
