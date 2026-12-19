use super::{AcceptanceSources, read_bundle, visit_shell_reference};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

#[test]
fn invalid_roots_and_non_text_scripts_report_the_right_stage()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let invalid = dir.path().join("absent/entry.sh");
    let missing = AcceptanceSources::resolve_script_sources(&invalid, false);
    assert!(matches!(missing, Err(e) if e.contains("cannot resolve repository root")));
    let script = dir.path().join("entry.sh");
    fs::write(&script, [0xff])?;
    let unreadable = AcceptanceSources::resolve_script_sources(&script, false);
    assert!(matches!(unreadable, Err(e) if e.contains("cannot read acceptance source")));
    fs::write(&script, "true\n")?;
    let graph = AcceptanceSources::resolve_script_sources(&script, false)?;
    fs::remove_file(script)?;
    assert!(matches!(read_bundle(graph), Err(e) if e.contains("cannot read resolved source")));
    Ok(())
}

#[test]
fn source_directives_need_a_parent_directory() {
    let empty = Path::new("");
    let entry = AcceptanceSources::resolve_script_sources(empty, false);
    assert!(matches!(entry, Err(e) if e.contains("no parent directory")));
    let source = visit_shell_reference(
        "source \"$script_dir/child.sh\"",
        empty,
        empty,
        &mut Vec::new(),
        &mut BTreeSet::new(),
        &mut None,
    );
    assert!(matches!(source, Err(e) if e.contains("source has no parent")));
}
