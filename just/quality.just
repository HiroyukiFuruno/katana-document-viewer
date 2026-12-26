fmt:
    {{CARGO}} fmt {{KDV_FMT_PACKAGES}}

fmt-check:
    {{CARGO}} fmt {{KDV_FMT_PACKAGES}} -- --check

file-length-check:
    python3 -m unittest discover -s scripts/maintenance -p 'test_file_length_guard*.py'
    python3 scripts/maintenance/file_length_guard.py . --scope changed --base-ref origin/master
    python3 scripts/maintenance/file_length_guard.py . --scope full

[script('python3', 'scripts/maintenance/verification_recipes.py', 'script', 'lint')]
lint: file-length-check
    {{CARGO}} clippy -j {{JOBS}} --workspace --all-targets --all-features --locked -- -D warnings -D clippy::unwrap_used -D clippy::expect_used -D clippy::todo -D clippy::unimplemented -D clippy::dbg_macro -D clippy::panic -D clippy::wildcard_imports

[script('python3', 'scripts/maintenance/verification_recipes.py', 'script', 'ast-lint')]
ast-lint:
    {{CARGO}} test -p kdv-linter --test ast_linter --locked

kdv-lint: ast-lint

[script('python3', 'scripts/maintenance/verification_recipes.py', 'script', 'test')]
test:
    # Rust と Python 間の画像生成契約を、時間のかかる描画検査より先に確認する。
    python3 -B -m unittest scripts.feasibility.test_current_preview_crop.CurrentPreviewCropCliTests.test_storybook_can_create_native_fixture_via_public_entrypoint
    {{CARGO}} test -j {{JOBS}} --workspace --all-targets --all-features --locked --exclude kdv-storybook
    # 専用の公開ランナーでのみ、実行を終えた統合テスト群を依存と受入証跡から分けて回収する。
    if [[ "${GITHUB_ACTIONS:-}" == true && "${RUNNER_ENVIRONMENT:-}" == github-hosted && ( "${GITHUB_WORKFLOW:-}" == release-preflight || "${GITHUB_WORKFLOW:-}" == Release ) ]]; then {{CARGO}} clean --profile dev -p katana-document-viewer --locked; fi
    {{CARGO}} test -j {{JOBS}} -p kdv-storybook --locked -- --test-threads=1 --skip katana_intro_text_keeps_readable_frame_band_heights --skip katana_language_link_underline_reaches_frame_pixels --skip direct_html_margin_left_fixture_reaches_frame_pixels --skip storybook_score_visual_ --skip storybook_sample_ --skip storybook_preview_crop_score_ --skip storybook_score_export_surface_excludes_overlay_controls --skip mouse_click_uses_external_scroll_for_scroll_independent_scene
    {{CARGO}} test -j {{JOBS}} -p kdv-storybook --locked mouse_click_uses_external_scroll_for_scroll_independent_scene -- --test-threads=1

# 部分再開でも既存RUSTFLAGSとジョブ数を継承し、別fingerprintの不要buildを防ぐ。
[script('python3', 'scripts/maintenance/verification_recipes.py', 'script', 'workspace-test')]
workspace-test:
    {{CARGO}} test -j {{JOBS}} --workspace --all-targets --all-features --locked --exclude kdv-storybook

# Backward-compatible test entrypoint
unit-test: test

# 復元済みV8 link artifactを残さないため、coverage専用targetだけを全体刷新する。
coverage-admission:
    {{VERIFICATION_STATE}} admit --coverage-start

coverage-v8-refresh: coverage-admission
    RUSTUP_TOOLCHAIN={{COVERAGE_TOOLCHAIN}} {{CARGO}} clean --target-dir target/llvm-cov-target

# Run coverage as a required full-check gate
coverage:
    {{VERIFICATION_STATE}} run --stage coverage-preflight
    {{VERIFICATION_STATE}} run --stage coverage

coverage-preflight: fmt-check release-contract-source-check
    rustup run {{COVERAGE_TOOLCHAIN}} rustc --version
    rustup component list --toolchain {{COVERAGE_TOOLCHAIN}} --installed | grep -q '^llvm-tools'
    python3 -m unittest discover -s scripts/coverage -p 'test_*.py'

