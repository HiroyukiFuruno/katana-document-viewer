use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

#[path = "storybook_score_gate_rust_source_bundle_comments.rs"]
mod comments;

#[derive(Debug, PartialEq, Eq)]
pub(super) struct RustSourceBundle {
    pub(crate) files: Vec<PathBuf>,
    pub(crate) source: String,
}

impl RustSourceBundle {
    pub(super) fn resolve(entry: &Path, repository_root: &Path) -> Result<Self, String> {
        let root = canonical_dir(repository_root)?;
        let entry = canonical_file(entry, &root, "entry")?;
        let mut files = Vec::new();
        let mut source = String::new();
        let mut seen = BTreeSet::new();
        visit(&entry, &root, &mut files, &mut source, &mut seen)?;
        Ok(Self { files, source })
    }
}

fn visit(
    path: &Path,
    root: &Path,
    files: &mut Vec<PathBuf>,
    bundle: &mut String,
    seen: &mut BTreeSet<PathBuf>,
) -> Result<(), String> {
    let path = canonical_file(path, root, "source")?;
    if !seen.insert(path.clone()) {
        return Err(format!("duplicate Rust source: {}", path.display()));
    }
    let source = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read Rust source {}: {error}", path.display()))?;
    files.push(path.clone());
    bundle.push_str(&format!("// SOURCE: {}\n{}\n", path.display(), source));
    let lines = comments::strip(&source)?;
    visit_modules(&lines, &path, root, files, bundle, seen)
}

fn visit_modules(
    lines: &str,
    path: &Path,
    root: &Path,
    files: &mut Vec<PathBuf>,
    bundle: &mut String,
    seen: &mut BTreeSet<PathBuf>,
) -> Result<(), String> {
    let mut pending_path = None;
    for line in lines.lines() {
        if let Some(reference) = module_reference(line, path, &mut pending_path)? {
            let parent = path
                .parent()
                .ok_or_else(|| format!("source has no parent: {}", path.display()))?;
            visit(&parent.join(reference), root, files, bundle, seen)?;
        }
    }
    if pending_path.is_some() {
        return Err(format!("unterminated path module in {}", path.display()));
    }
    Ok(())
}

fn module_reference(
    line: &str,
    path: &Path,
    pending_path: &mut Option<String>,
) -> Result<Option<String>, String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.contains("include!") || trimmed.contains("include_str!") {
        return Err(format!(
            "unsupported include declaration in {}",
            path.display()
        ));
    }
    if trimmed.starts_with("#[path") {
        *pending_path = Some(parse_path_attribute(trimmed, path)?);
        return Ok(None);
    }
    resolve_declaration(trimmed, path, pending_path)
}

fn resolve_declaration(
    trimmed: &str,
    path: &Path,
    pending_path: &mut Option<String>,
) -> Result<Option<String>, String> {
    if !external_module_declaration(trimmed) || trimmed.ends_with('{') {
        if pending_path.is_some() {
            return Err(format!(
                "path attribute is not followed by external mod in {}",
                path.display()
            ));
        }
        return Ok(None);
    }
    pending_path
        .take()
        .map(Some)
        .ok_or_else(|| format!("unsupported module declaration in {}", path.display()))
}

fn external_module_declaration(line: &str) -> bool {
    line.starts_with("mod ")
        || line.starts_with("pub mod ")
        || ["crate", "self", "super"]
            .iter()
            .any(|scope| line.starts_with(&format!("pub({scope}) mod ")))
        || ["pub(in crate", "pub(in self", "pub(in super"]
            .iter()
            .any(|scope| line.starts_with(scope) && line.contains(") mod "))
}

fn parse_path_attribute(line: &str, path: &Path) -> Result<String, String> {
    let prefix = "#[path = \"";
    let Some(rest) = line.strip_prefix(prefix) else {
        return Err(format!(
            "dynamic or unsupported path attribute in {}",
            path.display()
        ));
    };
    let Some(reference) = rest.strip_suffix("\"]") else {
        return Err(format!("dynamic path attribute in {}", path.display()));
    };
    if reference.is_empty() || reference.contains('$') || reference.contains('"') {
        return Err(format!("dynamic path attribute in {}", path.display()));
    }
    Ok(reference.to_owned())
}

fn canonical_dir(path: &Path) -> Result<PathBuf, String> {
    let display = path.display();
    path.canonicalize()
        .map_err(|error| format!("cannot resolve repository root {display}: {error}"))
}

fn canonical_file(path: &Path, root: &Path, label: &str) -> Result<PathBuf, String> {
    if path
        .components()
        .any(|part| matches!(part, Component::ParentDir))
    {
        return Err(format!("{label} path escapes repository: {path:?}"));
    }
    let canonical = path
        .canonicalize()
        .map_err(|error| format!("missing {label} source {}: {error}", path.display()))?;
    if !canonical.starts_with(root) {
        return Err(format!("{label} path escapes repository: {path:?}"));
    }
    Ok(canonical)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    #[test]
    fn module_declarations_require_a_base_path() {
        let source = "#[path = \"child.rs\"]\nmod child;";
        let empty = Path::new("");
        let result = super::visit_modules(
            source,
            empty,
            empty,
            &mut Vec::new(),
            &mut String::new(),
            &mut BTreeSet::new(),
        );
        assert!(matches!(result, Err(e) if e.contains("source has no parent")));
    }
}
