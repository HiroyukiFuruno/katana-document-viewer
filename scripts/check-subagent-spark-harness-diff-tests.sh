#!/usr/bin/env bash
set -euo pipefail

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
readonly HARNESS_SCRIPT="${SCRIPT_DIR}/check-subagent-spark-harness.sh"
readonly AGENT_ID="019e7c36-0a98-79b2-8b2e-bebe22223877"

source "${SCRIPT_DIR}/subagent-spark-harness-git-fixtures.sh"

expect_failure() {
  local label="$1"
  local payload="$2"
  local mutate_command="$3"
  local expected="$4"
  local workspace
  workspace="$(mktemp -d)"
  trap "rm -rf '$workspace'" RETURN

  write_workspace "$workspace" "$payload"
  commit_workspace "$workspace"
  bash -c "$mutate_command" bash "$workspace"

  if run_harness "$workspace"; then
    fail_test "${label} should fail"
  fi

  if ! grep -Fq -- "$expected" "${workspace}/stderr"; then
    fail_test "${label} should explain ${expected}"
  fi
}

expect_pass() {
  local label="$1"
  local payload="$2"
  local mutate_command="$3"
  local workspace
  workspace="$(mktemp -d)"
  trap "rm -rf '$workspace'" RETURN

  write_workspace "$workspace" "$payload"
  commit_workspace "$workspace"
  bash -c "$mutate_command" bash "$workspace"
  run_harness "$workspace" || fail_test "${label} should pass"
}

expect_exception_pass() {
  local workspace
  workspace="$(mktemp -d)"
  trap "rm -rf '$workspace'" RETURN

  write_workspace "$workspace" "$(payload_with_file 'dummy')"
  commit_workspace "$workspace"
  printf '%s\n%s\n' \
    '<!-- subagent-spark-harness-strict-start -->' \
    '- [x] main agentで直列作業を行う。delegation-exception: `ユーザーがsubagent利用を禁止` / file: `scripts/subagent-spark-harness-verify.sh`' \
    >"${workspace}/openspec/changes/subagent-diff/tasks.md"
  printf '# changed\n' >>"${workspace}/scripts/subagent-spark-harness-verify.sh"
  run_harness "$workspace" || fail_test "changed harness file with allowed exception should pass"
}

expect_pass \
  "changed harness file with evidence" \
  "$(payload_with_file 'scripts/subagent-spark-harness-verify.sh')" \
  'printf "# changed\n" >>"$1/scripts/subagent-spark-harness-verify.sh"'
expect_exception_pass
expect_pass \
  "both changed harness paths have exact references" \
  "$(payload_with_file './scripts/subagent-spark-harness-verify.sh')"' / file: `scripts/subagent-spark-harness-extra.sh`' \
  'printf "# changed\n" >>"$1/scripts/subagent-spark-harness-verify.sh"; touch "$1/scripts/subagent-spark-harness-extra.sh"'
expect_failure \
  "one file cannot cover a second changed file with the same basename" \
  "$(payload_with_file 'scripts/nested/subagent-spark-harness-verify.sh')" \
  'mkdir -p "$1/scripts/nested"; touch "$1/scripts/nested/subagent-spark-harness-verify.sh"; printf "# changed\n" >>"$1/scripts/subagent-spark-harness-verify.sh"' \
  "FAIL: scripts/subagent-spark-harness-verify.sh"
expect_pass \
  "changed non-harness file without evidence" \
  "$(payload_with_file 'dummy')" \
  'printf "changed\n" >>"$1/README.md"'
expect_failure \
  "changed harness file without file evidence" \
  "$(payload_with_file 'dummy')" \
  'printf "# changed\n" >>"$1/scripts/subagent-spark-harness-verify.sh"' \
  "変更されたsubagent / Sparkハーネス関連ファイル"
expect_failure \
  "changed nested harness file without file evidence" \
  "$(payload_with_file 'dummy')" \
  'mkdir -p "$1/scripts/nested"; printf "# changed\n" >"$1/scripts/nested/subagent-spark-harness-extra.sh"' \
  "変更されたsubagent / Sparkハーネス関連ファイル"
expect_failure \
  "changed deeply nested harness file without file evidence" \
  "$(payload_with_file 'dummy')" \
  'mkdir -p "$1/scripts/vendor/internal"; printf "# changed\n" >"$1/scripts/vendor/internal/subagent-spark-harness-extra.sh"' \
  "変更されたsubagent / Sparkハーネス関連ファイル"
expect_pass \
  "changed nested harness file with evidence" \
  "$(payload_with_file 'scripts/nested/subagent-spark-harness-extra.sh')" \
  'mkdir -p "$1/scripts/nested"; printf "# changed\n" >"$1/scripts/nested/subagent-spark-harness-extra.sh"'
expect_pass \
  "changed deeply nested harness file with evidence" \
  "$(payload_with_file 'scripts/vendor/internal/subagent-spark-harness-extra.sh')" \
  'mkdir -p "$1/scripts/vendor/internal"; printf "# changed\n" >"$1/scripts/vendor/internal/subagent-spark-harness-extra.sh"'
expect_failure \
  "invalid dot file reference" \
  "$(payload_with_file '.')" \
  ':' \
  "file参照が不正"
expect_failure \
  "invalid url file reference" \
  "$(payload_with_file 'https://example.invalid/file')" \
  ':' \
  "file参照が不正"
expect_failure \
  "empty rtk verify command" \
  "$(payload_with_file 'dummy' 'rtk ')" \
  ':' \
  "verifyは rtk で始まる再現可能"

echo "check-subagent-spark-harness-diff-tests: ok"
