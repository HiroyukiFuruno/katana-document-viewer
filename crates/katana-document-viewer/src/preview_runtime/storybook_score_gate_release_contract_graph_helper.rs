use std::{
    ffi::OsStr,
    io,
    path::{Component, Path, PathBuf},
    process::Command,
};

use super::{assert_active_release_recipes, assert_contains_all, effective_justfile};

pub(super) fn assert_release_contract_sources(
    root: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let justfile = effective_justfile(root)?;
    assert_active_release_recipes(root, &justfile)?;
    let bundle = release_contract_bundle(root)?;
    assert_release_contract_markers(&bundle);
    Ok(())
}

fn release_contract_bundle(root: &Path) -> Result<String, io::Error> {
    canonical_release_contract_paths(root)?
        .into_iter()
        .try_fold(String::new(), |mut text, path| {
            text.push_str(&std::fs::read_to_string(path)?);
            text.push('\n');
            Ok::<_, io::Error>(text)
        })
}

fn assert_release_contract_markers(bundle: &str) {
    assert_contains_all(
        "multi-format release contract",
        bundle,
        &[
            "multi-format-viewer",
            "SELECTED_ENGINES",
            "hayro",
            "office2pdf",
            "ironcalc",
            "FORBIDDEN_ENGINE_PACKAGES",
            "KUC_VERSION",
            "katana-render-runtime",
            "registry+https://github.com/rust-lang/crates.io-index",
            "browser_session_adapter_contract",
            "KRR_CHROME_BIN",
        ],
    );
}

pub(super) fn canonical_release_contract_paths(root: &Path) -> Result<Vec<PathBuf>, io::Error> {
    let candidates =
        std::env::var_os("PYTHON").map_or_else(default_python, |value| vec![(value, vec![])]);
    let mut missing = None;
    for (program, prefix) in candidates {
        match run_graph(root, &program, &prefix) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => missing = Some(error),
            result => return result,
        }
    }
    Err(missing
        .unwrap_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no Python interpreter found")))
}

pub(super) fn decode_release_contract_paths(
    root: &Path,
    success: bool,
    stdout: &[u8],
    stderr: &[u8],
) -> Result<Vec<PathBuf>, io::Error> {
    let values = decode_graph_values(success, stdout, stderr)?;
    let root = root.canonicalize()?;
    values
        .into_iter()
        .map(|value| canonical_path(&root, &value))
        .collect()
}

fn decode_graph_values(
    success: bool,
    stdout: &[u8],
    stderr: &[u8],
) -> Result<Vec<String>, io::Error> {
    if !success {
        return Err(io::Error::other(format!(
            "release contract source graph failed: {}",
            String::from_utf8_lossy(stderr).trim()
        )));
    }
    let values: Vec<String> = serde_json::from_slice(stdout).map_err(|error| {
        io::Error::other(format!(
            "invalid release contract source graph JSON: {error}"
        ))
    })?;
    validate_graph_values(&values)?;
    Ok(values)
}

fn validate_graph_values(values: &[String]) -> Result<(), io::Error> {
    if values.is_empty() {
        return Err(io::Error::other(
            "release contract source graph must not be empty",
        ));
    }
    let mut ordered = values.to_vec();
    ordered.sort();
    if ordered != values || ordered.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(io::Error::other(
            "release contract source graph paths must be unique and sorted",
        ));
    }
    Ok(())
}

fn run_graph(
    root: &Path,
    program: &OsStr,
    prefix: &[std::ffi::OsString],
) -> Result<Vec<PathBuf>, io::Error> {
    let output = Command::new(program)
        .args(prefix)
        .arg(root.join("scripts/release/release_contract_source_graph.py"))
        .arg("--root")
        .arg(root)
        .current_dir(root)
        .output()?;
    decode_release_contract_paths(
        root,
        output.status.success(),
        &output.stdout,
        &output.stderr,
    )
}

fn canonical_path(root: &Path, value: &str) -> Result<PathBuf, io::Error> {
    let path = Path::new(value);
    validate_contract_path(path, value)?;
    canonical_contract_path(root, path, value)
}

fn validate_contract_path(path: &Path, value: &str) -> Result<(), io::Error> {
    if value.is_empty()
        || value.contains('\\')
        || value.split('/').any(|part| matches!(part, "" | "." | ".."))
        || path.is_absolute()
        || path.components().any(|part| {
            matches!(
                part,
                Component::CurDir
                    | Component::ParentDir
                    | Component::RootDir
                    | Component::Prefix(_)
            )
        })
        || !path.starts_with(Path::new("scripts").join("release"))
        || !path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with("release_contract_"))
        || path.extension() != Some(OsStr::new("py"))
    {
        return Err(io::Error::other(format!(
            "invalid release contract source graph path: {value}"
        )));
    }
    Ok(())
}

fn canonical_contract_path(root: &Path, path: &Path, value: &str) -> Result<PathBuf, io::Error> {
    let canonical = root.join(path).canonicalize().map_err(|error| {
        io::Error::other(format!(
            "release contract source graph path is missing: {value}: {error}"
        ))
    })?;
    if !canonical.starts_with(root) || !canonical.is_file() {
        return Err(io::Error::other(format!(
            "release contract source graph path escapes repository: {value}"
        )));
    }
    Ok(canonical)
}

fn default_python() -> Vec<(std::ffi::OsString, Vec<std::ffi::OsString>)> {
    #[cfg(windows)]
    {
        vec![("python".into(), vec![]), ("py".into(), vec!["-3".into()])]
    }
    #[cfg(not(windows))]
    {
        vec![("python3".into(), vec![])]
    }
}
