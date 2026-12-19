use super::{LINUX_EMOJI_FONT_PIN_REQUIRED_SNIPPETS, LINUX_EMOJI_INSTALL_SCRIPT_REQUIRED_SNIPPETS};

pub(super) fn assert_release_publish_recipe(root: &std::path::Path, release_publish: &str) {
    assert!(
        release_publish.contains("release-check")
            && release_publish.contains("scripts/release/publish-crates.sh"),
        "release-publish must run release-check and use the checked publish script"
    );
    assert!(
        root.join("scripts/release/publish-crates.sh").is_file(),
        "release-publish script must exist"
    );
}
pub(super) fn assert_publish_script_requires_clean_token(publish_script: &str) {
    assert!(
        publish_script.contains("--token") && publish_script.contains("${CARGO_REGISTRY_TOKEN}"),
        "publish script must require explicit CARGO_REGISTRY_TOKEN"
    );
    assert!(
        publish_script.contains("require_clean_worktree")
            && publish_script.contains("git diff --quiet")
            && publish_script.contains("git diff --cached --quiet")
            && !publish_script.contains("--allow-dirty"),
        "real release publish must reject dirty worktrees instead of using --allow-dirty"
    );
}
pub(super) fn recipe_body<'a>(justfile: &'a str, recipe: &str) -> Result<&'a str, String> {
    let header = format!("{recipe}:");
    let start = justfile
        .starts_with(&header)
        .then_some(0)
        .or_else(|| {
            justfile
                .find(&format!("\n{header}"))
                .map(|offset| offset + 1)
        })
        .ok_or_else(|| format!("recipe `{recipe}` not found"))?;
    let tail = &justfile[start..];
    let end = tail
        .find("\n\n")
        .or_else(|| tail.find("\r\n\r\n"))
        .ok_or_else(|| format!("recipe `{recipe}` body not terminated"))?;
    Ok(&tail[..end])
}
pub(super) fn assert_contains_all(label: &str, haystack: &str, needles: &[&str]) {
    let haystack = normalize_newlines(haystack);
    for needle in needles {
        let needle = normalize_newlines(needle);
        assert!(
            haystack.contains(&needle),
            "{label} must include `{needle}`"
        );
    }
}
pub(super) fn assert_linux_runtime_requirements(
    label: &str,
    workflow: &str,
    runtime_snippets: &[&str],
) {
    assert_contains_all(label, workflow, runtime_snippets);
    assert_contains_all(
        &format!("{label} color emoji font pin"),
        workflow,
        LINUX_EMOJI_FONT_PIN_REQUIRED_SNIPPETS,
    );
}
pub(super) fn assert_linux_emoji_install_contract(
    root: &std::path::Path,
    ci: &str,
    preflight: &str,
    release: &str,
) -> Result<(), std::io::Error> {
    let install_script =
        std::fs::read_to_string(root.join(".github/scripts/install-linux-render-dependencies.sh"))?;
    assert_contains_all(
        "Linux render dependency installer",
        &install_script,
        LINUX_EMOJI_INSTALL_SCRIPT_REQUIRED_SNIPPETS,
    );
    assert!(!install_script.contains("apt-get install -y fonts-noto-color-emoji"));
    assert_ci_ubuntu_contract(ci);
    assert_release_ubuntu_contract("release preflight Ubuntu runner", preflight);
    assert_release_ubuntu_contract("Release Ubuntu runner", release);
    Ok(())
}
pub(super) fn assert_ci_ubuntu_contract(ci: &str) {
    assert_contains_all(
        "CI Ubuntu runner",
        ci,
        &[
            "os: [macos-latest, ubuntu-latest, windows-latest]",
            "ubuntu-24.04",
            "runs-on: ${{ matrix.os == 'ubuntu-latest' && 'ubuntu-24.04' || matrix.os }}",
            "Install cargo-llvm-cov\n        if: steps.docs_scope.outputs.docs_only != 'true' && (matrix.os == 'ubuntu-latest')",
            "Install Graphviz (Ubuntu)\n        if: steps.docs_scope.outputs.docs_only != 'true' && (matrix.os == 'ubuntu-latest')",
            "Run coverage\n        if: steps.docs_scope.outputs.docs_only != 'true' && (matrix.os == 'ubuntu-latest')",
        ],
    );
    assert!(!ci.contains("runs-on: ${{ matrix.os }}"));
}
pub(super) fn assert_release_ubuntu_contract(label: &str, workflow: &str) {
    assert_contains_all(
        label,
        workflow,
        &[
            "ubuntu-24.04",
            "run: |\n          .github/scripts/install-linux-render-dependencies.sh",
        ],
    );
}
pub(super) fn normalize_newlines(source: &str) -> String {
    source.replace("\r\n", "\n")
}
pub(super) fn workspace_root() -> Result<std::path::PathBuf, std::io::Error> {
    workspace_for(std::path::Path::new(env!("CARGO_MANIFEST_DIR")))
}

pub(super) fn workspace_for(
    manifest: &std::path::Path,
) -> Result<std::path::PathBuf, std::io::Error> {
    manifest
        .parent()
        .and_then(std::path::Path::parent)
        .map(std::path::Path::to_path_buf)
        .ok_or_else(|| std::io::Error::other("crate must live under workspace crates directory"))
}
