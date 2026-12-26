#!/usr/bin/env bash
set -euo pipefail

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
readonly HARNESS_SCRIPT="${SCRIPT_DIR}/check-subagent-spark-harness.sh"
readonly AGENT_ID="019e7c36-0a98-79b2-8b2e-bebe22223877"

source "${SCRIPT_DIR}/subagent-spark-harness-policy-fixtures.sh"

expect_last_normalized_term_to_fail() {
  local workspace
  workspace="$(mktemp -d)"
  trap "rm -rf '$workspace'" RETURN
  printf '%s\n' 'ユーザーが指定した ROUTING' >"${workspace}/terms"
  if (
    source "${SCRIPT_DIR}/subagent-spark-harness-lib.sh"
    check_forbidden_terms_absent "${workspace}/terms" 'unrelated' 'ユーザーが指定した rout-ing'
  ) 2>"${workspace}/stderr"; then
    fail_test "last forbidden term must be checked after normalization"
  fi
  grep -Fq 'forbidden optional subagent policy term is present: ユーザーが指定した rout-ing' "${workspace}/stderr"
}

expect_last_normalized_term_to_fail

expect_missing_policy_test_command_fails() {
  local workspace
  workspace="$(mktemp -d)"
  trap 'rm -rf "$workspace"' RETURN

  write_workspace "$workspace"
  sed -i.bak '/check-subagent-spark-harness-policy-tests.sh/d' \
    "${workspace}/Justfile"

  if run_harness "$workspace"; then
    fail_test "missing policy test command should fail"
  fi

  if ! grep -Fq -- "check-subagent-spark-harness-policy-tests.sh" \
    "${workspace}/stderr"; then
    fail_test "missing policy test command should explain recipe gap"
  fi
}

expect_legacy_external_reasoning_phrase_passes() {
  local workspace
  workspace="$(mktemp -d)"
  trap 'rm -rf "$workspace"' RETURN

  write_workspace "$workspace"
  write_external_policy "$workspace" \
    "subagent には分離できる実装・調査を渡す。"
  sed -i.bak \
    's/reasoning は `medium` を基準に作業内容に応じて調整する/reasoning `medium` を明示する/' \
    "${workspace}/home/.codex/AGENTS.md"

  run_harness_with_external_policy "$workspace" || \
    fail_test "legacy external reasoning phrase should pass"
}

expect_missing_external_reasoning_policy_fails() {
  local workspace
  workspace="$(mktemp -d)"
  trap 'rm -rf "$workspace"' RETURN

  write_workspace "$workspace"
  write_external_policy "$workspace" \
    "subagent には分離できる実装・調査を渡す。"
  sed -i.bak '/reasoning は `medium` を基準/d' \
    "${workspace}/home/.codex/AGENTS.md"

  if run_harness_with_external_policy "$workspace"; then
    fail_test "missing external reasoning policy should fail"
  fi

  if ! grep -Fq -- 'reasoning `medium`' "${workspace}/stderr"; then
    fail_test "missing external reasoning policy should explain reasoning baseline"
  fi
}

expect_legacy_external_main_role_phrase_passes() {
  local workspace
  workspace="$(mktemp -d)"
  trap 'rm -rf "$workspace"' RETURN

  write_workspace "$workspace"
  write_external_policy "$workspace" \
    "subagent には分離できる実装・調査を渡す。"
  sed -i.bak 's/main Codex/main agent/' \
    "${workspace}/home/.codex/AGENTS.md"

  run_harness_with_external_policy "$workspace" || \
    fail_test "legacy external main role phrase should pass"
}

expect_missing_external_main_role_fails() {
  local workspace
  workspace="$(mktemp -d)"
  trap 'rm -rf "$workspace"' RETURN

  write_workspace "$workspace"
  write_external_policy "$workspace" \
    "subagent には分離できる実装・調査を渡す。"
  sed -i.bak '/main Codex は設計/d' \
    "${workspace}/home/.codex/AGENTS.md"

  if run_harness_with_external_policy "$workspace"; then
    fail_test "missing external main role should fail"
  fi

  if ! grep -Fq -- 'main agent/Codex must own design and integration.' \
    "${workspace}/stderr"; then
    fail_test "missing external main role should explain orchestrator ownership"
  fi
}

expect_missing_external_cleanup_policy_fails() {
  local workspace
  workspace="$(mktemp -d)"
  trap 'rm -rf "$workspace"' RETURN

  write_workspace "$workspace"
  write_external_policy "$workspace" \
    "subagent には分離できる実装・調査を渡す。"
  sed -i.bak '/完了済み subagent/d' \
    "${workspace}/home/.codex/AGENTS.md"

  if run_harness_with_external_policy "$workspace"; then
    fail_test "missing external cleanup policy should fail"
  fi

  if ! grep -Fq -- '完了済み subagent' "${workspace}/stderr"; then
    fail_test "missing external cleanup policy should explain cleanup requirement"
  fi
}

expect_default_external_policy_is_opt_in() {
  local workspace
  workspace="$(mktemp -d)"
  trap 'rm -rf "$workspace"' RETURN

  write_workspace "$workspace"
  write_external_policy "$workspace" \
    "環境やAGENTSでSpark指定がある場合だけ、subagentは指定modelを使う。"

  run_harness_with_default_external_policy "$workspace" || \
    fail_test "default external policy check should be opt-in"
}

expect_conditional_external_skill_fails() {
  local workspace
  workspace="$(mktemp -d)"
  trap 'rm -rf "$workspace"' RETURN

  write_workspace "$workspace"
  write_external_policy "$workspace" \
    "環境やAGENTSでSpark指定がある場合だけ、subagentは指定modelを使う。"

  if run_harness_with_external_policy "$workspace"; then
    fail_test "conditional external skill should fail"
  fi

  if ! grep -Fq -- "環境やAGENTSでSpark指定がある場合" \
    "${workspace}/stderr"; then
    fail_test "conditional external skill should explain forbidden conditional term"
  fi
}

expect_pass
expect_policy_failure "missing exception rule" "例外は" "例外は"
expect_policy_failure "missing file reference mandate" "file:" "required subagent / Spark policy term is missing: file:"
expect_policy_failure "missing main role" "main agent は設計" "main agent は設計"
expect_policy_failure "missing subagent role" "subagent には" "subagent には分離できる実装・調査"
expect_policy_failure "missing cleanup rule" "完了済み subagent" "完了済み subagent"
expect_missing_policy_test_command_fails
expect_legacy_external_reasoning_phrase_passes
expect_missing_external_reasoning_policy_fails
expect_legacy_external_main_role_phrase_passes
expect_missing_external_main_role_fails
expect_missing_external_cleanup_policy_fails
expect_default_external_policy_is_opt_in
expect_conditional_external_skill_fails

echo "check-subagent-spark-harness-policy-tests: ok"
