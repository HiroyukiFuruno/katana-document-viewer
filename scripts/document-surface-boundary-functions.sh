check_kuc_core_semantic_boundary() {
  local label="$1"
  local root="$2"
  local semantic_paths=("$root/src")

  if [[ -d "$root/tests" ]]; then
    semantic_paths+=("$root/tests")
  fi

  if grep -R -n -E "$kuc_forbidden_viewer_semantic_pattern" "${semantic_paths[@]}"; then
    echo "document-surface-boundary-check: viewer media semantics leaked into $label" >&2
    exit 1
  fi
}

check_embedded_kuc_source_boundary() {
  local label="$1"
  local root="$2"
  local source_paths=("$root/Cargo.toml" "$root/src")

  if grep -R -n -E "$source_pattern" "${source_paths[@]}"; then
    echo "document-surface-boundary-check: vendor runtime source reference leaked into $label" >&2
    exit 1
  fi

  check_kuc_core_semantic_boundary "$label" "$root"
}

# #[path] と mod の組を検査し、未使用のファイルやテストで本実装を代用しない。
require_file_tree_module() {
  local entry="$1" relative="$2" module="$3"
  if [[ ! -f "$(dirname "$entry")/$relative" ]] || ! awk -v source="$relative" -v name="$module" '
    /^[[:space:]]*$/ {next}
    {sub(/^[[:space:]]*/, ""); sub(/[[:space:]]*$/, "")}
    pending && $0 == "mod " name ";" {found=1}
    {pending=($0 == "#[path = \"" source "\"]" && previous !~ /^#\[cfg/); previous=$0}
    END {exit !found}
  ' "$entry"; then
    echo "document-surface-boundary-check: FileTree module $module missing or disconnected in $entry" >&2
    exit 1
  fi
}

check_file_tree_facade_contract() {
  local label="$1" file="$2" file_dir child
  local module_files=("$file")
  file_dir="$(dirname "$file")"
  if [[ "${file_dir##*/}" == "file_tree" ]]; then
    # KUC 0.8.5 は FileTree の impl を2つに分け、モデルは親の隣に置いている。
    file="$file_dir.rs"
    file_dir="$(dirname "$file")"
    module_files=("$file")
    for child in hit_action_state state_hit_render; do
      require_file_tree_module "$file" "file_tree/$child.rs" "$child"
      module_files+=("$file_dir/file_tree/$child.rs")
    done
    case "$2" in
      "$file_dir/file_tree/hit_action_state.rs"|"$file_dir/file_tree/state_hit_render.rs") ;;
      *) echo "document-surface-boundary-check: unrecognized FileTree implementation: $2" >&2; exit 1 ;;
    esac
  fi
  for child in file_tree_model file_tree_types; do
    if [[ -f "$file_dir/$child.rs" ]]; then
      require_file_tree_module "$file" "$child.rs" "$child"
      module_files+=("$file_dir/$child.rs")
    fi
  done

  if ! grep -q 'TreeView::new' "${module_files[@]}"; then
    echo "document-surface-boundary-check: FileTree in $label must build KUC TreeView" >&2
    exit 1
  fi

  if ! grep -Eq '[.]hit_test[(][[:space:]]*TreeViewHitTestInput' "${module_files[@]}"; then
    echo "document-surface-boundary-check: FileTree in $label must delegate hit-test to KUC TreeView" >&2
    exit 1
  fi

  if ! grep -q 'TreeViewAction::SelectNode' "${module_files[@]}"; then
    echo "document-surface-boundary-check: FileTree in $label must map KUC TreeView selection action" >&2
    exit 1
  fi

  if ! grep -q 'TreeViewAction::ToggleNode' "${module_files[@]}"; then
    echo "document-surface-boundary-check: FileTree in $label must map KUC TreeView directory toggle action" >&2
    exit 1
  fi

  if grep -n -E 'UiNodeKind::(Text|Row|Column)|Text::new|Row::new|Column::new' "${module_files[@]}"; then
    echo "document-surface-boundary-check: FileTree in $label must stay a TreeView facade, not build a separate row UI" >&2
    exit 1
  fi
}

check_file_tree_facade_contract_for_root() {
  local label="$1"
  local root="$2"
  local candidates=()

  if [[ ! -d "$root/src" ]]; then
    return
  fi

  if ! grep -R -q 'pub struct FileTree' "$root/src" 2>/dev/null; then
    echo "document-surface-boundary-check: FileTree type is missing in $label" >&2
    exit 1
  fi

  while IFS= read -r file; do
    candidates+=("$file")
  done < <(grep -R -l -E '^impl[[:space:]]+FileTree[[:space:]]*\{' "$root/src" 2>/dev/null || true)

  if [[ ${#candidates[@]} -eq 0 ]]; then
    echo "document-surface-boundary-check: FileTree implementation is missing in $label" >&2
    exit 1
  fi

  for file in "${candidates[@]}"; do
    check_file_tree_facade_contract "$label" "$file"
  done
}
