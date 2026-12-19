set shell := ["bash", "-uc"]

REPO_ROOT := justfile_directory()
RTK := env_var_or_default("RTK", `command -v rtk 2> /dev/null || true`)
RTK_CMD := if RTK == "" { "" } else { RTK + " " }
JOBS := env_var_or_default("JOBS", "2")
CARGO := env_var_or_default("CARGO", "scripts/maintenance/cargo-guard")
CARGO_EXTERNAL := env_var_or_default("CARGO", "cargo")
VERSION := env_var_or_default("VERSION", `awk -F '"' '/^version = / { print $2; exit }' Cargo.toml`)
VERSION_BARE := replace(VERSION, "v", "")
TAG := "v" + VERSION_BARE
COVERAGE_MIN_LINES := "100"
COVERAGE_MAX_UNCOVERED_LINES := "0"
COVERAGE_TOOLCHAIN := "1.97.1"
COVERAGE_TARGET_PACKAGES := "-p katana-document-viewer"
COVERAGE_IGNORE_FILENAME_REGEX := "(^|/)(tests?|examples)(/|$)|(^|/)[^/]*(test|tests)[^/]*\\.rs$|/crates/kdv-linter/"
VERIFICATION_STATE := "python3 scripts/coverage/verification_state.py --receipt tmp/verification-state.json"
RELEASE_REPO := env_var_or_default("RELEASE_REPO", "HiroyukiFuruno/katana-document-viewer")
KAL_VERSION := env_var_or_default("KAL_VERSION", "0.5.1")
KAL_ROOT := env_var_or_default("KAL_ROOT", REPO_ROOT + "/target/kal")
KAL := env_var_or_default("KAL", KAL_ROOT + "/bin/kal")
STORYBOOK_TARGET_DIR := env_var_or_default("STORYBOOK_TARGET_DIR", REPO_ROOT + "/target")
STORYBOOK_FRAMES := env_var_or_default("STORYBOOK_FRAMES", "0")
STORYBOOK_PROVENANCE_RECEIPT := env_var_or_default("STORYBOOK_PROVENANCE_RECEIPT", REPO_ROOT + "/target/acceptance/source-provenance.json")
STORYBOOK_ACCEPTANCE_TARGET_DIR := env_var_or_default("CARGO_TARGET_DIR", REPO_ROOT + "/target")
STORYBOOK_CAPTURE_BINARY := env_var_or_default("STORYBOOK_CAPTURE_BINARY", STORYBOOK_ACCEPTANCE_TARGET_DIR + "/release/kdv-storybook")
STORYBOOK_CAPTURE_TEST_BINARY_GLOB := env_var_or_default("STORYBOOK_CAPTURE_TEST_BINARY_GLOB", STORYBOOK_ACCEPTANCE_TARGET_DIR + "/debug/deps/kdv_storybook-*")
STORYBOOK_CAPTURE_TEST_BINARY_GLOB_CURRENT := env_var_or_default("STORYBOOK_CAPTURE_TEST_BINARY_GLOB_CURRENT", STORYBOOK_ACCEPTANCE_TARGET_DIR + "/debug/build/kdv-storybook/*/out/kdv_storybook-*")
STORYBOOK_PROVENANCE_BINARY_DIR := REPO_ROOT + "/target/acceptance/provenance-binaries"
STORYBOOK_PROVENANCE_BINARY := STORYBOOK_PROVENANCE_BINARY_DIR + "/kdv-storybook"
STORYBOOK_PROVENANCE_TEST_BINARY_GLOB := STORYBOOK_PROVENANCE_BINARY_DIR + "/kdv_storybook-*"
KDV_FMT_PACKAGES := "--package kdv-linter --package katana-document-viewer --package kdv-storybook"
# Release gates consume the exact crates.io artifact; legacy local KUC recipes remain opt-in.
KUC_ROOT := env_var_or_default("KUC_ROOT", replace(REPO_ROOT, "/katana-document-viewer", "/katana-ui-core"))

export RUSTFLAGS := env_var_or_default("RUSTFLAGS", "-D warnings")

default: help

# Show available tasks
help:
    @just --list --unsorted

import 'just/quality.just'
import 'just/storybook-smoke.just'
import 'just/storybook-contracts.just'
import 'just/storybook-interactions.just'
import 'just/storybook-score.just'
import 'just/release.just'