_coverage: coverage-v8-refresh
    RUSTUP_TOOLCHAIN={{COVERAGE_TOOLCHAIN}} DEBUG=true {{CARGO}} llvm-cov {{COVERAGE_TARGET_PACKAGES}} --all-targets --all-features --locked --ignore-filename-regex '{{COVERAGE_IGNORE_FILENAME_REGEX}}' --summary-only --show-missing-lines --fail-under-functions 100 --fail-under-lines {{COVERAGE_MIN_LINES}} --fail-uncovered-functions 0 --fail-uncovered-lines {{COVERAGE_MAX_UNCOVERED_LINES}}

# Show missing coverage lines without relaxing the coverage gate
coverage-missing: coverage

# Diagnose a production file with matching tests; this is not the full gate.
coverage-focus source test_filter:
    {{VERIFICATION_STATE}} run --stage coverage-preflight
    {{VERIFICATION_STATE}} focus -- --package katana-document-viewer --lib --source {{quote(source)}} --test-filter {{quote(test_filter)}}

# 関連するファイルを一度で計測し、未到達の行と関数はファイルごとに判定する。
[positional-arguments]
coverage-focus-group +selections:
    {{VERIFICATION_STATE}} run --stage coverage-preflight
    RUSTUP_TOOLCHAIN={{COVERAGE_TOOLCHAIN}} DEBUG=true {{VERIFICATION_STATE}} focus -- --package katana-document-viewer --lib "$@"

# Run the local quality gate
[script('python3', 'scripts/maintenance/verification_recipes.py', 'script', 'check')]
check:
    {{VERIFICATION_STATE}} run --stage check

# 個別に選んだ検査をひとつの一時出力先で実行する。
verify-local recipes="test v8-runtime-check":
    python3 scripts/maintenance/verification_recipes.py batch {{quote(JOBS)}} {{quote(recipes)}}

_check: release-contract-source-check fmt-check ast-lint build-cache-script-test lint storybook-entrypoint-check document-surface-boundary-check test release-target-script-test multi-format-scorecard-script-test multi-format-scorecard-check data-descriptor-fixture-check office-profiling-stage-check office-performance-harness-check office-fidelity-harness-check office2pdf-upstream-monitor-check v8-runtime-check check-subagent-harness current-preview-crop-verifier-test
    @echo "checks passed"

build-cache-script-test:
    python3 -m unittest discover -v -s scripts/maintenance/tests -p 'test_rust_verify*.py'
    python3 -m unittest discover -s scripts/maintenance/tests -p 'test_build_cache_simple.py'
    python3 -m unittest discover -s scripts/maintenance/tests -p 'test_screenshot_failure_propagation.py'
    python3 -m unittest discover -v -s scripts/maintenance/tests -p 'test_scoped_cargo.py'
    python3 -m unittest discover -v -s scripts/maintenance/tests -p 'test_registry_cache.py'
    python3 -m unittest discover -v -s scripts/maintenance/tests -p 'test_storybook_score_preflight.py'

# ビルドと実行が同じ target を使い、検査結果だけを外部に残す。
scoped-lint-test receipt:
    python3 scripts/maintenance/rust-verify.py --jobs {{JOBS}} --receipt {{quote(receipt)}} lint-test

_lint-test:
    {{CARGO}} test -j {{JOBS}} -p kdv-linter --test ast_linter --locked --no-run
    {{CARGO}} test -j {{JOBS}} -p kdv-linter --test ast_linter --locked

# 生成物を保持しない単発の workspace check。計測結果は指定先に残す。
scoped-check receipt:
    python3 scripts/maintenance/scoped-cargo.py --receipt {{quote(receipt)}} -- check --workspace --all-targets --all-features --locked

current-preview-crop-verifier-test:
    python3 -B scripts/feasibility/verify-current-preview-crop.py --self-test
    python3 -m unittest discover -s scripts/feasibility -p test_verify_katana_reference_inputs.py

