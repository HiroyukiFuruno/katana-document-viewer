use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

#[path = "acceptance_artifact_source_graph_parser.rs"]
mod parser;
use parser::{
    heredoc_marker, parse_python_helper_directive, parse_required_array, parse_source_directive,
};
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct AcceptanceArtifactSourceGraph {
    pub(crate) files: Vec<PathBuf>,
    pub(crate) required: Vec<String>,
}
pub(super) struct AcceptanceSources;

impl AcceptanceSources {
    pub(super) fn resolve_acceptance_artifact_sources(
        entry: &Path,
    ) -> Result<AcceptanceArtifactSourceGraph, String> {
        Self::resolve_script_sources(entry, true)
    }

    pub(super) fn resolve_script_sources(
        entry: &Path,
        require_required: bool,
    ) -> Result<AcceptanceArtifactSourceGraph, String> {
        let root = entry
            .parent()
            .ok_or_else(|| "acceptance artifact entry has no parent directory".to_string())?;
        let entry = canonical_file(entry, root, "entry")?;
        let mut files = Vec::new();
        let mut seen = BTreeSet::new();
        let mut required = None;
        visit_source(&entry, root, &mut files, &mut seen, &mut required)?;
        let required = match required {
            Some(entries) if !entries.is_empty() => entries,
            _ if require_required => return Err("required array must not be empty".to_string()),
            _ => Vec::new(),
        };
        Ok(AcceptanceArtifactSourceGraph { files, required })
    }

    pub(super) fn read_script_source_bundle(
        entry: &Path,
        require_required: bool,
    ) -> Result<(AcceptanceArtifactSourceGraph, String), String> {
        let graph = Self::resolve_script_sources(entry, require_required)?;
        read_bundle(graph)
    }
}

fn read_bundle(
    graph: AcceptanceArtifactSourceGraph,
) -> Result<(AcceptanceArtifactSourceGraph, String), String> {
    let mut bundle = String::new();
    for path in &graph.files {
        let source = fs::read_to_string(path)
            .map_err(|error| format!("cannot read resolved source {}: {error}", path.display()))?;
        bundle.push_str(&source);
    }
    Ok((graph, bundle))
}

fn visit_source(
    path: &Path,
    root: &Path,
    files: &mut Vec<PathBuf>,
    seen: &mut BTreeSet<PathBuf>,
    required: &mut Option<Vec<String>>,
) -> Result<(), String> {
    let path = canonical_file(path, root, "source")?;
    if !seen.insert(path.clone()) {
        return Err(format!("duplicate acceptance source: {}", path.display()));
    }
    let source = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read acceptance source {}: {error}", path.display()))?;
    files.push(path.clone());
    if let Some(local_required) = parse_required_array(&source, &path)? {
        if required.is_some() {
            return Err(format!("duplicate required array: {}", path.display()));
        }
        *required = Some(local_required);
    }
    if path.extension().is_some_and(|extension| extension == "sh") {
        visit_shell_sources(&source, &path, root, files, seen, required)?;
    }
    Ok(())
}

fn visit_shell_sources(
    source: &str,
    path: &Path,
    root: &Path,
    files: &mut Vec<PathBuf>,
    seen: &mut BTreeSet<PathBuf>,
    required: &mut Option<Vec<String>>,
) -> Result<(), String> {
    let mut heredoc_end = None;
    for line in source.lines() {
        if let Some(end) = heredoc_end {
            if line.trim() == end {
                heredoc_end = None;
            }
            continue;
        }
        if line.contains("<<") {
            heredoc_end = heredoc_marker(line);
            continue;
        }
        visit_shell_reference(line, path, root, files, seen, required)?;
    }
    Ok(())
}

fn visit_shell_reference(
    line: &str,
    path: &Path,
    root: &Path,
    files: &mut Vec<PathBuf>,
    seen: &mut BTreeSet<PathBuf>,
    required: &mut Option<Vec<String>>,
) -> Result<(), String> {
    if let Some(reference) = parse_source_directive(line)? {
        let parent = path
            .parent()
            .ok_or_else(|| format!("source has no parent: {}", path.display()))?;
        visit_source(&parent.join(reference), root, files, seen, required)?;
    }
    if let Some(reference) = parse_python_helper_directive(line)? {
        let helper_dir = if root.file_name().is_some_and(|name| name == "release") {
            root.to_path_buf()
        } else {
            root.join("release")
        };
        visit_source(&helper_dir.join(reference), root, files, seen, required)?;
    }
    Ok(())
}

fn canonical_file(path: &Path, root: &Path, label: &str) -> Result<PathBuf, String> {
    if path
        .components()
        .any(|component| matches!(component, Component::ParentDir))
    {
        return Err(format!(
            "{label} path escapes repository: {}",
            path.display()
        ));
    }
    let canonical_root = root
        .canonicalize()
        .map_err(|error| format!("cannot resolve repository root {}: {error}", root.display()))?;
    let canonical = path
        .canonicalize()
        .map_err(|error| format!("missing {label} source {}: {error}", path.display()))?;
    if !canonical.starts_with(&canonical_root) {
        return Err(format!(
            "{label} path escapes repository: {}",
            path.display()
        ));
    }
    Ok(canonical)
}

#[cfg(test)]
#[path = "acceptance_artifact_source_graph_io_tests.rs"]
mod io_tests;
