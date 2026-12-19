use super::effective_justfile;
use super::reference_audits::PARITY_AUDIT_REQUIREMENTS;
use super::reference_files::ReferenceArtifactFiles;
use super::reference_parity::ReferenceParity;
use super::reference_payload::ReferenceArtifactPayload;
use super::reference_requirements::{
    REFERENCE_REQUIREMENTS, VIEWER_EXPORT_PARITY_REFERENCE_FILES, VISUAL_PARITY_REFERENCE_FILES,
};
use super::reference_runtime::RUNTIME_PARITY_REQUIREMENTS;

#[test]
fn katana_reference_artifacts_are_fixed_in_kdv_assets() -> Result<(), Box<dyn std::error::Error>> {
    let root = ReferenceParity::workspace_root()?;
    for requirement in REFERENCE_REQUIREMENTS {
        requirement.assert_satisfied(&root)?;
    }
    Ok(())
}

#[test]
fn katana_reference_artifacts_cover_svg_and_diagram_visual_parity()
-> Result<(), Box<dyn std::error::Error>> {
    let root = ReferenceParity::workspace_root()?;
    for relative_path in VISUAL_PARITY_REFERENCE_FILES {
        let path = root.join(relative_path);
        assert!(
            path.is_file(),
            "missing KatanA visual parity reference artifact: {}",
            path.display()
        );
    }
    Ok(())
}

#[test]
fn katana_reference_artifacts_cover_viewer_html_pdf_parity()
-> Result<(), Box<dyn std::error::Error>> {
    let root = ReferenceParity::workspace_root()?;
    for relative_path in VIEWER_EXPORT_PARITY_REFERENCE_FILES {
        let path = root.join(relative_path);
        assert!(
            path.is_file(),
            "missing KatanA viewer/export parity reference artifact: {}",
            path.display()
        );
    }
    Ok(())
}

#[test]
fn katana_reference_artifacts_have_expected_signatures_and_payloads()
-> Result<(), Box<dyn std::error::Error>> {
    let root = ReferenceParity::workspace_root()?;
    for relative_path in VIEWER_EXPORT_PARITY_REFERENCE_FILES {
        ReferenceArtifactPayload::new(relative_path).assert_valid(&root)?;
    }
    for relative_path in VISUAL_PARITY_REFERENCE_FILES {
        ReferenceArtifactPayload::new(relative_path).assert_valid(&root)?;
    }
    Ok(())
}

#[test]
fn katana_reference_artifacts_are_connected_to_requirement_parity_gates()
-> Result<(), Box<dyn std::error::Error>> {
    let root = ReferenceParity::workspace_root()?;
    let justfile = effective_justfile(&root)?;
    let storybook_check = ReferenceArtifactFiles::recipe_body(&justfile, "storybook-check")?;
    let score_check = ReferenceArtifactFiles::recipe_body(&justfile, "storybook-score-check")?;
    for requirement in PARITY_AUDIT_REQUIREMENTS {
        let artifact = root.join(requirement.reference_artifact);
        assert!(
            artifact.is_file(),
            "missing parity reference for {}: {}",
            requirement.name,
            artifact.display()
        );
        for gate in requirement.gates {
            assert!(
                score_check.contains(gate) || storybook_check.contains(gate),
                "KatanA parity requirement `{}` is not connected to gate `{gate}`",
                requirement.name
            );
        }
    }
    Ok(())
}

#[test]
fn katana_reference_artifacts_are_connected_to_score_check()
-> Result<(), Box<dyn std::error::Error>> {
    let root = ReferenceParity::workspace_root()?;
    let justfile = effective_justfile(&root)?;
    let score_check = ReferenceArtifactFiles::recipe_body(&justfile, "storybook-score-check")?;
    for requirement in PARITY_AUDIT_REQUIREMENTS {
        for gate in requirement.gates {
            assert!(
                score_check.contains(gate),
                "KatanA parity requirement `{}` must be proven by storybook-score-check gate `{gate}`",
                requirement.name
            );
        }
    }
    Ok(())
}

#[test]
fn katana_runtime_parity_requirements_are_connected_to_storybook_check()
-> Result<(), Box<dyn std::error::Error>> {
    let root = ReferenceParity::workspace_root()?;
    let justfile = effective_justfile(&root)?;
    let storybook_check = ReferenceArtifactFiles::recipe_body(&justfile, "storybook-check")?;
    let registry_consumer_suite = storybook_check.contains("storybook-registry-consumer-suite");
    for requirement in RUNTIME_PARITY_REQUIREMENTS {
        assert!(
            registry_consumer_suite || storybook_check.contains(requirement.gate),
            "KatanA runtime parity requirement `{}` is not connected to storybook-check gate `{}`",
            requirement.name,
            requirement.gate
        );
        for supporting_gate in requirement.supporting_gates {
            assert!(
                registry_consumer_suite || storybook_check.contains(supporting_gate),
                "KatanA runtime parity requirement `{}` is not connected to supporting gate `{supporting_gate}`",
                requirement.name
            );
        }
        assert!(
            !requirement.categories.is_empty(),
            "KatanA runtime parity requirement `{}` must declare score categories",
            requirement.name
        );
    }
    Ok(())
}

#[test]
fn katana_runtime_parity_requirements_are_connected_to_score_check()
-> Result<(), Box<dyn std::error::Error>> {
    let root = ReferenceParity::workspace_root()?;
    let justfile = effective_justfile(&root)?;
    let score_check = ReferenceArtifactFiles::recipe_body(&justfile, "storybook-score-check")?;
    for requirement in RUNTIME_PARITY_REQUIREMENTS {
        assert!(
            score_check.contains(requirement.gate),
            "KatanA runtime parity requirement `{}` must be proven by storybook-score-check gate `{}`",
            requirement.name,
            requirement.gate
        );
        for supporting_gate in requirement.supporting_gates {
            assert!(
                score_check.contains(supporting_gate),
                "KatanA runtime parity requirement `{}` must be proven by storybook-score-check supporting gate `{supporting_gate}`",
                requirement.name
            );
        }
    }
    Ok(())
}
