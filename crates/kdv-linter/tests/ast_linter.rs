use katana_ast_lint::Violation;
use katana_ast_lint::rules::{FileLengthOps, NestingDepthOps, SilentFallbackOps};
use katana_ast_lint::utils::{LinterFileOps, LinterParserOps};
use kdv_linter::{KdvLintError, KdvLinter, ViolationReport};
use std::path::{Path, PathBuf};

fn workspace_root() -> Result<PathBuf, KdvLintError> {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Some(crates_dir) = manifest_dir.parent() else {
        return Err(KdvLintError::WorkspaceRoot {
            path: manifest_dir.to_path_buf(),
        });
    };
    let Some(root) = crates_dir.parent() else {
        return Err(KdvLintError::WorkspaceRoot {
            path: crates_dir.to_path_buf(),
        });
    };
    Ok(root.to_path_buf())
}

#[test]
fn ast_linter_workspace_rules() -> Result<(), KdvLintError> {
    let root = workspace_root()?;
    let violations = KdvLinter::lint_workspace(&root)?;
    assert!(
        violations.is_empty(),
        "{}",
        ViolationReport::format(&violations)
    );
    Ok(())
}

struct WorkspaceChecks;

impl WorkspaceChecks {
    fn strict_rules(path: &Path, syntax: &syn::File) -> Vec<Violation> {
        let mut violations = FileLengthOps::lint(path, syntax);
        violations.extend(NestingDepthOps::lint(path, syntax));
        violations.extend(SilentFallbackOps::lint(path, syntax));
        violations
    }

    fn check(path: &Path) -> Vec<Violation> {
        match LinterParserOps::parse_file(path) {
            Ok(syntax) => Self::strict_rules(path, &syntax),
            Err(errors) => errors,
        }
    }
}

#[test]
fn kal_workspace_including_tools_examples_and_tests() -> Result<(), KdvLintError> {
    let root = workspace_root()?;
    let files = LinterFileOps::collect_rs_files(&root);
    for source in [
        "examples",
        "tools",
        "crates",
        "crates/katana-document-viewer/tests",
    ] {
        assert!(
            files.iter().any(|path| path.starts_with(root.join(source))),
            "missing {source}"
        );
    }
    let violations: Vec<_> = files
        .iter()
        .flat_map(|file| WorkspaceChecks::check(file))
        .collect();
    assert!(violations.is_empty(), "{violations:#?}");
    Ok(())
}

#[test]
fn kal_rejects_oversized_tests_nesting_and_discarded_errors() -> std::io::Result<()> {
    let dir = tempfile::tempdir()?;
    let tests = dir.path().join("tests");
    std::fs::create_dir(&tests)?;
    let path = tests.join("nested.rs");
    std::fs::write(&path, "\n".repeat(200))?;
    assert!(WorkspaceChecks::check(&path).is_empty());
    let source = "#[test] fn test() { if a { if b { if c { if d { fs::read(p).ok(); } } } } }";
    std::fs::write(&path, format!("{}{source}", "\n".repeat(200)))?;
    let errors = WorkspaceChecks::check(&path);
    assert!(errors.iter().any(|e| e.message.contains("200-line limit")));
    assert!(errors.iter().any(|e| e.message.contains("Nesting depth 4")));
    assert!(errors.iter().any(|e| e.message.contains("loses its error")));
    Ok(())
}
