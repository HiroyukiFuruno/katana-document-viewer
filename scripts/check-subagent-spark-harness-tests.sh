#!/usr/bin/env bash
set -euo pipefail

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
readonly HARNESS_SCRIPT="${SCRIPT_DIR}/check-subagent-spark-harness.sh"
readonly AGENT_ID="019e7c36-0a98-79b2-8b2e-bebe22223877"

source "${SCRIPT_DIR}/subagent-spark-harness-mutation-fixtures.sh"

expect_pass() {
  local workspace
  workspace="$(mktemp -d)"
  trap 'rm -rf "$workspace"' RETURN

  write_workspace "$workspace" "$(line_with_payload "/" "$(valid_payload)")"
  run_harness "$workspace" || fail_test "valid subagent evidence should pass"
}

expect_pass_with_inherited_git_dir() {
  local workspace
  workspace="$(mktemp -d)"
  trap 'rm -rf "$workspace"' RETURN

  write_workspace "$workspace" "$(line_with_payload "/" "$(valid_payload)")"
  run_harness_with_inherited_git_dir "$workspace" || \
    fail_test "valid subagent evidence should pass from a Git hook environment"
}

expect_explicit_luna_policy_passes() {
  local workspace level payload
  workspace="$(mktemp -d)"
  trap 'rm -rf "$workspace"' RETURN
  for level in none low medium; do
    payload="$(valid_payload)"
    payload="${payload/gpt-5.3-codex-spark/gpt-6-luna}"
    payload="${payload/medium/$level}"
    write_workspace "$workspace" "$(line_with_payload "/" "$payload")"
    printf '%s\n' '- 許可model: `gpt-6-luna` / reasoning: `none` / `low` / `medium`。' \
      >>"${workspace}/.codex/workflows/subagent-spark-policy.md"
    run_harness "$workspace" || fail_test "explicit Luna policy/$level should pass"
  done
}

expect_luna_policy_still_rejects_invalid_evidence() {
  local workspace payload
  workspace="$(mktemp -d)"
  trap 'rm -rf "$workspace"' RETURN
  payload="${1/gpt-5.3-codex-spark/gpt-6-luna}"
  write_workspace "$workspace" "$(line_with_payload "/" "$payload")"
  printf '%s\n' '- 許可model: `gpt-6-luna` / reasoning: `none` / `low` / `medium`。' \
    >>"${workspace}/.codex/workflows/subagent-spark-policy.md"
  if run_harness "$workspace"; then
    fail_test "Luna evidence with $2 should fail"
  fi
  grep -Fq -- "$3" "${workspace}/stderr" || fail_test "Luna evidence should explain $3"
}

expect_machine_readable_search_results() (
  local workspace actual expected index
  workspace="$(mktemp -d)"
  trap 'rm -rf "$workspace"' EXIT
  source "${SCRIPT_DIR}/subagent-spark-harness-lib.sh"
  mkdir -p "$workspace/openspec/changes/first" \
    "$workspace/openspec/changes/second" "$workspace/openspec/changes/archive/old"
  for actual in first second archive/old; do
    : >"$workspace/openspec/changes/$actual/tasks.md"
    : >"$workspace/openspec/changes/$actual/handoff.md"
  done
  cd "$workspace"
  actual="$(list_change_files)"
  expected=$'openspec/changes/first/handoff.md\nopenspec/changes/first/tasks.md\nopenspec/changes/second/handoff.md\nopenspec/changes/second/tasks.md'
  [[ "$actual" == "$expected" ]] || fail_test "machine-readable search must preserve full paths and exclude archive"
  expected=""
  for ((index = 1; index <= 60; index++)); do
    printf 'evidence %s\n' "$index" >> evidence.md
    expected="${expected}${index}:evidence ${index}"$'\n'
  done
  actual="$(match_evidence_lines '^evidence' evidence.md)"
  [[ "$actual" == "${expected%$'\n'}" ]] || fail_test "machine-readable evidence must preserve every line and line number"
  if command -v rtk >/dev/null 2>&1; then
    mkdir bin
    for actual in find grep sort; do
      ln -s "$(command -v "$actual")" "bin/$actual"
    done
    # wrapperがPATHから実体を探索する環境でも、rgだけを除外する。
    local rtk_path
    rtk_path="$(command -v rtk)"
    if [[ "$(head -c 2 "$rtk_path")" == '#!' ]]; then
      rtk_path="$(type -aP rtk | tail -n 1)"
    fi
    ln -s "$rtk_path" bin/rtk
    (
      PATH="$workspace/bin"
      [[ "$(list_change_files)" == $'openspec/changes/first/handoff.md\nopenspec/changes/first/tasks.md\nopenspec/changes/second/handoff.md\nopenspec/changes/second/tasks.md' ]] || fail_test "RTK without external rg must retain the existing find fallback"
      [[ "$(match_evidence_lines '^evidence' evidence.md)" == "${expected%$'\n'}" ]] || fail_test "RTK without external rg must retain every grep evidence line"
    )
  fi
)

expect_machine_readable_search_results
expect_pass
expect_pass_with_inherited_git_dir
expect_explicit_luna_policy_passes
expect_failure "Luna without explicit repository policy" \
  "$(line_with_payload "/" "$(valid_payload | sed 's/gpt-5.3-codex-spark/gpt-6-luna/')")" \
  "modelは gpt-5.3-codex-spark"
