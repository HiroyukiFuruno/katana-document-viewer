use super::effective_justfile;
use super::reference_files::ReferenceArtifactFiles;
use super::reference_openspec::OPENSPEC_REQUIREMENT_PARITY;
use super::reference_parity::ReferenceParity;

#[test]
fn openspec_requirements_are_connected_to_storybook_gates() -> Result<(), Box<dyn std::error::Error>>
{
    let root = ReferenceParity::workspace_root()?;
    let spec = std::fs::read_to_string(root.join(
        "openspec/changes/archive/2026-09-28-v0-2-0-markdown-viewer-kuc-integration/specs/markdown-viewer-kuc-integration/spec.md",
    ))?;
    let justfile = effective_justfile(&root)?;
    let storybook_check = ReferenceArtifactFiles::recipe_body(&justfile, "storybook-check")?;
    let registry_consumer_suite = storybook_check.contains("storybook-registry-consumer-suite");

    assert_openspec_requirements_connected(&spec, &justfile, "storybook-check", |gate| {
        registry_consumer_suite || storybook_check.contains(gate) || gate == "storybook-check"
    });
    Ok(())
}

#[test]
fn openspec_requirements_are_connected_to_score_check() -> Result<(), Box<dyn std::error::Error>> {
    let root = ReferenceParity::workspace_root()?;
    let spec = std::fs::read_to_string(root.join(
        "openspec/changes/archive/2026-09-28-v0-2-0-markdown-viewer-kuc-integration/specs/markdown-viewer-kuc-integration/spec.md",
    ))?;
    let justfile = effective_justfile(&root)?;
    let score_check = ReferenceArtifactFiles::recipe_body(&justfile, "storybook-score-check")?;

    assert_openspec_requirements_connected(&spec, &justfile, "storybook-score-check", |gate| {
        gate == "storybook-score-check" || score_check.contains(gate)
    });
    Ok(())
}

#[test]
fn openspec_runtime_parity_audit_covers_reported_visual_and_performance_risks() {
    assert_openspec_requirement_gates(SLIDESHOW_REQUIREMENT, SLIDESHOW_GATES);
    assert_openspec_requirement_gates(DIAGRAM_REQUIREMENT, DIAGRAM_GATES);
    assert_openspec_requirement_gates(INTERACTION_REQUIREMENT, INTERACTION_GATES);
    assert_openspec_requirement_gates(CLIPBOARD_REQUIREMENT, CLIPBOARD_GATES);
}

const SLIDESHOW_REQUIREMENT: &str =
    "Markdown viewer はDocument modeとSlideshow modeを切り替えられなければならない";
const DIAGRAM_REQUIREMENT: &str =
    "external artifactは並列load可能なassetとして扱われなければならない";
const INTERACTION_REQUIREMENT: &str =
    "hover / selection / media controls をinteraction設定で制御しなければならない";
const CLIPBOARD_REQUIREMENT: &str = "表示テキストは選択とclipboard copyができなければならない";
const SLIDESHOW_GATES: &[&str] = &[
    "storybook-slideshow-check-core",
    "storybook-slideshow-screenshot-smoke",
    "storybook-window-slideshow-screenshot-smoke",
    "storybook-performance-check-core",
];
const DIAGRAM_GATES: &[&str] = &[
    "storybook-diagram-load-check-core",
    "storybook-window-diagram-screenshot-smoke",
    "storybook-window-drawio-diagram-screenshot-smoke",
    "storybook-performance-check-core",
];
const INTERACTION_GATES: &[&str] = &[
    "storybook-hover-contract-check-core",
    "storybook-selection-contract-check-core",
    "storybook-window-selection-screenshot-smoke",
    "storybook-media-control-clickability-check-full-core",
    "storybook-window-diagram-screenshot-smoke",
    "storybook-window-drawio-diagram-screenshot-smoke",
];
const CLIPBOARD_GATES: &[&str] = &[
    "storybook-selection-contract-check-core",
    "storybook-selection-screenshot-smoke",
    "storybook-window-selection-screenshot-smoke",
    "storybook-clipboard-smoke",
    "storybook-clipboard-keyboard-smoke",
    "storybook-clipboard-drag-smoke",
];

fn assert_openspec_requirements_connected(
    spec: &str,
    justfile: &str,
    check_name: &str,
    gate_connected: impl Fn(&str) -> bool,
) {
    for requirement in ReferenceParity::openspec_requirement_names(spec) {
        let parity = OPENSPEC_REQUIREMENT_PARITY
            .iter()
            .find(|parity| parity.requirement == requirement);
        assert!(
            parity.is_some(),
            "OpenSpec requirement `{requirement}` has no parity gate mapping"
        );
        let Some(parity) = parity else { continue };
        for gate in parity.gates {
            assert!(
                justfile.contains(gate),
                "OpenSpec requirement `{}` references unknown gate `{gate}`",
                parity.requirement
            );
            assert!(
                gate_connected(gate),
                "OpenSpec requirement `{}` gate `{gate}` is not connected to {check_name}",
                parity.requirement
            );
        }
    }
}

fn assert_openspec_requirement_gates(requirement: &str, expected_gates: &[&str]) {
    let parity = OPENSPEC_REQUIREMENT_PARITY
        .iter()
        .find(|parity| parity.requirement == requirement);
    assert!(
        parity.is_some(),
        "OpenSpec requirement `{requirement}` has no parity mapping"
    );
    let Some(parity) = parity else {
        return;
    };
    for gate in expected_gates {
        assert!(
            parity.gates.contains(gate),
            "OpenSpec requirement `{requirement}` must include parity gate `{gate}`"
        );
    }
}

#[test]
fn toc_openspec_requirement_uses_dedicated_storybook_gate() {
    let parity = OPENSPEC_REQUIREMENT_PARITY
        .iter()
        .find(|parity| parity.requirement == "KMM AST由来の目次を表示しなければならない");
    assert!(parity.is_some(), "TOC OpenSpec requirement must be mapped");
    let Some(parity) = parity else {
        return;
    };

    assert!(
        parity.gates.contains(&"storybook-toc-check-core"),
        "TOC OpenSpec requirement must be connected to storybook-toc-check-core"
    );
}
