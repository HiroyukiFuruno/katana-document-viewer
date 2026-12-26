#!/usr/bin/env bash

run_sort() {
  if command -v rtk >/dev/null 2>&1; then
    rtk proxy sort
    return
  fi

  sort
}

list_change_files() {
  if command -v rtk >/dev/null 2>&1 && command -v rg >/dev/null 2>&1; then
    # 後続検査が読むパスは、表示用の省略・グループ化を経由させない。
    rtk proxy rg --files openspec/changes \
      -g 'openspec/changes/**/tasks.md' \
      -g 'openspec/changes/**/handoff.md' \
      -g '!openspec/changes/archive/**' \
      | run_sort
    return
  fi

  if command -v rg >/dev/null 2>&1; then
    rg --files openspec/changes \
      -g 'openspec/changes/**/tasks.md' \
      -g 'openspec/changes/**/handoff.md' \
      -g '!openspec/changes/archive/**' \
      | run_sort
    return
  fi

  find openspec/changes \
    -path 'openspec/changes/archive' -prune -o \
    \( -name tasks.md -o -name handoff.md \) -print \
    | run_sort
}

match_evidence_lines() {
  local pattern="$1"
  local file="$2"

  if command -v rtk >/dev/null 2>&1 && command -v rg >/dev/null 2>&1; then
    # 証跡の省略は検査漏れになるため、行番号と全行をそのまま渡す。
    rtk proxy rg -n --no-filename "${pattern}" "$file" || true
    return
  fi

  if command -v rg >/dev/null 2>&1; then
    rg -n --no-filename "${pattern}" "$file" || true
    return
  fi

  grep -En "${pattern}" "$file" || true
}

fail_fast() {
  printf 'FAIL: %s\n' "$1" >&2
  printf '  %s\n' "$2" >&2
  exit 1
}

extract_backtick_field_values() {
  local field="$1"
  local payload="$2"
  local rest="$payload"
  local pattern

  pattern="${field}:[[:space:]]*\`([^\`]*)\`"
  while [[ "$rest" =~ $pattern ]]; do
    printf '%s\n' "${BASH_REMATCH[1]}"
    rest="${rest#*"${BASH_REMATCH[0]}"}"
  done
}

payload_has_exact_backtick_field_value() {
  local field="$1" expected="$2" payload="$3" value

  while IFS= read -r value; do
    if [[ "$value" == "$expected" ]]; then
      return 0
    fi
  done < <(extract_backtick_field_values "$field" "$payload")

  return 1
}

payload_has_only_exact_backtick_field_value() {
  local field="$1" expected="$2" payload="$3" value found=0

  while IFS= read -r value; do
    found=1
    [[ "$value" == "$expected" ]] || return 1
  done < <(extract_backtick_field_values "$field" "$payload")

  [[ "$found" -eq 1 ]]
}

validate_file_references() {
  local workspace_dir="$1"
  local context="$2"
  local payload="$3"
  local file_ref
  local resolved_path

  while IFS= read -r file_ref; do
    case "$file_ref" in
      "" | "." | "./" | ".." | "../" | *"://"*)
        fail_fast "$context" "subagent / Spark証跡のfile参照が不正です: ${file_ref}"
        ;;
    esac

    if [[ "$file_ref" = /* ]]; then
      resolved_path="$file_ref"
    else
      resolved_path="${workspace_dir}/${file_ref}"
    fi

    if [[ ! -e "$resolved_path" ]]; then
      fail_fast "$context" "subagent / Spark証跡のfile参照が存在しません: ${file_ref}"
    fi
  done < <(extract_backtick_field_values "file" "$payload")
}

source "$(dirname "${BASH_SOURCE[0]}")/subagent-spark-harness-external-policy.sh"

recipe_contains_command() {
  local file="$1"
  local recipe="$2"
  local command="$3"

  awk -v recipe="${recipe}:" -v command="$command" '
    $0 == recipe { in_recipe = 1; next }
    in_recipe && $0 ~ /^[^[:space:]#]/ { exit 1 }
    in_recipe {
      line = $0
      sub(/^[[:space:]]+/, "", line)
      if (line ~ /^#/) next
      sub(/^[@-]+[[:space:]]*/, "", line)
      if (line == command) { found = 1; exit 0 }
    }
    END { if (!found) exit 1 }
  ' "$file"
}
