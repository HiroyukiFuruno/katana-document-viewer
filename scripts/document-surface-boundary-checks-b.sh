
if ! grep -q 'FileTree::render' "$storybook_sidebar"; then
  echo "document-surface-boundary-check: Storybook sidebar must render file selection through KUC FileTree" >&2
  exit 1
fi

if ! grep -R -q 'SettingsList::new' "${storybook_sidebar_sources[@]}"; then
  echo "document-surface-boundary-check: Storybook sidebar must render settings through KUC SettingsList" >&2
  exit 1
fi

if grep -R -n -E "$storybook_forbidden_tree_pattern" "$storybook_source"; then
  echo "document-surface-boundary-check: vendor or independent tree UI leaked into vendor-free Storybook" >&2
  exit 1
fi

if grep -R -n -E "$storybook_forbidden_toggle_pattern" "$storybook_source"; then
  echo "document-surface-boundary-check: Storybook settings toggles must go through KUC SettingsListAction" >&2
  exit 1
fi

if grep -R -n -E "$storybook_forbidden_settings_hit_pattern" "$storybook_source"; then
  echo "document-surface-boundary-check: Storybook settings hit-test must go through KUC SettingsList::hit_test" >&2
  exit 1
fi

if [[ -e "$storybook_source/settings_action_value.rs" ]]; then
  echo "document-surface-boundary-check: Storybook settings value conversion must not live in a detached helper that bypasses KUC SettingsList actions" >&2
  exit 1
fi

if grep -R -n -E "$storybook_forbidden_direct_host_action_pattern" "$storybook_source"; then
  echo "document-surface-boundary-check: Storybook host actions must go through KUC UiHostActionPlan" >&2
  exit 1
fi

window_presentation_matches="$(
  find "$storybook_source" \
    -type f \
    -name '*.rs' \
    ! -name '*_tests.rs' \
    ! -path '*/tests/*' \
    -print0 \
    | xargs -0 grep -n -E "$storybook_forbidden_window_presentation_pattern" || true
)"

if [[ -n "$window_presentation_matches" ]]; then
  printf '%s\n' "$window_presentation_matches"
  echo "document-surface-boundary-check: Storybook window presentation must go through KUC present_frame_for_window" >&2
  exit 1
fi

if grep -R -n -E "$storybook_forbidden_media_hit_pattern" "$storybook_source"/mouse_media*.rs; then
  echo "document-surface-boundary-check: Storybook media hit-test must go through KUC Storybook renderer hit rects" >&2
  exit 1
fi

if grep -R -n -E "$storybook_forbidden_kuc_media_boundary_pattern" "$storybook_source"; then
  echo "document-surface-boundary-check: Storybook must not depend on KUC viewer media control semantics" >&2
  exit 1
fi

if grep -R -n -E "$storybook_forbidden_state_action_pattern" \
  "$storybook_source"/window_command.rs \
  "$storybook_source"/window_command \
  "$storybook_source"/mouse_task.rs; then
  echo "document-surface-boundary-check: Storybook task actions must go through KUC TaskControlAction" >&2
  exit 1
fi

if grep -n -E "$storybook_forbidden_mouse_host_geometry_pattern" \
  "$storybook_source"/mouse.rs \
  "$storybook_source"/mouse_cursor.rs \
  "$storybook_source"/window_accordion.rs; then
  echo "document-surface-boundary-check: Storybook link/accordion hover and click must use KUC host action hit rects" >&2
  exit 1
fi

if grep -n -E "$storybook_forbidden_task_host_geometry_pattern" \
  "$storybook_source"/mouse_task.rs; then
  echo "document-surface-boundary-check: Storybook task hit-test must use KUC host action hit rects and KDV task state" >&2
  exit 1
fi

if grep -n -E "$storybook_forbidden_task_style_collection_pattern" \
  "$storybook_source"/preview_interaction_command_support.rs; then
  echo "document-surface-boundary-check: Storybook task action collection must use KUC host action plans instead of style classes" >&2
  exit 1
fi

if [[ -d "$storybook_source/kuc_bridge" ]]; then
  echo "document-surface-boundary-check: KDV Storybook must not own kuc_bridge; use KUC document_viewer host contract" >&2
  exit 1
fi

core_adapter_reference_matches="$(
  grep -R -n -E 'katana_document_viewer_kuc|katana-document-viewer-kuc' \
    "$repo_root/crates/katana-document-viewer/Cargo.toml" \
    "$repo_root/crates/katana-document-viewer/src" \
    || true
)"

if [[ -n "$core_adapter_reference_matches" ]]; then
  printf '%s\n' "$core_adapter_reference_matches"
  echo "document-surface-boundary-check: KDV must not reference the forbidden cross-layer crate" >&2
  exit 1
fi

duplicate_viewer_media_prefix_matches="$(
  find \
    "$repo_root/tools/kdv-storybook/src" \
    -type f \
    -name '*.rs' \
    ! -name '*tests.rs' \
    ! -name 'tests.rs' \
    -print0 \
    | xargs -0 grep -n -E "$forbidden_duplicate_viewer_media_prefix_pattern" || true
)"

if [[ -n "$duplicate_viewer_media_prefix_matches" ]]; then
  printf '%s\n' "$duplicate_viewer_media_prefix_matches"
  echo "document-surface-boundary-check: viewer media action prefix must be owned by KDV core ViewerMediaControlAction" >&2
  exit 1
fi

if ! grep -R -q 'SettingsListAction::UpdateField' "$storybook_source"; then
  echo "document-surface-boundary-check: Storybook settings actions must use KUC SettingsListAction::UpdateField" >&2
  exit 1
fi

"$cargo_bin" test -p kdv-linter --locked storybook_contract_flags_manual_hit_test_and_action_synthesis -- --test-threads=1
"$cargo_bin" test -p kdv-linter --locked storybook_contract_ignores_window_presentation_terms_in_tests -- --test-threads=1

echo "document-surface-boundary-check: ok"
