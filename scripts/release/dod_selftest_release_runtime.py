"""Release workflow runtime and Just test-entrypoint cases."""
from __future__ import annotations

def release_runtime_selftest_failures(api: dict[str, object]) -> list[str]:
    failures: list[str] = []
    shared_script = "sudo apt-get install -y fonts-noto-cjk graphviz imagemagick xvfb xclip"
    valid_release_runtime = """
env:
  JAVA_TOOL_OPTIONS: -Xss16m -Djava.awt.headless=true -Djdk.lang.processReaperUseDefaultStackSize=true
steps:
  - name: Install acceptance artifact dependencies
    run: |
      sudo apt-get install -y graphviz imagemagick xvfb xclip
      sudo ln -sf /usr/bin/dot /opt/local/bin/dot
      if ! command -v magick >/dev/null 2>&1; then
        sudo tee /usr/local/bin/magick >/dev/null
        exec convert "$@"
      fi
      echo "GRAPHVIZ_DOT=/opt/local/bin/dot" >> "$GITHUB_ENV"
  - name: Release verify
    run: |
      xvfb-run -a just storybook-release-acceptance-artifacts
      xvfb-run -a just VERSION="${VERSION}" release-verify
"""
    if api["release_workflow_acceptance_runtime_errors"](valid_release_runtime):
        failures.append("Release workflow runtime scanner must allow complete artifact runtime")
    shared_release_runtime = valid_release_runtime.replace(
        "sudo apt-get install -y graphviz imagemagick xvfb xclip",
        ".github/scripts/install-linux-render-dependencies.sh",
    )
    if api["release_workflow_acceptance_runtime_errors"](shared_release_runtime, shared_script):
        failures.append("Release workflow scanner must accept verified shared installer")
    if not api["release_workflow_acceptance_runtime_errors"](
        shared_release_runtime, shared_script.replace("graphviz", "")
    ):
        failures.append("Release workflow scanner must reject an incomplete shared installer")
    if not api["release_workflow_acceptance_runtime_errors"](
        valid_release_runtime.replace("storybook-release-acceptance-artifacts", "storybook")
    ):
        failures.append("Release workflow runtime scanner must reject missing artifact generation")
    valid_just_test = """
test:
    {{CARGO}} test --workspace --all-targets --all-features --locked --exclude kdv-storybook
    {{CARGO}} test -p kdv-storybook --locked -- --test-threads=1 --skip katana_intro_text_keeps_readable_frame_band_heights --skip storybook_score_visual_ --skip mouse_click_uses_external_scroll_for_scroll_independent_scene
    {{CARGO}} test -p kdv-storybook --locked mouse_click_uses_external_scroll_for_scroll_independent_scene -- --test-threads=1
"""
    if api["release_test_entrypoint_isolation_errors"](valid_just_test):
        failures.append("release test entrypoint scanner must allow isolated kdv-storybook tests")
    stale_just_test = """
test:
    {{CARGO}} test --workspace --all-targets --all-features --locked
"""
    if not api["release_test_entrypoint_isolation_errors"](stale_just_test):
        failures.append(
            "release test entrypoint scanner must reject generic kdv-storybook workspace tests"
        )
    return failures
