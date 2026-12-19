"""CI and release runtime acceptance contracts."""
from __future__ import annotations

import re

try:
    from scripts.release.dod_config_core import *
except ModuleNotFoundError:
    from dod_config_core import *

def plantuml_ci_runtime_errors(
    ci_workflow: str, preflight_workflow: str, linux_script: str = ""
) -> list[str]:
    errors: list[str] = []
    requirements = (
        (
            "CI workflow",
            ci_workflow,
            (
                "JAVA_TOOL_OPTIONS",
                "-Xss16m",
                "-Djava.awt.headless=true",
                "-Djdk.lang.processReaperUseDefaultStackSize=true",
                "Install Graphviz (Ubuntu)",
                "apt-get install -y graphviz",
                "/opt/local/bin/dot",
                "GRAPHVIZ_DOT",
                "Install Graphviz (macOS)",
                "brew install graphviz",
                "Install Graphviz (Windows)",
                "choco install graphviz",
                "cargo test --workspace --locked --exclude kdv-storybook",
                "cargo test -p kdv-storybook --locked -- --test-threads=1 --skip katana_intro_text_keeps_readable_frame_band_heights",
                "--skip storybook_score_visual_",
                "--skip mouse_click_uses_external_scroll_for_scroll_independent_scene",
                "cargo test -p kdv-storybook --locked mouse_click_uses_external_scroll_for_scroll_independent_scene -- --test-threads=1",
            ),
        ),
        (
            "release preflight workflow",
            preflight_workflow,
            (
                "JAVA_TOOL_OPTIONS",
                "-Xss16m",
                "-Djava.awt.headless=true",
                "-Djdk.lang.processReaperUseDefaultStackSize=true",
                "apt-get install -y graphviz imagemagick xvfb xclip",
                "command -v magick",
                "/usr/local/bin/magick",
                "exec convert",
                "/opt/local/bin/dot",
                "GRAPHVIZ_DOT",
                "storybook-release-acceptance-artifacts",
                "release-check",
            ),
        ),
    )
    for label, text, tokens in requirements:
        missing = [
            token for token in tokens
            if token not in text and not shared_linux_install_satisfies(token, text, linux_script)
        ]
        if missing:
            errors.append(
                f"{label} missing PlantUML/Graphviz runtime pin(s): "
                + ", ".join(missing)
                + "."
            )
    return errors


def shared_linux_install_satisfies(token: str, workflow: str, script: str) -> bool:
    if not token.startswith("apt-get install -y graphviz"):
        return False
    installer = ".github/scripts/install-linux-render-dependencies.sh"
    if not any(line.strip() in {installer, f"run: {installer}"} for line in workflow.splitlines()):
        return False
    required = token.split()[3:]
    return any(
        line.split()[:4] == ["sudo", "apt-get", "install", "-y"]
        and all(package in line.split()[4:] for package in required)
        for line in script.splitlines()
    )


def release_workflow_acceptance_runtime_errors(
    release_workflow: str, linux_script: str = ""
) -> list[str]:
    required = (
        "JAVA_TOOL_OPTIONS",
        "-Xss16m",
        "-Djava.awt.headless=true",
        "-Djdk.lang.processReaperUseDefaultStackSize=true",
        "Install acceptance artifact dependencies",
        "apt-get install -y graphviz imagemagick xvfb xclip",
        "command -v magick",
        "/usr/local/bin/magick",
        "exec convert",
        "/opt/local/bin/dot",
        "GRAPHVIZ_DOT",
        "xvfb-run -a just storybook-release-acceptance-artifacts",
        "xvfb-run -a just VERSION=",
        "release-verify",
    )
    missing = [
        token for token in required
        if token not in release_workflow
        and not shared_linux_install_satisfies(token, release_workflow, linux_script)
    ]
    if not missing:
        return []
    return [
        "Release workflow must generate acceptance artifacts under xvfb before "
        "release-verify: missing " + ", ".join(missing) + "."
    ]


def release_test_entrypoint_isolation_errors(justfile: str) -> list[str]:
    errors: list[str] = []
    recipe = just_recipe_body(justfile, "test")
    if recipe is None:
        return ["Justfile test recipe is missing."]
    # 実行並列数の指定はテスト対象と隔離条件に影響しない。
    recipe = recipe.replace("test -j {{JOBS}} ", "test ")
    required = (
        "{{CARGO}} test --workspace --all-targets --all-features --locked --exclude kdv-storybook",
        "{{CARGO}} test -p kdv-storybook --locked -- --test-threads=1 --skip katana_intro_text_keeps_readable_frame_band_heights",
        "--skip storybook_score_visual_",
        "--skip mouse_click_uses_external_scroll_for_scroll_independent_scene",
        "{{CARGO}} test -p kdv-storybook --locked mouse_click_uses_external_scroll_for_scroll_independent_scene -- --test-threads=1",
    )
    missing = [token for token in required if token not in recipe]
    if missing:
        errors.append(
            "Justfile test recipe does not isolate platform-dependent kdv-storybook "
            "visual tests: missing " + ", ".join(missing) + "."
        )
    stale_lines = (
        "{{CARGO}} test --workspace --all-targets --all-features --locked",
        "cargo test --workspace --all-targets --all-features --locked",
    )
    for line in recipe.splitlines():
        if line.strip() in stale_lines:
            errors.append(
                "Justfile test recipe still runs kdv-storybook visual/html tests in "
                "the generic workspace test process."
            )
            break
    return errors


def just_recipe_body(justfile: str, recipe: str) -> str | None:
    header = f"{recipe}:"
    start = justfile.find(header)
    if start < 0:
        return None
    tail = justfile[start:]
    endings = [index for index in (tail.find("\n\n"), tail.find("\r\n\r\n")) if index >= 0]
    if not endings:
        return tail
    return tail[: min(endings)]