katana-reference-input-check source krr-version fixture-sha:
    python3 scripts/feasibility/verify_katana_reference_inputs.py --source-root {{quote(source)}} --krr-version {{quote(krr-version)}} --fixture-sha256 {{quote(fixture-sha)}}

# 四つの外部artifact入力はKDV_CURRENT_CROP_*環境変数で明示し、既存referenceを代入しない。
current-preview-crop-score-check:
    {{CARGO}} test -j {{JOBS}} --release --target-dir {{STORYBOOK_TARGET_DIR}} -p kdv-storybook --locked frame::test_modules::score_preview_crop_tests::storybook_current_katana_diagrams_crop_visual_score -- --exact --ignored --nocapture --test-threads=1

# Typographyはsample.mdへ明示的に結合し、Diagramsの宣言を取り違えて採点しない。
current-preview-crop-sample-score-check:
    {{CARGO}} test -j {{JOBS}} --release --target-dir {{STORYBOOK_TARGET_DIR}} -p kdv-storybook --locked frame::test_modules::score_preview_crop_tests::storybook_current_katana_sample_crop_visual_score -- --exact --ignored --nocapture --test-threads=1

# Run release-line mapping tests without contacting external services.
release-target-script-test:
    python3 scripts/release/verify-openspec-release-target.py --self-test
    python3 -m unittest scripts.release.test_collect_sidebar_diagnostics scripts.release.test_sidebar_output_freshness scripts.release.test_sidebar_attempt_evidence

# Verify the fixed multi-format score rubric and recorded candidate evidence.
multi-format-scorecard-script-test:
    python3 scripts/feasibility/verify-multi-format-scorecard.py --self-test

multi-format-scorecard-check:
    python3 scripts/feasibility/verify-multi-format-scorecard.py

data-descriptor-fixture-check:
    python3 scripts/feasibility/verify-data-descriptor-docx.py

office-profiling-stage-check:
    python3 scripts/feasibility/verify-office-profiling-stages.py --self-test
    python3 scripts/feasibility/verify-office-profiling-stages.py

office-performance-harness-check:
    python3 -m unittest discover -s scripts/feasibility -p test_measure_docx_first_frame.py
    python3 scripts/feasibility/measure-office-first-frame.py --self-test

office-fidelity-harness-check:
    python3 scripts/feasibility/measure-office-fidelity.py --self-test
    python3 scripts/feasibility/measure-office-fidelity.py --verify-record openspec/changes/post-v0-5-5-document-fidelity-regressions/evidence/fidelity-baseline.json

office2pdf-upstream-monitor-check:
    python3 scripts/release/monitor-office2pdf-upstream.py --self-test
    python3 scripts/release/verify-office2pdf-monitor-contract.py --self-test
    python3 scripts/release/verify-office2pdf-monitor-contract.py

v8-runtime-check:
    python3 scripts/release/verify-v8-runtime-singleton.py --self-test
    python3 scripts/release/verify-v8-runtime-singleton.py

# Verify subagent / Spark delegation evidence is explicitly recorded
check-subagent-harness:
    bash scripts/check-subagent-spark-harness-tests.sh
    bash scripts/check-subagent-spark-harness-edge-tests.sh
    bash scripts/check-subagent-spark-harness-policy-tests.sh
    bash scripts/check-subagent-spark-harness-change-tests.sh
    bash scripts/check-subagent-spark-harness-verify-tests.sh
    bash scripts/check-subagent-spark-harness-coverage-tests.sh
    bash scripts/check-subagent-spark-harness-ci-tests.sh
    bash scripts/check-subagent-spark-harness-diff-tests.sh
    bash scripts/check-subagent-spark-harness-justfile-tests.sh
    bash scripts/check-subagent-spark-harness.sh

# Ensure KDV/KUC preview entrypoints stay vendor-runtime independent
[script('python3', 'scripts/maintenance/verification_recipes.py', 'script', 'document-surface-boundary-check')]
document-surface-boundary-check:
    python3 -m unittest discover -s scripts -p test_kuc_consumer_graph.py
    CARGO="{{CARGO}}" {{RTK_CMD}}bash scripts/document-surface-boundary-check.sh
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked no_reintroduced_manual_storybook_action_contracts -- --test-threads=1
