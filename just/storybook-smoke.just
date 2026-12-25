# Open the vendor-free KUC preview Storybook window
storybook:
    {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --interactive --frames {{STORYBOOK_FRAMES}}

# Smoke-test the Storybook renderer without opening an interactive window
storybook-window-smoke:
    {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --smoke --frames 2

# Smoke-test selectable Storybook text reaches the OS clipboard.
storybook-clipboard-smoke:
    old_clip=$(bash scripts/clipboard-read.sh 2>/dev/null || true); restore_clipboard() { printf "%s" "$old_clip" | bash scripts/clipboard-write.sh; }; trap restore_clipboard EXIT; {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --clipboard-smoke && payload=$(bash scripts/clipboard-read.sh) && case "$payload" in *"KDV settings"*"Hover highlight"*"katana/sample.md"*"KatanA Rendering"*"Regression"*"Test"*) printf "clipboard-smoke: ok bytes=%s\n" "${#payload}" ;; *) printf "clipboard-smoke: missing expected text\n" >&2; exit 1 ;; esac

# Smoke-test selectable Storybook text reaches the OS clipboard through the keyboard copy path.
storybook-clipboard-keyboard-smoke:
    old_clip=$(bash scripts/clipboard-read.sh 2>/dev/null || true); restore_clipboard() { printf "%s" "$old_clip" | bash scripts/clipboard-write.sh; }; trap restore_clipboard EXIT; {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --clipboard-keyboard-smoke && payload=$(bash scripts/clipboard-read.sh) && case "$payload" in *"KDV settings"*"Hover highlight"*"katana/sample.md"*"KatanA Rendering"*"Regression"*"Test"*) printf "clipboard-keyboard-smoke: ok bytes=%s\n" "${#payload}" ;; *) printf "clipboard-keyboard-smoke: missing expected text\n" >&2; exit 1 ;; esac

storybook-clipboard-drag-smoke:
    old_clip=$(bash scripts/clipboard-read.sh 2>/dev/null || true); restore_clipboard() { printf "%s" "$old_clip" | bash scripts/clipboard-write.sh; }; trap restore_clipboard EXIT; {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --clipboard-drag-smoke && payload=$(bash scripts/clipboard-read.sh) && case "$payload" in *"KDV settings"*"Hover highlight"*"katana/sample.md"*"KatanA Rendering"*"Regression"*"Test"*) printf "clipboard-drag-smoke: ok bytes=%s\n" "${#payload}" ;; *) printf "clipboard-drag-smoke: missing expected text\n" >&2; exit 1 ;; esac

