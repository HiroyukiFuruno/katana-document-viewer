use std::path::Path;

pub(super) fn parse_python_helper_directive(line: &str) -> Result<Option<&str>, String> {
    let Some((_, suffix)) = line.split_once("python3 \"$ROOT/scripts/release/") else {
        return Ok(None);
    };
    let Some((reference, _)) = suffix.split_once('"') else {
        return Err(format!("unterminated Python helper path: {line}"));
    };
    if reference.is_empty() || reference.contains('$') || reference.contains('/') {
        return Err(format!("dynamic Python helper path: {line}"));
    }
    Ok(Some(reference))
}

pub(super) fn parse_source_directive(line: &str) -> Result<Option<&str>, String> {
    let trimmed = line.trim();
    let Some(rest) = trimmed
        .strip_prefix("source ")
        .or_else(|| trimmed.strip_prefix(". "))
    else {
        return Ok(None);
    };
    let Some(path) = rest.strip_prefix("\"$script_dir/") else {
        return Err(format!(
            "dynamic or unsupported source directive: {trimmed}"
        ));
    };
    let Some(reference) = path.strip_suffix('"') else {
        return Err(format!("unterminated source directive: {trimmed}"));
    };
    if reference.is_empty() || reference.contains('$') || reference.contains('"') {
        return Err(format!("dynamic source path: {trimmed}"));
    }
    Ok(Some(reference))
}

pub(super) fn parse_required_array(
    source: &str,
    path: &Path,
) -> Result<Option<Vec<String>>, String> {
    let mut lines = source.lines();
    let mut found = None;
    while let Some(line) = lines.next() {
        if line.trim() != "required=(" {
            continue;
        }
        if found.is_some() {
            return Err(format!("duplicate required array: {}", path.display()));
        }
        found = Some(parse_required_entries(&mut lines, path)?);
    }
    Ok(found)
}

fn parse_required_entries<'a>(
    lines: &mut impl Iterator<Item = &'a str>,
    path: &Path,
) -> Result<Vec<String>, String> {
    let mut values = Vec::new();
    for value_line in lines {
        let value = value_line.trim();
        if value == ")" {
            return Ok(values);
        }
        let value = parse_required_value(value, path)?;
        if value.is_empty() || values.iter().any(|item| item == &value) {
            return Err(format!(
                "duplicate or empty required entry in {}",
                path.display()
            ));
        }
        if !value.starts_with("target/") {
            return Err(format!(
                "required entry is not a target literal in {}",
                path.display()
            ));
        }
        values.push(value);
    }
    Err(format!("unterminated required array in {}", path.display()))
}

fn parse_required_value(value: &str, path: &Path) -> Result<String, String> {
    if let Some(value) = value.strip_prefix('"') {
        return value
            .strip_suffix('"')
            .map(str::to_string)
            .ok_or_else(|| format!("dynamic required entry in {}", path.display()));
    }
    if value.starts_with("target/") {
        return Ok(value.to_string());
    }
    Err(format!("dynamic required entry in {}", path.display()))
}

pub(super) fn heredoc_marker(line: &str) -> Option<&str> {
    let marker = line.split_once("<<")?.1.trim_start_matches('-').trim();
    let marker = marker.strip_prefix('"').map_or(marker, |value| value);
    let marker = marker.strip_prefix('\'').map_or(marker, |value| value);
    marker.split(['"', '\'', ' ', '\t']).next()
}

#[cfg(test)]
#[path = "acceptance_artifact_source_graph_parser_tests.rs"]
mod tests;
