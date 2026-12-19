use std::path::{Path, PathBuf};

pub(crate) struct ReferenceParity;

impl ReferenceParity {
    pub(crate) fn workspace_root() -> Result<PathBuf, Box<dyn std::error::Error>> {
        Self::workspace_root_from(Path::new(env!("CARGO_MANIFEST_DIR")))
    }

    pub(super) fn workspace_root_from(path: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let Some(root) = path.parent().and_then(Path::parent) else {
            return Err(format!(
                "crate manifest must be below workspace crates directory: {}",
                path.display()
            )
            .into());
        };
        Ok(root.to_path_buf())
    }

    pub(crate) fn openspec_requirement_names(spec: &str) -> impl Iterator<Item = &str> {
        spec.lines().filter_map(|line| {
            line.strip_prefix("### Requirement: ")
                .map(str::trim)
                .filter(|name| !name.is_empty())
        })
    }

    pub(crate) fn gate_matches_category(gate: &str, category: ParityAuditCategory) -> bool {
        match category {
            ParityAuditCategory::Visual => Self::gate_matches_visual(gate),
            ParityAuditCategory::Semantic => Self::gate_matches_semantic(gate),
            ParityAuditCategory::Interaction => Self::gate_matches_interaction(gate),
            ParityAuditCategory::Performance => gate.contains("performance"),
        }
    }

    fn gate_matches_visual(gate: &str) -> bool {
        gate.contains("visual")
            || gate.contains("screenshot")
            || gate.contains("surface_equivalence")
            || gate.contains("frame_matches_export_surface")
    }

    fn gate_matches_semantic(gate: &str) -> bool {
        [
            "fixture_score_matrix",
            "surface_equivalence",
            "frame_matches_export_surface",
            "link-footnote",
            "search",
            "selection",
            "task-checkbox",
            "accordion",
        ]
        .iter()
        .any(|needle| gate.contains(needle))
    }

    fn gate_matches_interaction(gate: &str) -> bool {
        [
            "window",
            "interaction",
            "link-footnote",
            "search",
            "slideshow",
            "selection",
            "media-control",
            "settings",
            "task-checkbox",
            "accordion",
        ]
        .iter()
        .any(|needle| gate.contains(needle))
    }
}

pub(crate) struct ReferenceRequirement {
    pub(crate) directory: &'static str,
    pub(crate) extension: &'static str,
}

pub(crate) struct ParityAuditRequirement {
    pub(crate) name: &'static str,
    pub(crate) reference_artifact: &'static str,
    pub(crate) gates: &'static [&'static str],
    pub(crate) categories: &'static [ParityAuditCategory],
}

pub(crate) struct RuntimeParityRequirement {
    pub(crate) name: &'static str,
    pub(crate) gate: &'static str,
    pub(crate) supporting_gates: &'static [&'static str],
    pub(crate) categories: &'static [ParityAuditCategory],
}

pub(crate) struct OpenSpecRequirementParity {
    pub(crate) requirement: &'static str,
    pub(crate) gates: &'static [&'static str],
}

impl OpenSpecRequirementParity {
    pub(crate) const fn new(requirement: &'static str, gates: &'static [&'static str]) -> Self {
        Self { requirement, gates }
    }
}

impl RuntimeParityRequirement {
    pub(crate) const fn new(
        name: &'static str,
        gate: &'static str,
        supporting_gates: &'static [&'static str],
        categories: &'static [ParityAuditCategory],
    ) -> Self {
        Self {
            name,
            gate,
            supporting_gates,
            categories,
        }
    }

    pub(crate) fn has_gate_for_category(&self, category: ParityAuditCategory) -> bool {
        ReferenceParity::gate_matches_category(self.gate, category)
            || self
                .supporting_gates
                .iter()
                .any(|gate| ReferenceParity::gate_matches_category(gate, category))
    }
}

impl ParityAuditRequirement {
    pub(crate) const fn new(
        name: &'static str,
        reference_artifact: &'static str,
        gates: &'static [&'static str],
        categories: &'static [ParityAuditCategory],
    ) -> Self {
        Self {
            name,
            reference_artifact,
            gates,
            categories,
        }
    }

    pub(crate) fn has_gate_for_category(&self, category: ParityAuditCategory) -> bool {
        self.gates
            .iter()
            .any(|gate| ReferenceParity::gate_matches_category(gate, category))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ParityAuditCategory {
    Visual,
    Semantic,
    Interaction,
    Performance,
}

impl ReferenceRequirement {
    pub(crate) const fn new(directory: &'static str, extension: &'static str) -> Self {
        Self {
            directory,
            extension,
        }
    }

    pub(crate) fn assert_satisfied(&self, root: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let directory = root.join(self.directory);
        assert!(
            directory.is_dir(),
            "missing KatanA reference directory in KDV assets: {}",
            directory.display()
        );
        assert!(
            self.has_reference_artifact(&directory)?,
            "missing KatanA reference artifact in KDV assets: {}/*.{}",
            directory.display(),
            self.extension
        );
        Ok(())
    }

    pub(crate) fn has_reference_artifact(&self, directory: &Path) -> std::io::Result<bool> {
        for entry in std::fs::read_dir(directory)? {
            if self.is_reference_artifact(&entry?.path()) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub(crate) fn is_reference_artifact(&self, path: &Path) -> bool {
        path.is_file()
            && path.file_name().and_then(|name| name.to_str()) != Some(".gitkeep")
            && path.extension().and_then(|extension| extension.to_str()) == Some(self.extension)
    }
}
