"""CI PlantUML runtime contract regression cases."""
from __future__ import annotations

def ci_runtime_selftest_failures(api: dict[str, object]) -> list[str]:
    failures: list[str] = []
    valid_ci_runtime = """
env:
  JAVA_TOOL_OPTIONS: -Xss16m -Djava.awt.headless=true -Djdk.lang.processReaperUseDefaultStackSize=true
steps:
  - name: Install Graphviz (Ubuntu)
    run: |
      sudo apt-get install -y graphviz
      sudo ln -sf /usr/bin/dot /opt/local/bin/dot
      echo "GRAPHVIZ_DOT=/opt/local/bin/dot" >> "$GITHUB_ENV"
  - name: Install Graphviz (macOS)
    run: |
      brew install graphviz
      echo "GRAPHVIZ_DOT=/opt/local/bin/dot" >> "$GITHUB_ENV"
  - name: Install Graphviz (Windows)
    run: choco install graphviz --no-progress -y
  - name: Run tests
    run: |
      cargo test --workspace --locked --exclude kdv-storybook
      cargo test -p kdv-storybook --locked -- --test-threads=1 --skip katana_intro_text_keeps_readable_frame_band_heights --skip katana_language_link_underline_reaches_frame_pixels --skip direct_html_margin_left_fixture_reaches_frame_pixels --skip storybook_score_visual_ --skip storybook_sample_ --skip storybook_preview_crop_score_ --skip storybook_score_export_surface_excludes_overlay_controls --skip mouse_click_uses_external_scroll_for_scroll_independent_scene
      cargo test -p kdv-storybook --locked mouse_click_uses_external_scroll_for_scroll_independent_scene -- --test-threads=1
"""
    valid_preflight_runtime = """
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
  - name: Release check
    run: |
      xvfb-run -a just storybook-release-acceptance-artifacts
      xvfb-run -a just VERSION="${VERSION}" release-check
"""
    if api["plantuml_ci_runtime_errors"](valid_ci_runtime, valid_preflight_runtime):
        failures.append("PlantUML CI runtime scanner must allow complete workflow pins")
    shared_script = "sudo apt-get install -y fonts-noto-cjk graphviz imagemagick xvfb xclip"
    shared_ci_runtime = valid_ci_runtime.replace(
        "sudo apt-get install -y graphviz",
        ".github/scripts/install-linux-render-dependencies.sh",
    )
    shared_preflight_runtime = valid_preflight_runtime.replace(
        "sudo apt-get install -y graphviz imagemagick xvfb xclip",
        ".github/scripts/install-linux-render-dependencies.sh",
    )
    if api["plantuml_ci_runtime_errors"](
        shared_ci_runtime, shared_preflight_runtime, shared_script
    ):
        failures.append("PlantUML CI scanner must accept verified shared installer")
    if not api["plantuml_ci_runtime_errors"](
        shared_ci_runtime, shared_preflight_runtime, shared_script.replace("xclip", "")
    ):
        failures.append("PlantUML CI scanner must reject an incomplete shared installer")
    if not api["plantuml_ci_runtime_errors"](
        shared_ci_runtime.replace(
            ".github/scripts/install-linux-render-dependencies.sh",
            "# .github/scripts/install-linux-render-dependencies.sh",
        ),
        shared_preflight_runtime,
        shared_script,
    ):
        failures.append("PlantUML CI scanner must reject a commented installer")
    if not api["plantuml_ci_runtime_errors"](
        valid_ci_runtime.replace("-Xss16m ", ""), valid_preflight_runtime
    ):
        failures.append("PlantUML CI runtime scanner must reject missing JVM stack pin")
    if not api["plantuml_ci_runtime_errors"](
        valid_ci_runtime.replace(
            " -Djdk.lang.processReaperUseDefaultStackSize=true", ""
        ),
        valid_preflight_runtime,
    ):
        failures.append(
            "PlantUML CI runtime scanner must reject missing process reaper stack pin"
        )
    if not api["plantuml_ci_runtime_errors"](
        valid_ci_runtime, valid_preflight_runtime.replace("GRAPHVIZ_DOT", "GRAPHVIZDOT")
    ):
        failures.append("PlantUML CI runtime scanner must reject missing preflight Graphviz env")
    if not api["plantuml_ci_runtime_errors"](
        valid_ci_runtime,
        valid_preflight_runtime.replace("/usr/local/bin/magick", "/usr/local/bin/not-magick"),
    ):
        failures.append(
            "PlantUML CI runtime scanner must reject missing ImageMagick magick shim"
        )
    return failures
