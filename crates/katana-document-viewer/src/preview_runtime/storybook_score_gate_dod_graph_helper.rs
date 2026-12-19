use std::{
    ffi::OsStr,
    io,
    path::{Component, Path, PathBuf},
    process::Command,
};

pub(super) fn canonical_dod_source_paths(root: &Path) -> Result<Vec<PathBuf>, io::Error> {
    let configured = std::env::var_os("PYTHON");
    let candidates =
        configured.map_or_else(default_python_commands, |python| vec![(python, vec![])]);
    let mut missing = None;
    for (program, prefix) in candidates {
        match run_graph_with(root, &program, &prefix) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => missing = Some(error),
            result => return result,
        }
    }
    Err(missing
        .unwrap_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no Python interpreter found")))
}

pub(super) fn run_graph_with(
    root: &Path,
    program: &OsStr,
    prefix: &[std::ffi::OsString],
) -> Result<Vec<PathBuf>, io::Error> {
    let output = Command::new(program)
        .args(prefix)
        .arg(root.join("scripts/release/dod_source_graph.py"))
        .arg("--root")
        .arg(root)
        .current_dir(root)
        .output()?;
    decode_graph_output(
        root,
        output.status.success(),
        &output.stdout,
        &output.stderr,
    )
}

pub(super) fn decode_graph_output(
    root: &Path,
    success: bool,
    stdout: &[u8],
    stderr: &[u8],
) -> Result<Vec<PathBuf>, io::Error> {
    if !success {
        return Err(io::Error::other(format!(
            "DoD source graph helper failed: {}",
            String::from_utf8_lossy(stderr).trim()
        )));
    }
    let values: Vec<String> = serde_json::from_slice(stdout)
        .map_err(|error| io::Error::other(format!("invalid DoD source graph JSON: {error}")))?;
    if values.is_empty() {
        return Err(io::Error::other("DoD source graph must not be empty"));
    }
    let mut ordered = values.clone();
    ordered.sort();
    if ordered != values || ordered.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(io::Error::other(
            "DoD source graph paths must be unique and sorted",
        ));
    }
    let root = root.canonicalize()?;
    values
        .into_iter()
        .map(|value| canonical_path(&root, &value))
        .collect()
}

fn canonical_path(root: &Path, value: &str) -> Result<PathBuf, io::Error> {
    let relative = Path::new(value);
    if invalid_source_path(value, relative) {
        return Err(io::Error::other(format!(
            "invalid DoD source graph path: {value}"
        )));
    }
    let path = root.join(relative).canonicalize().map_err(|error| {
        io::Error::other(format!(
            "DoD source graph path is missing: {value}: {error}"
        ))
    })?;
    if !path.starts_with(root) || !path.is_file() {
        return Err(io::Error::other(format!(
            "DoD source graph path escapes repository: {value}"
        )));
    }
    Ok(path)
}

fn default_python_commands() -> Vec<(std::ffi::OsString, Vec<std::ffi::OsString>)> {
    #[cfg(windows)]
    {
        vec![("python".into(), vec![]), ("py".into(), vec!["-3".into()])]
    }
    #[cfg(not(windows))]
    {
        vec![("python3".into(), vec![])]
    }
}

fn invalid_source_path(value: &str, relative: &Path) -> bool {
    value.is_empty()
        || value.contains('\\')
        || value.split('/').any(|part| matches!(part, "" | "." | ".."))
        || relative.is_absolute()
        || relative.components().any(|part| {
            matches!(
                part,
                Component::CurDir
                    | Component::ParentDir
                    | Component::RootDir
                    | Component::Prefix(_)
            )
        })
        || !relative.starts_with(Path::new("scripts").join("release"))
        || !relative
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with("dod_"))
        || relative.extension() != Some(OsStr::new("py"))
}
