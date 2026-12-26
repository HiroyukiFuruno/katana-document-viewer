#!/usr/bin/env bash
set -euo pipefail

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
readonly HARNESS_SCRIPT="${SCRIPT_DIR}/check-subagent-spark-harness.sh"
readonly AGENT_ID="019e7c36-0a98-79b2-8b2e-bebe22223877"

source "${SCRIPT_DIR}/subagent-spark-harness-coverage-fixtures.sh"

expect_pass_without_keyword() {
  local workspace
  workspace="$(mktemp -d)"
  trap "rm -rf '$workspace'" RETURN

  write_workspace "$workspace" \
    "- [/] 監査証跡を残す。証跡: $(valid_payload)"
  run_harness "$workspace" || fail_test "valid agent evidence should pass"
}

expect_agent_evidence_without_keyword_is_checked() {
  expect_failure \
    "agent evidence without subagent keyword" \
    "- [/] 監査証跡を残す。証跡: agent: \`${AGENT_ID}\` / model: \`gpt-5.3-codex-spark\` / file: \`dummy\` / command: \`multi_agent_v1.spawn_agent\` / verify: \`rtk just check-subagent-harness\` / close: \`multi_agent_v1.close_agent\`" \
    "reasoningは medium"
}

expect_active_tasks_without_evidence_fails() {
  expect_failure \
    "active tasks without subagent evidence" \
    "- [x] 実装を進める。" \
    "subagent / Spark証跡または許可済みdelegation-exception"
}

expect_active_tasks_with_allowed_exception_passes() {
  local workspace
  workspace="$(mktemp -d)"
  trap "rm -rf '$workspace'" RETURN

  write_workspace "$workspace" \
    '- [x] main agentで直列作業を行う。delegation-exception: `ユーザーがsubagent利用を禁止`'
  run_harness "$workspace" || fail_test "allowed active-task delegation exception should pass"
}

expect_strict_line_without_evidence_fails() {
  expect_failure \
    "strict completed task without evidence" \
    "- [/] 監査証跡を残す。証跡: $(valid_payload)
- [x] 追加実装を進める。" \
    "strict marker以降の作業行"
}
expect_strict_line_with_allowed_exception_passes() {
  local workspace
  workspace="$(mktemp -d)"
  trap "rm -rf '$workspace'" RETURN

  write_workspace "$workspace" \
    "- [/] 監査証跡を残す。証跡: $(valid_payload)
- [x] 直列作業を行う。delegation-exception: \`直列のクリティカルパス\` / 証跡: file: \`dummy\`"
  run_harness "$workspace" || fail_test "allowed delegation exception should pass"
}
expect_optional_delegation_regex_terms_fail() {
  local variant
  for variant in \
    "必要ならば subagent を使う" \
    "subagent は if required then 使う" \
    "必要な場合にはサブエージェントを使う"; do
    expect_failure \
      "optional delegation regex ${variant}" \
      "- [/] ${variant}。証跡: $(valid_payload)" \
      "forbidden optional subagent policy term"
  done
}
expect_started_change_without_handoff_fails() {
  local workspace
  workspace="$(mktemp -d)"
  trap "rm -rf '$workspace'" RETURN
  write_workspace "$workspace" "- [/] 監査証跡を残す。証跡: $(valid_payload)"
  mv "${workspace}/openspec/changes/subagent-coverage/handoff.md" \
    "${workspace}/openspec/changes/subagent-coverage/handoff.md.missing"
  if run_harness "$workspace"; then fail_test "started change without handoff should fail"; fi
  if ! grep -Fq -- "handoff.md" "${workspace}/stderr"; then
    fail_test "started change without handoff should explain handoff.md"
  fi
}
expect_non_task_handoff_command_only_evidence_is_checked() {
  local workspace
  workspace="$(mktemp -d)"
  trap "rm -rf '$workspace'" RETURN

  write_workspace "$workspace" \
    "- [/] 監査証跡を残す。証跡: $(valid_payload)"
  printf '%s\n' "- [/] subagent証跡記録。証跡: command: \`multi_agent_v1.spawn_agent\`" \
    >"${workspace}/openspec/changes/subagent-coverage/handoff.md"

  if run_harness "$workspace"; then
    fail_test "non-task handoff command-only evidence should fail"
  fi
  if ! grep -Fq -- "実行agent id" "${workspace}/stderr"; then
    fail_test "non-task handoff command-only evidence should explain agent id"
  fi
}

expect_generic_command_evidence_is_not_subagent_evidence() {
  local workspace
  workspace="$(mktemp -d)"
  trap "rm -rf '$workspace'" RETURN

  write_workspace "$workspace" \
    '- [/] main agentで検証する。delegation-exception: `ユーザーがsubagent利用を禁止`'
  printf '%s\n' '- 通常の検証結果。delegation-exception: `ユーザーがsubagent利用を禁止` / 証跡: command: `rtk just release-check`' \
    >"${workspace}/openspec/changes/subagent-coverage/handoff.md"

  if ! run_harness "$workspace"; then
    cat "${workspace}/stderr" >&2
    fail_test "generic command evidence should not be parsed as subagent evidence"
  fi
}

expect_unquoted_extra_command_field_fails() {
  expect_failure \
    "unquoted extra command field" \
    "- [/] subagent証跡に未引用commandを混ぜる。証跡: agent: \`${AGENT_ID}\` / model: \`gpt-5.3-codex-spark\` / reasoning: \`medium\` / file: \`dummy\` / command: rtk just check / command: \`multi_agent_v1.spawn_agent\` / verify: \`rtk just check-subagent-harness\` / close: \`multi_agent_v1.close_agent\`" \
    "command: は backtick付き"
}

expect_pass_without_keyword
expect_agent_evidence_without_keyword_is_checked
expect_active_tasks_without_evidence_fails
expect_active_tasks_with_allowed_exception_passes
expect_strict_line_without_evidence_fails
expect_strict_line_with_allowed_exception_passes
expect_optional_delegation_regex_terms_fail
expect_started_change_without_handoff_fails
expect_non_task_handoff_command_only_evidence_is_checked
expect_generic_command_evidence_is_not_subagent_evidence
expect_unquoted_extra_command_field_fails

echo "check-subagent-spark-harness-coverage-tests: ok"
