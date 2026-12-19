for package in "${packages[@]}"; do
  tree="$("$cargo_bin" tree -p "$package" --locked)"
  if printf '%s\n' "$tree" | grep -E "$vendor_pattern"; then
    echo "document-surface-boundary-check: vendor runtime dependency leaked into $package" >&2
    exit 1
  fi
done

kuc_version="$(python3 - "$kuc_workspace_manifest" "$document_viewer_manifest" <<'PY'
import re
import sys
import tomllib

with open(sys.argv[1], "rb") as file:
    workspace = tomllib.load(file)["workspace"]["dependencies"]["katana-ui-core"]
with open(sys.argv[2], "rb") as file:
    document = tomllib.load(file)["dependencies"]["katana-ui-core"]
version = workspace.get("version", "") if isinstance(workspace, dict) else ""
if not re.fullmatch(r"=\d+\.\d+\.\d+", version) or document != version:
    sys.exit("document-surface-boundary-check: KDV and workspace must use the same exact registry KUC version")
if "raster-host" not in workspace.get("features", []) or any(key in workspace for key in ("path", "git")):
    sys.exit("document-surface-boundary-check: KUC must use registry raster-host")
print(version[1:])
PY
)"

if grep -n -E '(^|[[:space:]])(eframe|egui)[[:space:]]*=' "$document_viewer_manifest"; then
  echo "document-surface-boundary-check: KDV must remain independent from egui and eframe" >&2
  exit 1
fi

if [[ -e "$repo_root/crates/katana-document-viewer-kuc" ]] || grep -q '"crates/katana-document-viewer-kuc"' "$kuc_workspace_manifest"; then
  echo "document-surface-boundary-check: the cross-layer katana-document-viewer-kuc crate is forbidden" >&2
  exit 1
fi

if grep -Eq '^katana-ui-core-storybook[[:space:]]*=' "$kuc_workspace_manifest"; then
  echo "document-surface-boundary-check: KDV workspace must use one exact registry KUC raster-host dependency" >&2
  exit 1
fi

if grep -n -E 'katana-ui-core[^\n]*(git|path)[[:space:]]*=' "$kuc_workspace_manifest" "$document_viewer_manifest"; then
  echo "document-surface-boundary-check: KDV must not override registry KUC with git/path" >&2
  exit 1
fi

if ! grep -R -q 'GenericGrid' "$document_surface_source" || ! grep -R -q 'ImageSurface' "$document_surface_source"; then
  echo "document-surface-boundary-check: KDV document surface must reuse KUC grid and image surface" >&2
  exit 1
fi

if grep -R -n -E 'use[[:space:]]+(hayro|ironcalc|office2pdf|quick_xml|xmltree|zip)' "$document_surface_source"; then
  echo "document-surface-boundary-check: format engines must remain outside the KDV presentation surface" >&2
  exit 1
fi

if grep -R -n -E 'struct[[:space:]]+Grid(Cell|Layout|Viewport|Selection|HitTest)|fn[[:space:]]+(hit_test|plan_grid_layout|navigate_selection)' "$document_surface_source"; then
  echo "document-surface-boundary-check: KDV document surface must not duplicate KUC grid geometry or interaction" >&2
  exit 1
fi

kuc_core_source_root="$(resolve_cargo_package_root katana-ui-core registry+ "$kuc_version")"

if [[ ! -f "$kuc_core_source_root/Cargo.toml" ]]; then
  echo "document-surface-boundary-check: registry katana-ui-core v$kuc_version source is unavailable" >&2
  exit 1
fi

kuc_manifest="$kuc_core_source_root/Cargo.toml"
if ! grep -q '^raster-host[[:space:]]*=' "$kuc_manifest" || \
   ! grep -q '^pub mod raster_host;' "$kuc_core_source_root/src/lib.rs"; then
  echo "document-surface-boundary-check: KUC v$kuc_version must expose the public raster-host API" >&2
  exit 1
fi

kuc_tree="$(resolve_cargo_package_tree katana-ui-core registry+ "$kuc_version")"
# KUC の任意 backend は未有効化でもソースに存在するため、解決済み依存グラフで判定する。
if printf '%s\n' "$kuc_tree" | grep -E "$vendor_pattern"; then
  echo "document-surface-boundary-check: vendor runtime dependency leaked into katana-ui-core" >&2
  exit 1
fi

check_kuc_core_semantic_boundary "katana-ui-core" "$kuc_core_source_root"
check_file_tree_facade_contract_for_root "katana-ui-core" "$kuc_core_source_root"

if [[ -f "$embedded_kuc_root/Cargo.toml" ]]; then
  check_embedded_kuc_source_boundary "embedded KDV crates/katana-ui-core" "$embedded_kuc_root"
  if grep -R -q 'pub struct FileTree' "$embedded_kuc_root/src" 2>/dev/null; then
    check_file_tree_facade_contract_for_root "embedded KDV crates/katana-ui-core" "$embedded_kuc_root"
  fi
fi

for package_root in "${neutral_package_roots[@]}"; do
  for target in build.rs examples benches; do
    path="$package_root/$target"
    if [[ -e "$path" ]]; then
      neutral_extra_roots+=("$path")
    fi
  done
done

matches="$(
  find "${neutral_source_roots[@]}" "${neutral_extra_roots[@]}" \
    -type f \
    \( -name '*.rs' -o -name 'Cargo.toml' \) \
    ! -name '*tests.rs' \
    ! -path '*/tests/*' \
    -print0 \
    | xargs -0 grep -n -E "$source_pattern" || true
)"

if [[ -n "$matches" ]]; then
  printf '%s\n' "$matches"
  echo "document-surface-boundary-check: vendor runtime source reference leaked into KDV/KUC neutral implementation" >&2
  exit 1
fi
