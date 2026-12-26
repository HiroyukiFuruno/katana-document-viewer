#!/usr/bin/env bash

should_check_external_policy() {
  local mode="$1"
  local global_agents_file="$2"
  local task_delegation_skill_file="$3"

  case "$mode" in
    1)
      return 0
      ;;
    0)
      return 1
      ;;
    auto)
      [[ -f "$global_agents_file" && -f "$task_delegation_skill_file" ]]
      return
      ;;
    *)
      fail_fast "KDV_SUBAGENT_HARNESS_CHECK_EXTERNAL" \
        "allowed values are auto, 0, or 1."
      ;;
  esac
}

check_required_terms() {
  local file="$1"
  shift
  local source
  local term

  source="$(<"$file")"
  for term in "$@"; do
    if [[ "$source" != *"$term"* ]]; then
      fail_fast "${file}" "required subagent / Spark policy term is missing: ${term}"
    fi
  done
}

check_reasoning_medium_policy() {
  local file="$1"

  if ! grep -Eq 'reasoning[^`[:cntrl:]]*`medium`' "$file"; then
    fail_fast "$file" \
      'required subagent / Spark policy term is missing: reasoning `medium`'
  fi
}

check_main_orchestrator_policy() {
  local file="$1"

  if ! grep -Eq 'main[[:space:]]+(agent|Codex)[^[:cntrl:]]*設計[^[:cntrl:]]*統合' "$file"; then
    fail_fast "$file" \
      "required subagent / Spark policy term is missing: main agent/Codex must own design and integration."
  fi
}

check_external_delegation_policy() {
  local file="$1"

  check_required_terms "$file" \
    "$MODEL_TOKEN" \
    "分離できる実装・調査" \
    "親モデル継承" \
    "省略しない" \
    "単純な一手作業" \
    "直列のクリティカルパス" \
    "書き込み範囲を明示できない"

  if ! grep -Eq '(原則[[:space:]]+subagent|既定で許可)' "$file"; then
    fail_fast "$file" \
      "required subagent / Spark policy term is missing: proactive subagent delegation."
  fi

  if ! grep -Eq 'ユーザー[^[:cntrl:]]*(禁止|使わない)' "$file"; then
    fail_fast "$file" \
      "required subagent / Spark policy term is missing: user prohibition exception."
  fi

  if ! grep -Eq '(subagent[^[:cntrl:]]*分離できる実装・調査|分離できる実装・調査[^[:cntrl:]]*subagent)' "$file"; then
    fail_fast "$file" \
      "required subagent / Spark policy term is missing: delegable work ownership."
  fi

  check_reasoning_medium_policy "$file"
  check_main_orchestrator_policy "$file"
}

normalize_policy_text() {
  local source="$1"

  printf '%s' "$source" | tr '[:upper:]' '[:lower:]' | tr -d '[:punct:]'
}

check_forbidden_terms_absent() {
  local file="$1"
  shift
  local source terms normalized_source normalized_terms normalized_term

  source="$(<"$file")"
  normalized_source="$(normalize_policy_text "$source")"
  # 固定語は1行1件。改行を残す従来の正規化をまとめ、語ごとのプロセス起動を避ける。
  printf -v terms '%s\n' "$@"
  normalized_terms="$(normalize_policy_text "$terms")"
  while IFS= read -r normalized_term; do
    if [[ "$normalized_source" == *"$normalized_term"* ]]; then
      fail_fast "${file}" "forbidden optional subagent policy term is present: $1"
    fi
    shift
  done <<<"$normalized_terms"
  [[ $# -eq 0 ]] || fail_fast "$file" "policy term normalization changed the number of terms"
}