storybook-selection-screenshot-smoke:
    {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --selection-screenshot-smoke --screenshot-output target/kdv-storybook-selection-smoke.png && test -s target/kdv-storybook-selection-smoke.png

storybook-window-selection-screenshot-smoke:
    old_clip=$(bash scripts/clipboard-read.sh 2>/dev/null || true); restore_clipboard() { printf "%s" "$old_clip" | bash scripts/clipboard-write.sh; }; trap restore_clipboard EXIT; {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --window-selection-screenshot-smoke --screenshot-output target/kdv-storybook-window-selection-smoke.png && test -s target/kdv-storybook-window-selection-smoke.png

storybook-window-hover-screenshot-smoke:
    {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --window-hover-screenshot-smoke --screenshot-output target/kdv-storybook-window-hover-smoke.png && test -s target/kdv-storybook-window-hover-smoke.png && test -s target/kdv-storybook-window-hover-smoke-hover.png

storybook-window-hover-wide-screenshot-smoke:
    {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --window-hover-screenshot-smoke --width 2048 --height 1291 --screenshot-output target/kdv-storybook-window-hover-wide-smoke.png && test -s target/kdv-storybook-window-hover-wide-smoke.png && test -s target/kdv-storybook-window-hover-wide-smoke-hover.png

storybook-window-footnote-screenshot-smoke:
    if [ -n "${KDV_FOOTNOTE_FILE_TRACE:-}" ]; then set -- strace -f -ttt -yy -s 512 -e trace=%file -o "$KDV_FOOTNOTE_FILE_TRACE"; else set --; fi; "$@" {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --window-footnote-screenshot-smoke --screenshot-output target/kdv-storybook-window-footnote-smoke.png; status=$?; printf 'footnote capture exit=%s\n' "$status"; for path in target/kdv-storybook-window-footnote-smoke.png target/kdv-storybook-window-footnote-smoke-reference.png target/kdv-storybook-window-footnote-smoke-definition.png; do if test -s "$path"; then ls -ld "$path"; else printf 'footnote image missing or empty: %s\n' "$path" >&2; ls -ld "$path" >&2 || :; if [ "$status" -eq 0 ]; then status=1; fi; fi; done; exit "$status"

storybook-window-table-screenshot-smoke:
    {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --window-table-screenshot-smoke --screenshot-output target/kdv-storybook-window-table-smoke.png && test -s target/kdv-storybook-window-table-smoke.png

storybook-window-code-copy-screenshot-smoke:
    old_clip=$(bash scripts/clipboard-read.sh 2>/dev/null || true); restore_clipboard() { printf "%s" "$old_clip" | bash scripts/clipboard-write.sh; }; trap restore_clipboard EXIT; {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --window-code-copy-screenshot-smoke --screenshot-output target/kdv-storybook-window-code-copy-smoke.png && test -s target/kdv-storybook-window-code-copy-smoke.png && test -s target/kdv-storybook-window-code-copy-smoke-hover.png && test -s target/kdv-storybook-window-code-copy-smoke-copied.png && payload=$(bash scripts/clipboard-read.sh) && case "$payload" in *"fn main"*) printf "window-code-copy-screenshot-smoke: ok bytes=%s\n" "${#payload}" ;; *) printf "window-code-copy-screenshot-smoke: missing expected code payload\n" >&2; exit 1 ;; esac

storybook-selection-contract-check-core:
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_window_visible_text_runs_are_individually_selectable_and_copyable -- --test-threads=1

storybook-slideshow-screenshot-smoke:
    {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --slideshow-screenshot-smoke --screenshot-output target/kdv-storybook-slideshow-smoke.png && test -s target/kdv-storybook-slideshow-smoke.png && test -s target/kdv-storybook-slideshow-smoke-mode.png && test -s target/kdv-storybook-slideshow-smoke-next.png && test -s target/kdv-storybook-slideshow-smoke-previous.png && test -s target/kdv-storybook-slideshow-smoke-close.png

storybook-window-slideshow-screenshot-smoke:
    {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --window-slideshow-screenshot-smoke --screenshot-output target/kdv-storybook-window-slideshow-smoke.png && test -s target/kdv-storybook-window-slideshow-smoke.png && test -s target/kdv-storybook-window-slideshow-smoke-mode.png && test -s target/kdv-storybook-window-slideshow-smoke-next.png && test -s target/kdv-storybook-window-slideshow-smoke-previous.png && test -s target/kdv-storybook-window-slideshow-smoke-close.png

storybook-window-sidebar-screenshot-smoke:
    {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --window-sidebar-screenshot-smoke --screenshot-output target/kdv-storybook-window-sidebar-smoke.png
    test -s target/kdv-storybook-window-sidebar-smoke.png
    test -s target/kdv-storybook-window-sidebar-smoke-file-hover.png
    test -s target/kdv-storybook-window-sidebar-smoke-file-click.png
    test -s target/kdv-storybook-window-sidebar-smoke-settings-hover.png
    test -s target/kdv-storybook-window-sidebar-smoke-settings-click.png

storybook-window-sidebar-narrow-screenshot-smoke:
    {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --window-sidebar-screenshot-smoke --width 816 --height 518 --screenshot-output target/kdv-storybook-window-sidebar-narrow-smoke.png
    test -s target/kdv-storybook-window-sidebar-narrow-smoke.png
    test -s target/kdv-storybook-window-sidebar-narrow-smoke-file-hover.png
    test -s target/kdv-storybook-window-sidebar-narrow-smoke-file-click.png
    test -s target/kdv-storybook-window-sidebar-narrow-smoke-settings-hover.png
    test -s target/kdv-storybook-window-sidebar-narrow-smoke-settings-click.png

storybook-window-sidebar-large-screenshot-smoke:
    #!/usr/bin/env bash
    set -euo pipefail
    binary="${KDV_SIDEBAR_BINARY:-${CARGO_TARGET_DIR:-target}/release/kdv-storybook}"
    trace="${KDV_SIDEBAR_FILE_TRACE:-target/kdv-storybook-window-sidebar-large-smoke.trace}"
    trace_args=()
    if [[ -n "${KDV_SIDEBAR_FILE_TRACE:-}" ]]; then
        trace_args+=(--trace-enabled)
    fi
    diagnostic="${KDV_SIDEBAR_DIAGNOSTIC:-target/kdv-storybook-window-sidebar-large-smoke-diagnostic.json}"
    receipt="{{STORYBOOK_PROVENANCE_RECEIPT}}"
    output="target/kdv-storybook-window-sidebar-large-smoke.png"
    output_paths=(
        "$output"
        "${output%.png}-file-hover.png"
        "${output%.png}-file-click.png"
        "${output%.png}-settings-hover.png"
        "${output%.png}-settings-click.png"
    )
    output_args=()
    for output_path in "${output_paths[@]}"; do
        output_args+=(--output-path "$output_path")
    done
    collect_sidebar_diagnostics() {
        python3 scripts/release/collect_sidebar_diagnostics.py \
            --diagnostic "$diagnostic" \
            --phase "$1" \
            --exit-status "$2" \
            --binary "$binary" \
            --cargo-lock Cargo.lock \
            --trace "$trace" \
            "${trace_args[@]}" \
            --receipt "$receipt" \
            "${output_args[@]}"
    }
    capture_status=0
    finish_sidebar_diagnostics() {
        capture_status=$?
        if ! collect_sidebar_diagnostics exit "$capture_status"; then
            if [[ "$capture_status" == 0 ]]; then
                capture_status=1
            fi
        fi
        exit "$capture_status"
    }
    trap finish_sidebar_diagnostics EXIT
    collect_sidebar_diagnostics preflight 0
    if [[ -n "${KDV_SIDEBAR_FILE_TRACE:-}" ]]; then
        host="$(rustc -vV | sed -n 's/^host: //p' | tr '[:lower:]-' '[:upper:]_')"
        export "CARGO_TARGET_${host}_RUNNER=strace -f -ttt -yy -s 512 -e trace=%file -o $KDV_SIDEBAR_FILE_TRACE"
    fi
    # 失敗時の発生元だけを追跡し、通常検査や性能計測には影響させない。
    DEBUG=true {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --window-sidebar-screenshot-smoke --width 2048 --height 1496 --screenshot-output "$output"
    test -s target/kdv-storybook-window-sidebar-large-smoke.png
    test -s target/kdv-storybook-window-sidebar-large-smoke-file-hover.png
    test -s target/kdv-storybook-window-sidebar-large-smoke-file-click.png
    test -s target/kdv-storybook-window-sidebar-large-smoke-settings-hover.png
    test -s target/kdv-storybook-window-sidebar-large-smoke-settings-click.png
    # 本番の撮影成功後に限り、同じ仮想画面と別の一時出力で失敗経路も検証する。
    if [[ "${GITHUB_WORKFLOW:-}" == release-preflight && "${RUNNER_ENVIRONMENT:-}" == github-hosted ]]; then
        python3 scripts/release/sidebar_enoent_regression.py "$binary"
    fi

storybook-window-diagram-screenshot-smoke:
    {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --window-diagram-screenshot-smoke --screenshot-output target/kdv-storybook-window-diagram-smoke.png && test -s target/kdv-storybook-window-diagram-smoke.png && test -s target/kdv-storybook-window-diagram-smoke-hover-zoom-in.png && test -s target/kdv-storybook-window-diagram-smoke-zoom-in.png && test -s target/kdv-storybook-window-diagram-smoke-hover-pan-right.png && test -s target/kdv-storybook-window-diagram-smoke-pan-right.png && test -s target/kdv-storybook-window-diagram-smoke-hover-pan-down.png && test -s target/kdv-storybook-window-diagram-smoke-pan-down.png && test -s target/kdv-storybook-window-diagram-smoke-hover-reset-view.png && test -s target/kdv-storybook-window-diagram-smoke-reset-view.png && test -s target/kdv-storybook-window-diagram-smoke-hover-pan-left.png && test -s target/kdv-storybook-window-diagram-smoke-pan-left.png && test -s target/kdv-storybook-window-diagram-smoke-hover-pan-up.png && test -s target/kdv-storybook-window-diagram-smoke-pan-up.png && test -s target/kdv-storybook-window-diagram-smoke-hover-zoom-out.png && test -s target/kdv-storybook-window-diagram-smoke-zoom-out.png && test -s target/kdv-storybook-window-diagram-smoke-hover-trackpad-help.png && test -s target/kdv-storybook-window-diagram-smoke-trackpad-help.png && test -s target/kdv-storybook-window-diagram-smoke-hover-fullscreen.png && test -s target/kdv-storybook-window-diagram-smoke-fullscreen.png

storybook-window-drawio-diagram-screenshot-smoke:
    {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --window-diagram-screenshot-smoke --diagram-smoke-fixture katana/drawio/basic/03-basic-flow.drawio --screenshot-output target/kdv-storybook-window-drawio-diagram-smoke.png && test -s target/kdv-storybook-window-drawio-diagram-smoke.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-hover-zoom-in.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-zoom-in.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-hover-pan-right.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-pan-right.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-hover-pan-down.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-pan-down.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-hover-reset-view.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-reset-view.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-hover-pan-left.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-pan-left.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-hover-pan-up.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-pan-up.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-hover-zoom-out.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-zoom-out.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-hover-trackpad-help.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-trackpad-help.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-hover-fullscreen.png && test -s target/kdv-storybook-window-drawio-diagram-smoke-fullscreen.png

storybook-scroll-performance-artifact:
    {{RTK_CMD}}env KDV_STORYBOOK_SCROLL_PERFORMANCE_ARTIFACT="{{REPO_ROOT}}/target/acceptance/kdv-storybook-scroll-performance.txt" KDV_STORYBOOK_LOADED_ASSET_WAIT_SECS=60 KDV_STORYBOOK_ASSET_JOB_TIMEOUT_SECS=60 {{CARGO}} test -p kdv-storybook --release --locked scroll_performance -- --ignored --test-threads=1
    test -s target/acceptance/kdv-storybook-scroll-performance.txt
    grep -q '^scenario=large_loaded_diagram_wheel_present$' target/acceptance/kdv-storybook-scroll-performance.txt
    grep -q '^full_preview_redraw_fallback_count=0$' target/acceptance/kdv-storybook-scroll-performance.txt

storybook-acceptance-artifact:
    {{RTK_CMD}}just storybook-window-sidebar-screenshot-smoke
    {{RTK_CMD}}just storybook-window-sidebar-narrow-screenshot-smoke
    {{RTK_CMD}}just storybook-window-sidebar-large-screenshot-smoke
    {{RTK_CMD}}just storybook-window-hover-screenshot-smoke
    {{RTK_CMD}}just storybook-window-hover-wide-screenshot-smoke
    {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --window-hover-screenshot-smoke --window-smoke-fixture direct/html-margin-left.html --screenshot-output target/kdv-storybook-window-html-margin-smoke.png && test -s target/kdv-storybook-window-html-margin-smoke.png && test -s target/kdv-storybook-window-html-margin-smoke-hover.png
    {{RTK_CMD}}just storybook-window-footnote-screenshot-smoke
    {{RTK_CMD}}just storybook-window-table-screenshot-smoke
    {{RTK_CMD}}just storybook-window-code-copy-screenshot-smoke
    {{RTK_CMD}}just storybook-window-selection-screenshot-smoke
    {{RTK_CMD}}just storybook-window-diagram-screenshot-smoke
    {{RTK_CMD}}env KDV_STORYBOOK_SCALE=2 {{CARGO}} run --release --locked -p kdv-storybook -- --window-diagram-screenshot-smoke --screenshot-output target/kdv-storybook-window-diagram-hidpi-smoke.png && test -s target/kdv-storybook-window-diagram-hidpi-smoke-hover-reset-view.png
    {{RTK_CMD}}just storybook-window-drawio-diagram-screenshot-smoke
    {{RTK_CMD}}just storybook-window-slideshow-screenshot-smoke
    {{RTK_CMD}}just storybook-scroll-performance-artifact
    {{RTK_CMD}}just storybook-reference-score-artifact
    {{RTK_CMD}}bash scripts/release/generate-storybook-acceptance-artifact.sh

# 正式受入と同じ設定・出力先で参照スコアを先行検証する。
storybook-reference-score-artifact:
    {{RTK_CMD}}env KDV_STORYBOOK_PREVIEW_CROP_DUMP_DIR="{{REPO_ROOT}}/target/acceptance/preview-crop-reference" {{CARGO}} test -p kdv-storybook --locked storybook_score_visual_uses_katana_ -- --test-threads=1

storybook-live-acceptance-artifact:
    {{RTK_CMD}}{{CARGO}} build --release --locked -p kdv-storybook
    {{RTK_CMD}}bash scripts/release/generate-storybook-live-acceptance-artifact.sh

storybook-release-acceptance-artifacts:
    mkdir -p "$(dirname "{{STORYBOOK_PROVENANCE_RECEIPT}}")"
    python3 scripts/release/acceptance_provenance_contract.py begin --receipt "{{STORYBOOK_PROVENANCE_RECEIPT}}" --binary "{{STORYBOOK_PROVENANCE_BINARY}}" --binary-glob "{{STORYBOOK_PROVENANCE_TEST_BINARY_GLOB}}"
    {{RTK_CMD}}just storybook-acceptance-artifact
    {{RTK_CMD}}just storybook-live-acceptance-artifact
    python3 scripts/release/stage_acceptance_binaries.py --receipt "{{STORYBOOK_PROVENANCE_RECEIPT}}" --binary "{{STORYBOOK_CAPTURE_BINARY}}" --binary-glob-alternative "{{STORYBOOK_CAPTURE_TEST_BINARY_GLOB}}" --binary-glob-alternative "{{STORYBOOK_CAPTURE_TEST_BINARY_GLOB_CURRENT}}" --output-dir "{{STORYBOOK_PROVENANCE_BINARY_DIR}}"
    python3 scripts/release/acceptance_provenance_contract.py finish --receipt "{{STORYBOOK_PROVENANCE_RECEIPT}}" --binary "{{STORYBOOK_PROVENANCE_BINARY}}"
