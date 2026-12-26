#!/usr/bin/env bash

require_recipe_contains() {
  local recipe_name="$1"
  local recipe="$2"
  local expected="$3"
  local message="$4"

  case "$recipe" in
    *"$expected"*)
      ;;
    *)
      echo "$message" >&2
      echo "$recipe_name:" >&2
      echo "$recipe" >&2
      exit 1
      ;;
  esac
}

recipe_contains() {
  local recipe="$1"
  local expected="$2"

  case "$recipe" in
    *"$expected"*)
      return 0
      ;;
    *)
      return 1
      ;;
  esac
}

storybook_check_runs_full_kdv_storybook_suite() {
  recipe_contains "$storybook_check_recipe" "cargo test -p kdv-storybook --locked"
}

storybook_check_runs_kuc_visual_suite() {
  recipe_contains "$storybook_check_recipe" "storybook-kuc-smoke.sh" &&
    recipe_contains "$storybook_check_recipe" "test -p kdv-storybook --locked -- --test-threads=1"
}

storybook_check_suite_covers_required() {
  local required="$1"

  case "$required" in
    row_render_and_hit_collector_share_row_layout_contract|tree_canvas_draws_hover_row_background_from_tree_hovered_id|tree_canvas_draws_tree_view_row_hover_border_from_kuc_contract|generic_button_hover_draws_kuc_interactive_preset_border|generic_toggle_hover_draws_kuc_interactive_preset_border|generic_checkbox_hover_draws_kuc_interactive_preset_border|settings_toggle_control_hover_draws_kuc_interactive_preset_border|settings_section_header_hover_draws_kuc_interactive_preset_border|generic_text_hover_draws_kuc_hover_background_before_text|icon_variant_button_keeps_transparent_base_on_tree_canvas|checkbox_mark_uses_katana_task_state_value|checked_task_checkbox_uses_selection_fill_and_light_mark|empty_task_checkbox_keeps_empty_box|explicit_checkbox_height_keeps_katana_icon_box_size|tree_canvas_renders_context_menu_node_and_returns_item_hit|collects_checkbox_action_rect_with_kuc_cursor|collects_task_row_action_rect_without_expanding_checkbox_hit|collects_accordion_header_action_rect_with_kuc_cursor)
      storybook_check_runs_kuc_visual_suite && return 0
      ;;
    sidebar_*|scrolled_file_tree_*|rendered_file_tree_row_center*|storybook_window_file_tree_*)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      recipe_contains "$storybook_check_recipe" "sidebar -- --test-threads=1" && return 0
      recipe_contains "$storybook_check_recipe" "file_tree -- --test-threads=1" && return 0
      ;;
    settings_*|storybook_window_settings_*)
      case "$required" in
        storybook_window_settings_*|sidebar_mode_canvas_click_rebuilds_scene_as_slideshow|sidebar_theme_canvas_click_rebuilds_scene_as_light)
          storybook_check_runs_full_kdv_storybook_suite && return 0
          ;;
      esac
      recipe_contains "$storybook_check_recipe" "settings -- --test-threads=1" && return 0
      recipe_contains "$storybook_check_recipe" "window -- --test-threads=1" && return 0
      ;;
    window_coordinates*|window_input_uses_kuc_core_mouse_normalizer_for_canvas_space|hit_rect_center*|sidebar_hit_accepts_rendered_toggle_track_bounds_at_retina_scale)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      ;;
    hover_*|link_hover_*|accordion_header_hover_*|accordion_hover_*|media_control_hover_uses_pointer_cursor|every_diagram_control_hover_draws_kuc_preset_border|storybook_window_link_hover_*|storybook_window_paragraph_link_*|storybook_window_list_link_*|storybook_window_media_control_hover_*|storybook_window_code_copy_hover_*|storybook_window_accordion_hover_*)
      case "$required" in
        hover_*|link_hover_*|accordion_header_hover_*|accordion_hover_*|media_control_hover_uses_pointer_cursor|every_diagram_control_hover_draws_kuc_preset_border|storybook_window_*)
          storybook_check_runs_full_kdv_storybook_suite && return 0
          ;;
      esac
      recipe_contains "$storybook_check_recipe" "hover -- --test-threads=1" && return 0
      ;;
    scrolled_katana_sample_frame_changes_preview_without_overdrawing_shell|bottom_scroll_*|same_scroll_*|scroll_tests*|preview_scroll_*|window_bottom_scroll_*|window_scroll_to_bottom_*)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      recipe_contains "$storybook_check_recipe" "scroll -- --test-threads=1" && return 0
      ;;
    scene_resize_*|scene_viewport_matches_rendered_preview_content_area|resized_loaded_diagram_scene_reuses_cached_artifacts_without_pending_reload|window_resize_width_preserves_bottom_anchor_when_already_at_tail)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      recipe_contains "$storybook_check_recipe" "resize -- --test-threads=1" && return 0
      recipe_contains "$storybook_check_recipe" "resized_loaded_diagram_scene_reuses_cached_artifacts_without_pending_reload" && return 0
      ;;
    image_*|direct_raster_image_*|mouse_left_click_on_image_control_returns_image_command|direct_image_*|image_control_*)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      recipe_contains "$storybook_check_recipe" "image -- --test-threads=1" && return 0
      ;;
    code_*|storybook_window_code_*|mouse_left_click_on_code_copy_returns_host_copy_command)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      recipe_contains "$storybook_check_recipe" "code -- --test-threads=1" && return 0
      recipe_contains "$storybook_check_recipe" "window -- --test-threads=1" && return 0
      ;;
    checkbox_*|checked_task_*|empty_task_*|explicit_checkbox_*|collects_checkbox_*|collects_task_*)
      recipe_contains "$storybook_check_recipe" "checkbox -- --test-threads=1" && return 0
      ;;
    task_*|katana_task_*|storybook_window_task_*|mouse_left_click_on_task_*|mouse_task_context_menu_selection_sets_task_state|sidebar_state_*task*)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      recipe_contains "$storybook_check_recipe" "task -- --test-threads=1" && return 0
      ;;
    details_html_without_open_attribute_renders_closed_accordion|accordion_*|collects_accordion_*|direct_html_source_keeps_details_as_accordion_node|direct_html_fixture_reaches_alignment_link_table_and_accordion_nodes|storybook_window_accordion_*|storybook_window_closed_accordion_click_opens_body_pixels)
      recipe_contains "$storybook_check_recipe" "accordion -- --test-threads=1" && return 0
      ;;
    loader_*|diagram_asset_cache_*|diagram_disk_cache_*)
      recipe_contains "$storybook_check_recipe" "asset_loader -- --test-threads=1" && return 0
      ;;
    math_scene_*|direct_diagram_*|diagram_controls_*|diagram_control_*|media_control_toggle_changes_scene_and_frame_pixels|media_control_hover_*|mouse_left_click_on_every_diagram_control_returns_command|mouse_left_click_on_diagram_copy_source_uses_top_overlay_control|diagram_command_*|pending_asset_spinner_animates_between_frames|loaded_asset_scene_cache_separates_dark_and_light_diagram_theme|loaded_diagram_scene_*|katana_sample_diagrams_assets_finish_incrementally)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      recipe_contains "$storybook_check_recipe" "diagram -- --test-threads=1" && return 0
      recipe_contains "$storybook_check_recipe" "media_control -- --test-threads=1" && return 0
      ;;
    escape_closes_window_only_outside_slideshow_mode|scene_rebuild_recomputes_slideshow_pages_for_new_viewport|sidebar_mode_setting_rebuilds_scene_as_slideshow|slideshow_page_scroll_updates_scene_state_without_scene_rebuild)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      recipe_contains "$storybook_check_recipe" "slideshow -- --test-threads=1" && return 0
      ;;
    asset_job_*|storybook_loaded_diagram_scene_writes_svg_to_physical_cache_root)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      recipe_contains "$storybook_check_recipe" "asset_job -- --test-threads=1" && return 0
      ;;
    slideshow_*|render_engine_uses_document_surface_for_slideshow_mode|katana_fixture_runs_document_slideshow_toc_search_and_diagram_controls|reconfigure_keeps_surface_when_switching_to_slideshow|preview_build_with_slideshow_mode_reaches_scene_state|preview_config_hides_code_copy_controls_in_slideshow_like_katana|sidebar_state_shows_mode_and_human_slide_index)
      case "$required" in
        slideshow_*|katana_fixture_runs_document_slideshow_toc_search_and_diagram_controls|reconfigure_keeps_surface_when_switching_to_slideshow|preview_build_with_slideshow_mode_reaches_scene_state|preview_config_hides_code_copy_controls_in_slideshow_like_katana|sidebar_state_shows_mode_and_human_slide_index)
          storybook_check_runs_full_kdv_storybook_suite && return 0
          ;;
      esac
      recipe_contains "$storybook_check_recipe" "slideshow -- --test-threads=1" && return 0
      ;;
    renderer_preserves_color_pixels_for_os_emoji|emoji_text_uses_os_emoji_family|text_node_preserves_emoji_span_render_contract)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      ;;
    emoji_span_preserves_color_pixels|from_markdown_splits_raw_emoji_for_os_emoji_rendering)
      recipe_contains "$storybook_check_recipe" "katana-document-viewer --locked emoji -- --test-threads=1" && return 0
      ;;
    storybook_frame_preserves_os_color_emoji_pixels|katana_sample_basic_special_characters_preserve_os_color_emoji_pixels)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      recipe_contains "$storybook_check_recipe" "kdv-storybook --locked emoji -- --test-threads=1" && return 0
      ;;
    preview_interaction_command_matrix|preview_interaction_command_metadata)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      recipe_contains "$storybook_check_recipe" "preview_interaction_command_ -- --test-threads=1" && return 0
      ;;
    mouse*|interaction_tests*|scroll_tests*|sidebar_tests*|task_state_tests*|search*)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      ;;
    storybook_score*|storybook_preview_crop*|storybook_frame_matches_export_surface_for_katana_viewer*)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      ;;
    preview_*|required_kuc_roles_reach_fixture_frame_pixels|katana_alert_scene_keeps_title_body_and_kind_contract|direct_diagram*|loaded_asset_scene_cache_separates_dark_and_light_diagram_theme)
      storybook_check_runs_full_kdv_storybook_suite && return 0
      ;;
  esac

  return 1
}

require_storybook_check_evidence() {
  local required="$1"

  # The locked KDV Storybook library suite is the public registry-consumer
  # authority for every host-frame contract.  It supersedes tests that used
  # to run against KUC's unpublished implementation crate.
  if storybook_check_runs_full_kdv_storybook_suite; then
    return
  fi

  if recipe_contains "$storybook_check_recipe" "$required"; then
    return
  fi

  if storybook_check_suite_covers_required "$required"; then
    return
  fi

  echo "just storybook-check must include the boundary evidence gate: $required" >&2
  echo "storybook-check:" >&2
  echo "$storybook_check_recipe" >&2
  exit 1
}
