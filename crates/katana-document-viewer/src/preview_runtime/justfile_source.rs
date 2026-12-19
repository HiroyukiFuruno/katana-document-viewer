use std::fs;
use std::path::{Path, PathBuf};

pub(super) struct JustfileSource;

impl JustfileSource {
    pub(super) fn effective_justfile_text(path: &Path) -> Result<String, String> {
        let root = path
            .canonicalize()
            .map_err(|error| format!("Justfile is unavailable: {error}"))?;
        expand(
            &root,
            root.parent().unwrap_or(Path::new(".")),
            &mut Vec::new(),
        )
    }
}

fn expand(path: &Path, root: &Path, ancestry: &mut Vec<PathBuf>) -> Result<String, String> {
    let path = path
        .canonicalize()
        .map_err(|error| format!("Justfile import is missing: {}: {error}", path.display()))?;
    if ancestry.iter().any(|item| item == &path) {
        return Err(format!("Justfile import cycle: {}", path.display()));
    }
    if !path.starts_with(root) {
        return Err(format!(
            "Justfile import escapes repository: {}",
            path.display()
        ));
    }
    ancestry.push(path.clone());
    let result = expand_lines(&path, root, ancestry);
    ancestry.pop();
    result
}

fn expand_lines(path: &Path, root: &Path, ancestry: &mut Vec<PathBuf>) -> Result<String, String> {
    let text = fs::read_to_string(path)
        .map_err(|error| format!("Justfile is unreadable: {}: {error}", path.display()))?;
    let mut expanded = String::new();
    for line in text.split_inclusive(['\n']) {
        expanded.push_str(&expand_line(line, path, root, ancestry)?);
    }
    Ok(expanded)
}

fn expand_line(
    line: &str,
    path: &Path,
    root: &Path,
    ancestry: &mut Vec<PathBuf>,
) -> Result<String, String> {
    let trimmed = line.trim_end_matches(['\r', '\n']).trim();
    if trimmed.starts_with("import?") || trimmed.starts_with("mod ") {
        return Err(format!("unsupported Justfile import directive: {trimmed}"));
    }
    let Some(value) = trimmed.strip_prefix("import ") else {
        return Ok(line.to_string());
    };
    let imported = parse_import_path(value)?;
    let imported_path = path.parent().unwrap_or(root).join(imported);
    expand(&imported_path, root, ancestry)
}

fn parse_import_path(value: &str) -> Result<&str, String> {
    let value = value.trim();
    let Some(quote) = value.chars().next() else {
        return Err("Justfile import path is empty".to_string());
    };
    if quote != '\'' && quote != '"' || !value.ends_with(quote) || value.len() < 2 {
        return Err(format!(
            "unsupported Justfile import directive: import {value}"
        ));
    }
    Ok(&value[quote.len_utf8()..value.len() - quote.len_utf8()])
}

#[cfg(test)]
mod tests {
    use super::JustfileSource;
    use std::fs;

    #[test]
    fn expands_imported_recipes_and_rejects_missing_or_unsupported_imports()
    -> Result<(), Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        let root = directory.path();
        fs::create_dir(root.join("just"))?;
        fs::write(root.join("Justfile"), "import 'just/check.just'\n")?;
        fs::write(root.join("just/check.just"), "check:\n    echo checked\n")?;
        assert!(
            JustfileSource::effective_justfile_text(&root.join("Justfile"))?
                .contains("echo checked")
        );
        fs::remove_file(root.join("just/check.just"))?;
        assert!(JustfileSource::effective_justfile_text(&root.join("Justfile")).is_err());
        fs::write(root.join("Justfile"), "import? 'missing.just'\n")?;
        assert!(JustfileSource::effective_justfile_text(&root.join("Justfile")).is_err());
        Ok(())
    }

    #[test]
    fn rejects_import_cycles_and_paths_outside_the_repository()
    -> Result<(), Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        let root = directory.path().join("repository");
        fs::create_dir(&root)?;
        fs::write(root.join("Justfile"), "import 'Justfile'\n")?;
        assert!(JustfileSource::effective_justfile_text(&root.join("Justfile")).is_err());
        let outside = directory.path().join("outside.just");
        fs::write(outside, "check:\n    echo bad\n")?;
        fs::write(root.join("Justfile"), "import '../outside.just'\n")?;
        let outside = JustfileSource::effective_justfile_text(&root.join("Justfile"));
        assert!(matches!(outside, Err(e) if e.contains("escapes repository")));
        Ok(())
    }

    #[test]
    fn rejects_empty_and_malformed_import_paths() {
        for value in ["", "child.just", "'child.just"] {
            assert!(super::parse_import_path(value).is_err());
        }
    }

    #[test]
    fn reports_missing_and_invalid_utf8_entrypoints() -> std::io::Result<()> {
        let dir = tempfile::tempdir()?;
        let file = dir.path().join("Justfile");
        let missing = JustfileSource::effective_justfile_text(&file);
        assert!(matches!(missing, Err(e) if e.contains("unavailable")));
        fs::write(&file, [0xff])?;
        let invalid = JustfileSource::effective_justfile_text(&file);
        assert!(matches!(invalid, Err(e) if e.contains("unreadable")));
        Ok(())
    }
}
