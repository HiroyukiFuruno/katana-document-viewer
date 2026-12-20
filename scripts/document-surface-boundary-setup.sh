#!/usr/bin/env bash
set -euo pipefail

repo_root="${repo_root:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
cargo_bin="${CARGO:-cargo}"
cd "$repo_root"

if [[ -n "${KUC_ROOT:-}" ]]; then
  echo "document-surface-boundary-check: KUC_ROOT overrides are forbidden; use the registry artifact" >&2
  exit 1
fi

packages=(
  katana-document-viewer
  kdv-storybook
)

vendor_pattern='(^|[[:space:]├└─│])((eframe|egui|gpui|floem|floem_reactive|floem_renderer|winit|vello|katana-ui-core-(egui|gpui|floem)|katana-document-preview-egui))[[:space:]]'
source_pattern='eframe|egui|gpui|floem|winit|vello|katana-ui-core-(egui|gpui|floem)|katana-document-preview-egui'
storybook_sidebar="$repo_root/tools/kdv-storybook/src/sidebar.rs"
storybook_sidebar_sources=(
  "$repo_root/tools/kdv-storybook/src/sidebar.rs"
  "$repo_root/tools/kdv-storybook/src/sidebar_settings.rs"
)
storybook_source="$repo_root/tools/kdv-storybook/src"
storybook_forbidden_tree_pattern='CollapsingHeader|Button::selectable|TreeView::new|TreeNode::new|KucTreeCanvasRenderer|KucTextCanvasRenderer|KucControlCanvasRenderer|KucTreeViewCanvasRenderer|mod kuc_|egui|gpui|floem|winit|vello'
storybook_forbidden_toggle_pattern='self\.dark[[:space:]]*=[[:space:]]*!self\.dark|[*]value[[:space:]]*=[[:space:]]*![*]value|interaction\.[[:alnum:]_]+[[:space:]]*=[[:space:]]*!interaction\.'
storybook_forbidden_settings_hit_pattern='sidebar_hit_walk|SETTINGS_ROW_HEIGHT|hit_settings_node|from_state_id|settings-field:'
storybook_forbidden_settings_state_pattern='mode_from_label|apply_interaction_field|ViewerMode|ViewerInteractionConfig|hover_highlight_enabled|selection_enabled|image_controls_enabled|diagram_controls_enabled'
storybook_forbidden_direct_host_action_pattern='props\(\)\.common\.host_actions|UiHostActionSpec'
storybook_forbidden_media_hit_pattern='mouse_media_layout|kdv-diagram-frame|kdv-code-frame|BUTTON_SLOT_WIDTH|DEFAULT_LINE_HEIGHT|style_classes|viewer[.](image|diagram|code)[.]'
storybook_forbidden_kuc_media_boundary_pattern='UiMediaControlTarget|UiMediaControlAction|media_control_action'
storybook_forbidden_state_action_pattern='TASK_STATE_PREFIX|kdv-task-state:|task_state_id|starts_with[(]TASK_STATE_PREFIX[)]'
storybook_forbidden_mouse_host_geometry_pattern='link_action_matches_document_line|LinkAction|matches_document_line|hovered_link_uses_pointer|hovered_media_control_uses_pointer|ACCORDION_HEADER_HEIGHT|node_cursor|ViewerTarget|props[(][)][.]state_id'
storybook_forbidden_task_host_geometry_pattern='CHECKBOX_HIT_WIDTH|UiHostActionPlan|UiTaskMarker|full_target|row_rect|fn hit[(]'
storybook_forbidden_task_style_collection_pattern='kdv-task-checkbox|style_classes'
storybook_forbidden_window_presentation_pattern='(^|[^[:alnum:]_])present_frame[[:space:]]*[(]|fn should_present_physical_frame_directly|scale_factor[[:space:]]*[(][[:space:]]*[)][[:space:]]*>[[:space:]]*1[.]0'
forbidden_duplicate_viewer_media_prefix_pattern='viewer[.](image|diagram|code)[.]'
neutral_source_roots=(
  "$repo_root/crates/katana-document-viewer/src"
  "$repo_root/tools/kdv-storybook/src"
)
neutral_package_roots=(
  "$repo_root/crates/katana-document-viewer"
  "$repo_root/tools/kdv-storybook"
)
neutral_extra_roots=()
document_viewer_manifest="$repo_root/crates/katana-document-viewer/Cargo.toml"
document_surface_source="$repo_root/crates/katana-document-viewer/src/document_surface"
kuc_workspace_manifest="$repo_root/Cargo.toml"
