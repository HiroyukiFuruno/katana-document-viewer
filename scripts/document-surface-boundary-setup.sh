#!/usr/bin/env bash
set -euo pipefail

repo_root="${repo_root:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
cargo_bin="${CARGO:-cargo}"
embedded_kuc_root="$repo_root/crates/katana-ui-core"
metadata_file=""

cleanup_metadata_file() {
  if [[ -n "$metadata_file" && -f "$metadata_file" ]]; then
    rm -f "$metadata_file"
  fi
}
trap cleanup_metadata_file EXIT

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
kdv_kuc_forbidden_manual_interactive_pattern='cursor[(]UiCursor::Pointer[)]'
kuc_forbidden_viewer_semantic_pattern='ViewerMediaControl|UiMediaControl|media_control_action|viewer[.](image|diagram|code)|ui[.]diagram|diagram[.]zoom|kdv-|MediaControl'
forbidden_duplicate_viewer_media_prefix_pattern='viewer[.](image|diagram|code)[.]'
forbidden_adapter_media_control_contract_pattern='"(fit|open|copy|reveal-in-os|zoom-in|zoom-out|fullscreen|copy-source|pan-up|pan-left|reset-view|pan-right|trackpad-help|pan-down|copy-code)"'
kuc_storybook_forbidden_kdv_overlay_pattern='kdv-diagram-frame|kdv-diagram-toolbar|kdv-diagram-top-controls|DIAGRAM_FRAME_CLASS|DIAGRAM_CONTROLS_CLASS|DIAGRAM_TOP_CONTROLS_CLASS'
kuc_storybook_forbidden_viewer_media_action_pattern='viewer[.](image|diagram|code)[.]|ui[.]diagram|diagram[.]zoom|surface[.]overlay[.](zoom|pan|copy-source|fullscreen|full|copy|in)'
kuc_storybook_forbidden_document_rule_pattern='kdv-document-rule|DOCUMENT_RULE_CLASS'
kuc_storybook_forbidden_document_media_pattern='kdv-document-media|DOCUMENT_MEDIA_CLASS|DOCUMENT_MEDIA_VERTICAL_MARGIN'
kuc_storybook_forbidden_code_frame_pattern='kdv-document-code|kdv-code-frame|kdv-code-controls|CODE_FRAME_CLASS|CODE_CONTROLS_CLASS|CODE_CONTROL_MARGIN|CODE_CONTROLS_WIDTH'
kuc_storybook_forbidden_alert_pattern='kdv-alert-'
kuc_storybook_forbidden_list_pattern='kdv-list'
kuc_storybook_forbidden_quote_heading_pattern='kdv-document-quote|kdv-document-heading|QUOTE_DEPTH_CLASS_PREFIX'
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

resolve_cargo_package_root() {
  local package="$1"
  local source_prefix="$2"
  local version="$3"
  if [[ -z "$metadata_file" ]]; then
    metadata_file="$(mktemp)"
    "$cargo_bin" metadata --locked --format-version 1 --all-features > "$metadata_file"
  fi
python3 - "$package" "$source_prefix" "$version" "$metadata_file" <<'PY'
import json
import pathlib
import sys

package_name = sys.argv[1]
source_prefix = sys.argv[2]
version = sys.argv[3]
metadata_path = sys.argv[4]
with open(metadata_path, encoding="utf-8") as metadata_file:
    metadata = json.load(metadata_file)
for package in metadata["packages"]:
    source = package.get("source") or ""
    if (
        package["name"] == package_name
        and package["version"] == version
        and source.startswith(source_prefix)
    ):
        print(pathlib.Path(package["manifest_path"]).parent.as_posix())
        sys.exit(0)
sys.exit(1)
PY
}

resolve_cargo_package_tree() {
  local package="$1"
  local source_prefix="$2"
  local version="$3"
  if [[ -z "$metadata_file" ]]; then
    metadata_file="$(mktemp)"
    "$cargo_bin" metadata --locked --format-version 1 --all-features > "$metadata_file"
  fi
python3 - "$package" "$source_prefix" "$version" "$metadata_file" <<'PY'
import json
import sys

package_name = sys.argv[1]
source_prefix = sys.argv[2]
version = sys.argv[3]
metadata_path = sys.argv[4]
with open(metadata_path, encoding="utf-8") as metadata_file:
    metadata = json.load(metadata_file)

packages = {package["id"]: package for package in metadata["packages"]}
roots = [
    package["id"]
    for package in metadata["packages"]
    if package["name"] == package_name
    and package["version"] == version
    and (package.get("source") or "").startswith(source_prefix)
]
if len(roots) != 1:
    sys.exit(1)

nodes = {node["id"]: node for node in metadata["resolve"]["nodes"]}
pending = roots
visited = set()
while pending:
    package_id = pending.pop()
    if package_id in visited:
        continue
    visited.add(package_id)
    package = packages[package_id]
    print(f'{package["name"]} v{package["version"]}')
    pending.extend(dependency["pkg"] for dependency in nodes[package_id]["deps"])
PY
}
