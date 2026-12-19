# Run vendor-free Storybook contract tests
storybook-tool-test:
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked

# Check Storybook content parity and export score coverage
storybook-content-check:
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked preview_feature_matrix -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked direct_diagram -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked loaded_asset_scene_cache_separates_dark_and_light_diagram_theme -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked preview_requirement_matrix -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked required_kuc_roles_reach_fixture_frame_pixels -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked katana_alert_scene_keeps_title_body_and_kind_contract -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked fixture_feature_matrix -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked fixture_mermaid -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked fixture_score_matrix -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked direct_ -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked export_quality -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked surface_equivalence -- --test-threads=1

storybook-content-check-core:
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked fixture_feature_matrix -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked fixture_mermaid -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked direct_ -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked export_quality -- --test-threads=1

# Check OS color emoji rendering is preserved through KDV -> KUC Storybook
storybook-emoji-check:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib emoji -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked emoji -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked emoji -- --test-threads=1

storybook-emoji-check-core:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib emoji -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p katana-document-viewer --locked emoji -- --test-threads=1

storybook-kuc-visual-check-core:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib ui_tree_canvas -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked presentation -- --test-threads=1

# Check KUC TreeView/FileTree rendering and sidebar integration
storybook-treeview-check:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --lib tree -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib ui_tree_canvas_tests -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib ui_tree_canvas_tree -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked file_tree -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked sidebar_file_canvas_click_rebuilds_viewer_scene_for_selected_fixture -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_window_file_tree_hover_draws_kuc_row_background -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked storybook_window_routes_visible_control_matrix -- --test-threads=1

storybook-treeview-check-core:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --lib tree -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked rendered_file_tree_directory_hover_paints_kuc_row_background -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked rendered_file_tree_directory_click_collapses_visible_rows_and_pixels -- --test-threads=1

# Check KUC SettingsList action, hover, and KDV Storybook state roundtrip
storybook-settings-contract-check:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --lib settings -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --test settings_list_contract -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --test interactive_preset_contract settings_list_fields_expose_control_interactive_preset -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --test molecule_models_contract settings_list_filters_resets_and_collapses_with_typed_events -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib generic_toggle_hover_draws_kuc_interactive_preset_border -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib settings_section_header_hover_draws_kuc_interactive_preset_border -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked settings -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked sidebar_mode_canvas_click_rebuilds_scene_as_slideshow -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked sidebar_theme_canvas_click_rebuilds_scene_as_light -- --test-threads=1

storybook-settings-contract-check-core:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --lib settings -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --test settings_list_contract -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --test interactive_preset_contract settings_list_fields_expose_control_interactive_preset -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --test molecule_models_contract settings_list_filters_resets_and_collapses_with_typed_events -- --test-threads=1

# Check KUC/KDV coordinate normalization, rendered hit rects, hover, cursor, and click routing
storybook-coordinate-contract-check:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --lib mouse_point_and_surface_must_share_the_same_coordinate_space -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib ui_tree_canvas_hit -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib row_render_and_hit_collector_share_row_layout_contract -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked window_coordinates -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked window_input_uses_kuc_core_mouse_normalizer_for_canvas_space -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked hit_rect_center -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked sidebar_hit_accepts_rendered_toggle_track_bounds_at_retina_scale -- --test-threads=1

storybook-coordinate-contract-check-core:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --lib mouse_point_and_surface_must_share_the_same_coordinate_space -- --test-threads=1

# Check hover/cursor/highlight contracts through KUC interaction state and KDV Storybook window pixels
storybook-hover-contract-check:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --lib with_hovered_node_id -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib tree_canvas_draws_hover_row_background_from_tree_hovered_id -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib tree_canvas_draws_tree_view_row_hover_border_from_kuc_contract -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib generic_button_hover_draws_kuc_interactive_preset_border -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib generic_toggle_hover_draws_kuc_interactive_preset_border -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib generic_checkbox_hover_draws_kuc_interactive_preset_border -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib settings_toggle_control_hover_draws_kuc_interactive_preset_border -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib settings_section_header_hover_draws_kuc_interactive_preset_border -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib generic_text_hover_draws_kuc_hover_background_before_text -- --test-threads=1
    {{RTK_CMD}}{{CARGO}} test -p kdv-storybook --locked hover -- --test-threads=1

storybook-hover-contract-check-core:
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core --locked --lib with_hovered_node_id -- --test-threads=1
    cd "{{KUC_ROOT}}" && {{RTK_CMD}}{{CARGO_EXTERNAL}} test -p katana-ui-core-storybook --locked --lib hover_surface_preserves_viewer_node_geometry_and_semantic_id -- --test-threads=1
