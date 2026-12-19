use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};

type Interpreter = (OsString, Vec<OsString>);
type GraphCommand = fn(&Path, &OsStr, &[OsString]) -> io::Result<Vec<PathBuf>>;

pub(super) fn resolve(root: &Path, command: GraphCommand) -> io::Result<Vec<PathBuf>> {
    run_candidates(root, command, candidates(std::env::var_os("PYTHON")))
}

fn candidates(configured: Option<OsString>) -> Vec<Interpreter> {
    configured.map_or_else(default_python_commands, |python| vec![(python, vec![])])
}

fn run_candidates(
    root: &Path,
    command: GraphCommand,
    commands: Vec<Interpreter>,
) -> io::Result<Vec<PathBuf>> {
    let mut missing = io::Error::new(io::ErrorKind::NotFound, "no Python interpreter found");
    for (program, prefix) in commands {
        match command(root, &program, &prefix) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => missing = error,
            result => return result,
        }
    }
    Err(missing)
}

fn default_python_commands() -> Vec<Interpreter> {
    #[cfg(windows)]
    {
        vec![("python".into(), vec![]), ("py".into(), vec!["-3".into()])]
    }
    #[cfg(not(windows))]
    {
        vec![("python3".into(), vec![])]
    }
}

#[cfg(test)]
mod tests {
    use super::super::dod_graph_helper::run_graph_with;
    use super::{candidates, run_candidates};
    use std::io;

    #[test]
    fn explicit_interpreter_is_authoritative_even_when_missing() -> io::Result<()> {
        let directory = tempfile::tempdir()?;
        let absent = directory.path().join("absent-python").into_os_string();
        let commands = candidates(Some(absent.clone()));
        assert_eq!(commands, [(absent, vec![])]);
        let result = run_candidates(directory.path(), run_graph_with, commands);
        assert!(matches!(result, Err(error) if error.kind() == io::ErrorKind::NotFound));
        assert!(!candidates(None).is_empty());
        Ok(())
    }
}
