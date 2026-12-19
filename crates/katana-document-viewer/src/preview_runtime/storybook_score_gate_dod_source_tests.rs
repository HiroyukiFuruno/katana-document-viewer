use super::{assert_contains_all, workspace_root};

pub(super) fn read_dod_source_bundle(
    root: &std::path::Path,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut bundle =
        std::fs::read_to_string(root.join("scripts/release/assert-viewer-recovery-dod.py"))?;
    for path in super::dod_graph_helper::canonical_dod_source_paths(root)? {
        bundle.push('\n');
        bundle.push_str(&std::fs::read_to_string(path)?);
    }
    Ok(bundle)
}

#[test]
fn release_dod_source_modules_are_tracked_for_freshness() -> Result<(), Box<dyn std::error::Error>>
{
    let root = workspace_root()?;
    let config = std::fs::read_to_string(root.join("scripts/release/dod_config_core.py"))?;
    assert_contains_all(
        "release DoD source module manifest",
        &config,
        &[
            "DOD_CONFIGURATION_SOURCES",
            "DOD_SUPPORT_MODULE_SOURCES",
            "dod_artifact_manifest.py",
            "dod_artifact_freshness.py",
            "dod_selftest_manifest_freshness.py",
            "dod_source_tracking.py",
        ],
    );
    for relative in [
        "scripts/release/dod_config_core.py",
        "scripts/release/dod_artifact_manifest.py",
        "scripts/release/dod_artifact_freshness.py",
        "scripts/release/dod_selftest_manifest_freshness.py",
        "scripts/release/dod_source_tracking.py",
    ] {
        assert!(
            root.join(relative).is_file(),
            "DoD source module must exist: {relative}"
        );
    }
    Ok(())
}
