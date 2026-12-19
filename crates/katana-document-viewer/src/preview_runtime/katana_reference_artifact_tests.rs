use std::path::Path;

use crate::preview_runtime::justfile_source::JustfileSource;
#[path = "katana_reference_artifact_audits.rs"]
mod reference_audits;
#[path = "katana_reference_artifact_files.rs"]
mod reference_files;
#[path = "katana_reference_artifact_openspec.rs"]
mod reference_openspec;
#[path = "katana_reference_artifact_parity.rs"]
mod reference_parity;
#[path = "katana_reference_artifact_payload.rs"]
mod reference_payload;
#[path = "katana_reference_artifact_requirements.rs"]
mod reference_requirements;
#[path = "katana_reference_artifact_runtime.rs"]
mod reference_runtime;

fn effective_justfile(root: &Path) -> Result<String, Box<dyn std::error::Error>> {
    JustfileSource::effective_justfile_text(&root.join("Justfile"))
        .map_err(std::io::Error::other)
        .map_err(Into::into)
}

#[cfg(test)]
#[path = "katana_reference_artifact_coverage_tests.rs"]
mod coverage_tests;
#[cfg(test)]
#[path = "katana_reference_artifact_tests_audit.rs"]
mod tests_audit;
#[cfg(test)]
#[path = "katana_reference_artifact_tests_basic.rs"]
mod tests_basic;
#[cfg(test)]
#[path = "katana_reference_artifact_tests_openspec.rs"]
mod tests_openspec;
