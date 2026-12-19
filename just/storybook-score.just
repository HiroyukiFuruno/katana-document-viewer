# Check Storybook score gates required for KDV release acceptance.
storybook-score-audit-check:
    {{RTK_CMD}}just storybook-score-check

storybook-score-check:
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked storybook_score_gate -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked katana_reference_artifacts -- --test-threads=1
    {{RTK_CMD}}just storybook-entrypoint-check
    {{RTK_CMD}}just storybook-registry-consumer-suite
    # Supersedes private-KUC lanes: storybook-content-check-core, storybook-emoji-check-core,
    # storybook-kuc-visual-check-core, storybook-treeview-check-core,
    # storybook-interaction-check-core, storybook-coordinate-contract-check-core,
    # storybook-hover-contract-check-core, storybook-clipboard-smoke,
    # storybook-clipboard-keyboard-smoke, storybook-clipboard-drag-smoke,
    # storybook-selection-contract-check-core, storybook-selection-screenshot-smoke,
    # storybook-settings-contract-check-core, storybook-window-smoke.
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked katana_intro_text_keeps_readable_frame_band_heights -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked katana_language_link_underline_reaches_frame_pixels -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked direct_html_margin_left_fixture_reaches_frame_pixels -- --test-threads=1
    {{RTK_CMD}}just storybook-window-sidebar-screenshot-smoke
    {{RTK_CMD}}just storybook-window-sidebar-narrow-screenshot-smoke
    {{RTK_CMD}}just storybook-window-sidebar-large-screenshot-smoke
    {{RTK_CMD}}just storybook-window-hover-screenshot-smoke
    {{RTK_CMD}}just storybook-window-hover-wide-screenshot-smoke
    {{RTK_CMD}}{{CARGO}} run --release --locked -p kdv-storybook -- --window-hover-screenshot-smoke --window-smoke-fixture direct/html-margin-left.html --screenshot-output target/kdv-storybook-window-html-margin-smoke.png && test -s target/kdv-storybook-window-html-margin-smoke.png && test -s target/kdv-storybook-window-html-margin-smoke-hover.png
    {{RTK_CMD}}just storybook-window-footnote-screenshot-smoke
    {{RTK_CMD}}just storybook-window-table-screenshot-smoke
    {{RTK_CMD}}just storybook-window-selection-screenshot-smoke
    # KDV's full registry consumer suite covers the former private-KUC media/code lanes:
    # storybook-media-control-clickability-check-full-core, storybook-code-block-check-core.
    {{RTK_CMD}}just storybook-window-code-copy-screenshot-smoke
    # storybook-diagram-load-check-core is covered by the registry consumer suite.
    {{RTK_CMD}}just storybook-window-diagram-screenshot-smoke
    {{RTK_CMD}}just storybook-window-drawio-diagram-screenshot-smoke
    {{RTK_CMD}}just storybook-link-footnote-check-core
    {{RTK_CMD}}just storybook-slideshow-check-core
    {{RTK_CMD}}just storybook-slideshow-screenshot-smoke
    {{RTK_CMD}}just storybook-window-slideshow-screenshot-smoke
    {{RTK_CMD}}just storybook-search-check-core
    # Registry consumer coverage includes storybook-task-checkbox-check-core,
    # storybook-accordion-check-core, storybook-toc-check-core,
    # storybook-unresolved-metadata-check-core, storybook-scroll-resize-contract-check,
    # and storybook-performance-check-core.
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_score_visual_uses_katana_preview_crop_reference -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_sample_top_local_text_metrics_match_katana_reference -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_score_visual_uses_katana_sample_diagrams_crop_reference -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_sample_diagrams_local_svg_metrics_match_katana_reference -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_preview_crop_score_uses_scaled_canvas_pixels -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_preview_crop_score_excludes_storybook_overlay_controls -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_score_visual_uses_katana_export_png_reference -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked storybook_score_gate_keeps_interactive_controls_disabled_for_reference_comparison -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_score_export_surface_excludes_overlay_controls -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_score_audit -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked fixture_score_matrix -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked surface_equivalence -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked frame::test_modules::surface_parity_tests::storybook_frame_matches_export_surface_for_katana_viewer -- --ignored --exact --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked frame::test_modules::surface_parity_tests::storybook_frame_matches_export_surface_for_katana_viewer_diagrams -- --ignored --exact --test-threads=1

storybook-score-check-core:
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked storybook_score_gate -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked katana_reference_artifacts -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked fixture_score_matrix -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked surface_equivalence -- --test-threads=1

# Check the vendor-free Storybook contract
storybook-check: storybook-entrypoint-check document-surface-boundary-check storybook-kuc-smoke storybook-registry-consumer-suite storybook-score-check

# The published KUC raster-host API is validated only through KDV's locked
# registry consumer.  Do not make release gates depend on the private KUC
# Storybook implementation crate.
storybook-registry-consumer-suite:
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked --lib -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked -- --test-threads=1
