use super::{foreground_smoke_blocked, github_hosted_actions};

#[test]
fn only_github_hosted_actions_are_exempt() {
    assert!(github_hosted_actions(Some("true"), Some("github-hosted")));
    assert!(!github_hosted_actions(Some("true"), Some("self-hosted")));
    assert!(!github_hosted_actions(Some("true"), None));
    assert!(!github_hosted_actions(None, Some("github-hosted")));
}

#[test]
fn local_macos_screenshot_smokes_are_blocked_before_window_creation() {
    let smoke = vec!["--window-hover-screenshot-smoke".to_owned()];
    assert!(foreground_smoke_blocked(&smoke, true, false));
    assert!(!foreground_smoke_blocked(&smoke, false, false));
    assert!(!foreground_smoke_blocked(&smoke, true, true));
    assert!(!foreground_smoke_blocked(
        &["--frames".to_owned(), "1".to_owned()],
        true,
        false
    ));
}