expect_luna_policy_still_rejects_invalid_evidence \
  "$(valid_payload | sed 's/medium/high/')" "unsupported reasoning" "reasoningは medium"
expect_luna_policy_still_rejects_invalid_evidence \
  "$(valid_payload | sed 's/medium/low` \/ reasoning: `medium/')" "contradictory reasoning" "reasoningは medium"
expect_luna_policy_still_rejects_invalid_evidence \
  "$(valid_payload | sed 's/agent: `[^`]*` \/ //')" "missing id" "実行agent id"
expect_luna_policy_still_rejects_invalid_evidence \
  "$(valid_payload | sed 's/ \/ verify: `[^`]*`//')" "missing verification" "verify:"
expect_luna_policy_still_rejects_invalid_evidence \
  "$(valid_payload | sed 's/ \/ close: `[^`]*`//')" "missing close" "close:"
expect_failure "missing agent id" \
  "$(line_with_payload "/" 'model: `gpt-5.3-codex-spark` / reasoning: `medium` / file: `dummy` / command: `multi_agent_v1.spawn_agent`')" \
  "実行agent id"
expect_failure "missing Spark model" \
  "$(line_with_payload "/" "$(printf 'agent: `%s` / note: `gpt-5.3-codex-spark` / reasoning: `medium` / file: `dummy` / command: `multi_agent_v1.spawn_agent`' "$AGENT_ID")")" \
  "modelは gpt-5.3-codex-spark"
expect_failure "contradictory Spark model" \
  "$(line_with_payload "/" "$(printf 'agent: `%s` / model: `gpt-5.3-codex` / model: `gpt-5.3-codex-spark` / reasoning: `medium` / file: `dummy` / command: `multi_agent_v1.spawn_agent`' "$AGENT_ID")")" \
  "modelは gpt-5.3-codex-spark"
expect_failure "missing reasoning" \
  "$(line_with_payload "/" "$(printf 'agent: `%s` / model: `gpt-5.3-codex-spark` / note: reasoning `medium` / file: `dummy` / command: `multi_agent_v1.spawn_agent`' "$AGENT_ID")")" \
  "reasoningは medium"
expect_failure "contradictory reasoning" \
  "$(line_with_payload "/" "$(printf 'agent: `%s` / model: `gpt-5.3-codex-spark` / reasoning: `high` / reasoning: `medium` / file: `dummy` / command: `multi_agent_v1.spawn_agent`' "$AGENT_ID")")" \
  "reasoningは medium"
expect_failure "missing file" \
  "$(line_with_payload "/" "$(printf 'agent: `%s` / model: `gpt-5.3-codex-spark` / reasoning: `medium`' "$AGENT_ID")")" \
  "file: フィールドは1件以上必須です。"
expect_failure "missing spawn command" \
  "$(line_with_payload "/" "$(printf 'agent: `%s` / model: `gpt-5.3-codex-spark` / reasoning: `medium` / file: `dummy`' "$AGENT_ID")")" \
  "commandは"
expect_failure "wrong spawn command" \
  "$(line_with_payload "/" "$(printf 'agent: `%s` / model: `gpt-5.3-codex-spark` / reasoning: `medium` / file: `dummy` / command: `rtk just check`' "$AGENT_ID")")" \
  "commandは"
expect_failure "spawn token outside command field" \
  "$(line_with_payload "/" "$(printf 'agent: `%s` / model: `gpt-5.3-codex-spark` / reasoning: `medium` / file: `dummy` / note: `multi_agent_v1.spawn_agent` / command: `rtk just check`' "$AGENT_ID")")" \
  "commandは"
expect_failure "missing file reference" \
  "$(line_with_payload "/" "$(printf 'agent: `%s` / model: `gpt-5.3-codex-spark` / reasoning: `medium` / file: `missing-file` / command: `multi_agent_v1.spawn_agent` / verify: `rtk just check-subagent-harness`' "$AGENT_ID")")" \
  "file参照が存在しません"
expect_failure "unfinished subagent task without reasoning" \
  "$(line_with_payload " " "$(printf 'agent: `%s` / model: `gpt-5.3-codex-spark` / file: `dummy` / command: `multi_agent_v1.spawn_agent`' "$AGENT_ID")")" \
  "reasoningは medium"
expect_failure "optional OpenSpec task term" \
  "$(printf '%s\n%s' "$(line_with_payload "/" "$(valid_payload)")" '- [/] subagentを使う場合は任意でよい。')" \
  "forbidden optional subagent policy term"
expect_failure "optional OpenSpec task term with Japanese comma" \
  "$(printf '%s\n%s' "$(line_with_payload "/" "$(valid_payload)")" '- [/] サブエージェントは、必要なら使う。')" \
  "forbidden optional subagent policy term"
expect_mutated_failure "just check without harness dependency" "just check must include check-subagent-harness" "drop-check-dependency"
expect_mutated_failure "failure-hidden harness command" "check-subagent-harness must run scripts/check-subagent-spark-harness.sh" "hide-main-command-failure"
expect_mutated_failure "CI step with wrong command" "CI must run just check-subagent-harness" "skip-ci-command"
expect_mutated_failure "conditional Spark policy term" "forbidden optional subagent policy term" "optional-policy-term"
echo "check-subagent-spark-harness-tests: ok"
