# Check KDV-owned media controls through KUC host action hit rects
storybook-media-control-clickability-check:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib ui_tree_canvas_hit -- --test-threads=1
    {{RTK_CMD}}just storybook-media-control-clickability-check-core

storybook-media-control-clickability-check-core:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib icon_variant_button_keeps_transparent_base_on_tree_canvas -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib diagram_controls_use_katana_icon_preset_by_default -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib every_diagram_control_uses_katana_icon_asset_source -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib katana_stroke_icon_tints_white_stroke_to_requested_color -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib diagram_control_icons_can_be_overridden_from_host_config -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib document_viewer -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib diagram_controls_keep_katana_min_container_height_for_short_surface -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked media_control -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked media -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked media_control -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked kuc_default_diagram_control_icons_match_katana_asset_files -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked diagram_control_icons_render_as_katana_glyphs_not_blocky_squares -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked diagram_controls_follow_katana_top_and_grid_layout -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_window_every_diagram_control_click_dispatches_from_kuc_hit -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_window_fullscreen_diagram_overlay_controls_dispatch_from_kuc_hits -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_window_diagram_control_click_repaints_viewer_frame -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_window_diagram_controls_survive_continuous_kuc_hit_sequence_without_asset_reload -- --test-threads=1

storybook-media-control-clickability-check-full-core:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib diagram_controls_use_katana_icon_preset_by_default -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib every_diagram_control_uses_katana_icon_asset_source -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib katana_stroke_icon_tints_white_stroke_to_requested_color -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib diagram_control_icons_can_be_overridden_from_host_config -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib document_viewer -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib diagram_controls_keep_katana_min_container_height_for_short_surface -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked media_control -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked kuc_default_diagram_control_icons_match_katana_asset_files -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked diagram_control_icons_render_as_katana_glyphs_not_blocky_squares -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked diagram_controls_follow_katana_top_and_grid_layout -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_window_every_diagram_control_click_dispatches_from_kuc_hit -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_window_fullscreen_diagram_overlay_controls_dispatch_from_kuc_hits -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_window_diagram_control_click_repaints_viewer_frame -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_window_diagram_controls_survive_continuous_kuc_hit_sequence_without_asset_reload -- --test-threads=1

# Check direct image fixtures render image surfaces and KDV-owned image controls
storybook-image-control-check:
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked image -- --test-threads=1

# Check code blocks render syntax-highlighted body and KDV-owned copy control
storybook-code-block-check:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib document_code_block -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked planner_uses_export_surface_height_for_multiline_fenced_code -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked media_control_specs_create_host_action_ids -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked code -- --test-threads=1

storybook-code-block-check-core:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib document_code_block -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked planner_uses_export_surface_height_for_multiline_fenced_code -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked media_control_specs_create_host_action_ids -- --test-threads=1

# Check task checkbox visual contract, KUC hit/action rects, and external state propagation
storybook-task-checkbox-check:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib checkbox -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib tree_canvas_renders_context_menu_node_and_returns_item_hit -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked task -- --test-threads=1

storybook-task-checkbox-check-core:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib checkbox -- --test-threads=1

# Check accordion parsing, KUC typed host action, hover, click, and open/close frame changes
storybook-accordion-check:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --test host_action_plan_contract accordion_text_action_exposes_requested_open_without_consumer_inversion -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib accordion -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked accordion -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked accordion -- --test-threads=1

storybook-accordion-check-core:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --test host_action_plan_contract accordion_text_action_exposes_requested_open_without_consumer_inversion -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib accordion -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked accordion -- --test-threads=1

# Check link and footnote commands use rendered KUC text span hits and anchor scroll.
storybook-link-footnote-check-core:
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked link -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked footnote -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_window_footnote_reference_click_jumps_to_definition -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_window_footnote_backlink_click_jumps_to_reference -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_window_sample_footnote -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_window_sample_footnote -- --test-threads=1

# Check KMM outline -> TOC model -> Storybook command path.
storybook-toc-check-core:
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked toc -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked kuc_scene_target_reaches_kdv_toc_scroll_command -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked scroll_to_heading_command_scrolls_to_target -- --test-threads=1

# Check diagram lazy load, controls, math exclusion, cache, theme, and scroll stability
storybook-diagram-load-check:
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked katana_diagram_fixture_reaches_all_viewer_diagram_kinds -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked asset_loader -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked diagram -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked asset_job -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --release --locked fixture_switch_pending_first_frame_completes_loaded_diagram_assets -- --ignored --test-threads=1

storybook-diagram-load-check-core:
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked katana_diagram_fixture_reaches_all_viewer_diagram_kinds -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked asset_loader -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --release --locked fixture_switch_pending_first_frame_completes_loaded_diagram_assets -- --ignored --test-threads=1

# Check slideshow mode, key navigation, page index, scene reuse, and Katana-specific control visibility
storybook-slideshow-check:
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked slideshow -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked slideshow -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked sidebar_state_shows_mode_and_human_slide_index -- --test-threads=1

storybook-slideshow-check-core:
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked slideshow -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked sidebar_mode_canvas_click_rebuilds_scene_as_slideshow -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked slideshow_next_button_click_advances_page_without_scene_rebuild -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked slideshow_previous_button_click_works_after_page_scroll -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked slideshow_close_button_click_works_after_page_scroll -- --test-threads=1

# Check search highlights and navigation keep KatanA-style wrap and artifact text contracts.
storybook-search-check-core:
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked search -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked search -- --test-threads=1

# Check unsupported KMM metadata remains visible instead of being dropped from the body.
storybook-unresolved-metadata-check-core:
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked unresolved_metadata -- --test-threads=1

# Check KatanA-style preview scroll, resize, bottom spacer, and diagram cache stability
storybook-scroll-resize-contract-check:
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked scroll -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked resize -- --test-threads=1

# Check viewer interaction commands and rendered interaction state
storybook-interaction-check:
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked commands -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked preview_interaction_command_ -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked mouse -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked interaction_tests -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked scroll_tests -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked sidebar_tests -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked task_state_tests -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked search -- --test-threads=1

storybook-interaction-check-core:
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked commands -- --test-threads=1

# Smoke-test KDV Preview -> KUC render model without vendor UI runtimes
storybook-kuc-smoke:
    CARGO="{{CARGO}}" {{RTK_CMD}}bash scripts/storybook-kuc-smoke.sh

# Ensure just storybook is an interactive launch command, not a smoke-test alias
storybook-entrypoint-check:
    {{RTK_CMD}}bash scripts/check-storybook-entrypoint.sh

# Check Markdown切替時のStorybook performance budget
storybook-performance-check:
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --release --locked render_engine_keeps_diagram_fixture_inside_interactive_budget -- --ignored --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked visible_asset_load_parallel_starts_visible_diagrams_together -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked asset_worker -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --release --locked performance_tests -- --ignored --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --release --locked fixture_switch_ -- --ignored --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked asset_job_streams_partial_scene_before_completion -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked resized_loaded_diagram_scene_reuses_cached_artifacts_without_pending_reload -- --test-threads=1

storybook-performance-check-core:
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --release --locked render_engine_keeps_diagram_fixture_inside_interactive_budget -- --ignored --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked visible_asset_load_parallel_starts_visible_diagrams_together -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --release --locked performance_tests -- --ignored --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --release --locked fixture_switch_ -- --ignored --test-threads=1
