use super::{
    heredoc_marker, parse_python_helper_directive, parse_required_array, parse_source_directive,
};
use std::path::Path;

#[test]
fn rejects_malformed_directives_and_required_entries() {
    assert_eq!(Ok(None), parse_python_helper_directive("echo helper"));
    assert!(parse_python_helper_directive("python3 \"$ROOT/scripts/release/").is_err());
    assert!(parse_python_helper_directive("python3 \"$ROOT/scripts/release/$HELPER.py\"").is_err());

    assert_eq!(Ok(None), parse_source_directive("echo source"));
    assert!(parse_source_directive("source ./child.sh").is_err());
    assert!(parse_source_directive("source \"$script_dir/child.sh").is_err());
    assert!(parse_source_directive("source \"$script_dir/$NAME.sh\"").is_err());
}

#[test]
fn invalid_required_lists_are_rejected() {
    let path = Path::new("fixture.sh");
    assert!(parse_required_array("required=(\n\"outside.png\"\n)\n", path).is_err());
    assert!(parse_required_array("required=(\ntarget/a.png\n", path).is_err());
    assert!(parse_required_array("required=(\n\"target/a.png\n)\n", path).is_err());
    assert!(parse_required_array("required=(\nsource.png\n)\n", path).is_err());
    assert!(parse_required_array("required=(\ntarget/a.png\ntarget/a.png\n)\n", path).is_err());
    assert!(parse_required_array("required=(\n\n)\n", path).is_err());
    assert!(
        parse_required_array(
            "required=(\ntarget/a.png\n)\nrequired=(\ntarget/b.png\n)\n",
            path
        )
        .is_err()
    );
}

#[test]
fn parses_heredoc_markers_and_literal_required_values() {
    assert_eq!(Some("PY"), heredoc_marker("python3 <<-\"PY\""));
    assert_eq!(Some("EOF"), heredoc_marker("cat <<'EOF'"));
    assert_eq!(None, heredoc_marker("plain line"));
    assert_eq!(
        Ok(Some(vec!["target/a.png".to_string()])),
        parse_required_array("required=(\ntarget/a.png\n)\n", Path::new("fixture.sh"))
    );
}
