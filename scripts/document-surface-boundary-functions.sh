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

check_file_tree_facade_contract() {
  local label="$1"
  local file="$2"
  local file_dir
  local module_files=()

  if [[ ! -f "$file" ]]; then
    return
  fi

  file_dir="$(dirname "$file")"
  module_files+=("$file")
  if [[ -f "$file_dir/file_tree_model.rs" ]]; then
    module_files+=("$file_dir/file_tree_model.rs")
  fi
  if [[ -f "$file_dir/file_tree_types.rs" ]]; then
    module_files+=("$file_dir/file_tree_types.rs")
  fi

  if ! grep -q 'TreeView::new' "${module_files[@]}"; then
    echo "document-surface-boundary-check: FileTree in $label must build KUC TreeView" >&2
    exit 1
  fi

  if ! grep -q 'TreeViewHitTestInput' "${module_files[@]}"; then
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
