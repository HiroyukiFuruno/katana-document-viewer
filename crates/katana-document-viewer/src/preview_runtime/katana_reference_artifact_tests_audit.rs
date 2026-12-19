use super::reference_audits::PARITY_AUDIT_REQUIREMENTS;
use super::reference_files::ReferenceArtifactFiles;
use super::reference_parity::{ParityAuditCategory, ReferenceParity};
use super::reference_runtime::RUNTIME_PARITY_REQUIREMENTS;

#[test]
fn katana_runtime_parity_audit_declares_category_gates() {
    for requirement in RUNTIME_PARITY_REQUIREMENTS {
        for category in requirement.categories {
            assert!(
                requirement.has_gate_for_category(*category),
                "KatanA runtime parity requirement `{}` declares {:?} without a matching gate",
                requirement.name,
                category
            );
        }
    }
}

#[test]
fn katana_reference_artifacts_runtime_parity_audit_covers_reported_visual_and_performance_risks() {
    let visual_interaction: &[ParityAuditCategory] = &[
        ParityAuditCategory::Visual,
        ParityAuditCategory::Interaction,
    ];
    let all: &[ParityAuditCategory] = &[
        ParityAuditCategory::Visual,
        ParityAuditCategory::Interaction,
        ParityAuditCategory::Performance,
    ];
    for (name, categories) in [
        ("katana-viewer-sidebar-navigation", visual_interaction),
        ("katana-viewer-media-controls", visual_interaction),
        ("katana-viewer-slideshow", all),
        ("katana-viewer-settings-toggles", all),
    ] {
        assert_runtime_requirement_categories(name, categories);
    }
}

fn assert_runtime_requirement_categories(name: &str, expected_categories: &[ParityAuditCategory]) {
    let requirement = RUNTIME_PARITY_REQUIREMENTS
        .iter()
        .find(|requirement| requirement.name == name);
    assert!(
        requirement.is_some(),
        "missing runtime parity requirement `{name}`"
    );
    let Some(requirement) = requirement else {
        return;
    };
    for category in expected_categories {
        assert!(
            requirement.categories.contains(category),
            "KatanA runtime parity requirement `{}` must declare {:?}",
            requirement.name,
            category
        );
    }
}

#[test]
fn katana_reference_artifact_parity_audit_declares_score_categories() {
    assert_requirement_categories_have_gates();
    assert_all_categories_are_covered();
}

fn assert_requirement_categories_have_gates() {
    for requirement in PARITY_AUDIT_REQUIREMENTS {
        assert!(
            !requirement.categories.is_empty(),
            "KatanA parity requirement `{}` must declare score categories",
            requirement.name
        );
        for category in requirement.categories {
            assert!(
                requirement.has_gate_for_category(*category),
                "KatanA parity requirement `{}` declares {:?} without a matching gate",
                requirement.name,
                category
            );
        }
    }
}

fn assert_all_categories_are_covered() {
    for category in [
        ParityAuditCategory::Visual,
        ParityAuditCategory::Semantic,
        ParityAuditCategory::Interaction,
        ParityAuditCategory::Performance,
    ] {
        assert!(
            PARITY_AUDIT_REQUIREMENTS
                .iter()
                .any(|requirement| requirement.categories.contains(&category)),
            "KatanA parity audit must include {:?} evidence",
            category
        );
    }
}

#[test]
fn katana_reference_artifacts_are_all_explicitly_audited() -> Result<(), Box<dyn std::error::Error>>
{
    let root = ReferenceParity::workspace_root()?;
    let mut actual = ReferenceArtifactFiles::reference_artifact_files(&root)?;
    let mut expected = ReferenceArtifactFiles::audited_reference_artifact_files();
    actual.sort();
    expected.sort();
    actual.dedup();
    expected.dedup();

    assert_eq!(
        expected, actual,
        "all KatanA reference artifacts must be explicitly listed in viewer/export parity audit"
    );
    Ok(())
}
