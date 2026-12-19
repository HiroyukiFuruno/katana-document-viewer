use super::{
    acceptance_script_required_source_artifacts, assert_hover_screenshot_artifact_contract,
    assert_live_acceptance_doc_contract, contract_assertion_helpers::workspace_for, recipe_body,
    score_surface_sources,
};
use std::{fs, path::Path};

#[test]
fn recipe_lookup_requires_a_complete_body_and_accepts_crlf() -> Result<(), String> {
    assert_eq!(
        recipe_body("test:\r\n    check\r\n\r\n", "test")?,
        "test:\r\n    check"
    );
    assert!(recipe_body("pretest:\n    echo wrong\n\n", "test").is_err());
    assert!(recipe_body("test:\n    incomplete", "test").is_err());
    assert!(workspace_for(Path::new("only-crate")).is_err());
    Ok(())
}

#[test]
fn truncated_acceptance_lists_cannot_supply_release_inputs() {
    for source in ["target/file\n)", "required=(\ntarget/missing-end\n"] {
        assert!(acceptance_script_required_source_artifacts(source).is_empty());
    }
}

#[test]
fn score_and_acceptance_checks_require_every_input() -> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let root = directory.path();
    let source = root.join("tools/kdv-storybook/src");
    fs::create_dir_all(&source)?;
    for file in [
        "frame_score_preview_crop_tests.rs",
        "frame_score_visual_tests.rs",
        "preview_build_methods.rs",
        "frame_surface_parity_tests.rs",
    ] {
        let result = score_surface_sources(root);
        assert!(
            matches!(result, Err(error) if error.to_string().contains(file)
            || error.downcast_ref::<std::io::Error>().is_some_and(|io| io.kind() == std::io::ErrorKind::NotFound))
        );
        fs::write(source.join(file), "fn sample() {}\n")?;
    }
    score_surface_sources(root)?;
    assert!(assert_hover_screenshot_artifact_contract(root).is_err());
    assert!(assert_live_acceptance_doc_contract(root).is_err());
    Ok(())
}
