use super::{StorybookScoreEvidence, StorybookScoreReport};
#[path = "acceptance_artifact_source_graph.rs"]
mod acceptance_artifact_source_graph;
#[path = "acceptance_artifact_source_graph_tests.rs"]
mod acceptance_artifact_source_graph_tests;
use crate::preview_runtime::justfile_source::JustfileSource;
#[path = "storybook_score_gate_rust_source_bundle.rs"]
mod rust_source_bundle;
#[path = "storybook_score_gate_rust_source_bundle_tests.rs"]
mod rust_source_bundle_tests;

fn effective_justfile(root: &std::path::Path) -> Result<String, Box<dyn std::error::Error>> {
    JustfileSource::effective_justfile_text(&root.join("Justfile"))
        .map_err(std::io::Error::other)
        .map_err(Into::into)
}
#[path = "storybook_score_gate_contract_input_tests.rs"]
mod contract_input_tests;
#[path = "storybook_score_gate_dod_graph_helper.rs"]
mod dod_graph_helper;
#[path = "storybook_score_gate_dod_graph_helper_tests.rs"]
mod dod_graph_helper_tests;
#[path = "storybook_score_gate_dod_source_tests.rs"]
mod dod_source_tests;
#[path = "storybook_score_gate_graph_python.rs"]
mod graph_python;
#[path = "storybook_score_gate_release_acceptance_tests.rs"]
mod release_acceptance_tests;
#[path = "storybook_score_gate_category_tests.rs"]
mod score_gate_category_tests;
use release_acceptance_tests::assert_legacy_storybook_acceptance_contract;
#[path = "storybook_score_gate_artifact_recipe_tests.rs"]
mod artifact_recipe_tests;
use artifact_recipe_tests::assert_reference_score_artifact_recipe;
#[path = "storybook_score_gate_kuc_boundary_tests.rs"]
mod kuc_boundary_tests;
use kuc_boundary_tests::{
    LINUX_EMOJI_FONT_PIN_REQUIRED_SNIPPETS, LINUX_EMOJI_INSTALL_SCRIPT_REQUIRED_SNIPPETS,
    SCORE_CONTROL_DISABLED_SNIPPETS, SCORE_OVERLAY_CONTROL_SNIPPETS, ScoreSurfaceSources,
};
#[path = "storybook_score_gate_release_dod_snippets_01.rs"]
mod release_dod_snippets_01;
use release_dod_snippets_01::{
    CI_PLANTUML_RUNTIME_REQUIRED_SNIPPETS, JUST_TEST_STORYBOOK_ISOLATION_REQUIRED_SNIPPETS,
    PREFLIGHT_PLANTUML_RUNTIME_REQUIRED_SNIPPETS, RELEASE_DOD_REQUIRED_SNIPPETS_01,
    RELEASE_WORKFLOW_RUNTIME_REQUIRED_SNIPPETS,
};
#[path = "storybook_score_gate_release_dod_snippets_02.rs"]
mod release_dod_snippets_02;
use release_dod_snippets_02::RELEASE_DOD_REQUIRED_SNIPPETS_02;
#[path = "storybook_score_gate_release_dod_snippets_03.rs"]
mod release_dod_snippets_03;
use release_dod_snippets_03::RELEASE_DOD_REQUIRED_SNIPPETS_03;
#[path = "storybook_score_gate_release_dod_snippets_04.rs"]
mod release_dod_snippets_04;
use release_dod_snippets_04::{RELEASE_DOD_REQUIRED_SNIPPETS_04, RELEASE_DOD_REQUIRED_SNIPPETS_05};
#[path = "storybook_score_gate_acceptance_contract_snippets.rs"]
mod acceptance_contract_snippets;
#[path = "storybook_score_gate_diagram_scale_contract_tests.rs"]
mod diagram_scale_contract_tests;
#[path = "storybook_score_gate_diagram_source_bundle_helpers.rs"]
mod diagram_source_bundle_helpers;
use acceptance_contract_snippets::{
    ACCEPTANCE_ARTIFACT_RECIPE_REQUIRED_SNIPPETS, ACCEPTANCE_ARTIFACT_SCRIPT_REQUIRED_SNIPPETS,
    ACCEPTANCE_DOC_REQUIRED_SNIPPETS, LIVE_ACCEPTANCE_RECIPE_REQUIRED_SNIPPETS,
    LIVE_ACCEPTANCE_SCRIPT_REQUIRED_SNIPPETS, passing_evidence,
};
#[path = "storybook_score_gate_release_contract_graph_helper.rs"]
mod release_contract_graph_helper;
#[path = "storybook_score_gate_release_contract_graph_helper_tests.rs"]
mod release_contract_graph_helper_tests;
#[path = "storybook_score_gate_release_contract_helpers.rs"]
mod release_contract_helpers;
use release_contract_graph_helper::assert_release_contract_sources;
use release_contract_helpers::{
    acceptance_script_required_source_artifacts, assert_active_release_recipes,
    assert_hover_screenshot_artifact_contract, assert_legacy_release_dod_recipe,
    assert_live_acceptance_doc_contract, assert_overlay_controls_rejected,
    assert_score_controls_disabled, release_dod_required_source_artifacts, score_surface_sources,
};
#[path = "storybook_score_gate_contract_assertion_helpers.rs"]
mod contract_assertion_helpers;
use contract_assertion_helpers::{
    assert_contains_all, assert_linux_emoji_install_contract, assert_linux_runtime_requirements,
    assert_publish_script_requires_clean_token, assert_release_publish_recipe, normalize_newlines,
    recipe_body, workspace_root,
};
