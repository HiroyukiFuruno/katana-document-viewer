#!/usr/bin/env bash
set -euo pipefail

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
readonly HARNESS_SCRIPT="${SCRIPT_DIR}/check-subagent-spark-harness.sh"
readonly AGENT_ID="019e7c36-0a98-79b2-8b2e-bebe22223877"

fail_test() {
  printf 'FAIL: %s\n' "$1" >&2
  exit 1
}

line_with_payload() {
  local marker="$1"
  local payload="$2"

  printf -- '- [%s] subagent証跡を残す。証跡: %s\n' "$marker" "$payload"
}

valid_payload() {
  printf 'agent: `%s` / model: `gpt-5.3-codex-spark` / reasoning: `medium` / file: `dummy` / command: `multi_agent_v1.spawn_agent` / verify: `rtk just check-subagent-harness` / close: `multi_agent_v1.close_agent`' "$AGENT_ID"
}

write_workspace() {
  local workspace="$1"
  local evidence="$2"

  mkdir -p \
    "${workspace}/.codex/workflows" \
    "${workspace}/.github/workflows" \
    "${workspace}/openspec/changes/subagent-harness"
  : >"${workspace}/dummy"
  cat >"${workspace}/Justfile" <<'JUSTFILE'
check: check-subagent-harness

check-subagent-harness:
    bash scripts/check-subagent-spark-harness.sh
    bash scripts/check-subagent-spark-harness-tests.sh
    bash scripts/check-subagent-spark-harness-edge-tests.sh
    bash scripts/check-subagent-spark-harness-policy-tests.sh
    bash scripts/check-subagent-spark-harness-change-tests.sh
    bash scripts/check-subagent-spark-harness-verify-tests.sh
    bash scripts/check-subagent-spark-harness-coverage-tests.sh
    bash scripts/check-subagent-spark-harness-ci-tests.sh
    bash scripts/check-subagent-spark-harness-diff-tests.sh
JUSTFILE

  cat >"${workspace}/.github/workflows/test-and-build.yml" <<'WORKFLOW'
name: test
jobs:
  test:
    steps:
      - name: Run subagent/Spark harness check
        run: just check-subagent-harness
WORKFLOW

  cat >"${workspace}/.codex/workflows/subagent-spark-policy.md" <<'POLICY'
- 許可済みの作業で、分離できる実装・調査は原則 subagent へ移譲する。
- 作業済みactive tasks.mdには少なくとも1件のsubagent / Spark証跡を残す。
- subagent は `gpt-5.3-codex-spark` / reasoning `medium` を明示する。
- OpenSpec証跡には `file:` と command: `multi_agent_v1.spawn_agent` と close: `multi_agent_v1.close_agent` を残し、検証コマンドは `verify:` に分ける。
- 移譲 / 委譲 / worker / explorer も subagent証跡の対象にする。
- 作業済みactive `tasks.md` は `<!-- subagent-spark-harness-strict-start -->` 以降の作業行に `証跡:` または `delegation-exception:` を必須化する。
- 親モデル継承や `fork_context` 制約を理由に、model / reasoning の明示を省略しない。
- 例外は、単純な一手作業、直列のクリティカルパス、書き込み範囲を明示できない作業、ユーザーがsubagent利用を禁止した場合に限る。main agent は設計、計画、レビュー、統合判断、ユーザー対話を担当する。subagent には分離できる実装・調査を渡し、同じファイルや同じ責務を重ねない。完了済み subagent は速やかに閉じ、新しい並列作業の枠を塞がない。
- `delegation-exception:` は許可済みの例外理由だけを受け付ける。
- OpenSpec証跡には `model:` と `reasoning:` を残す。
POLICY

  printf '%s\n%s\n' '<!-- subagent-spark-harness-strict-start -->' "$evidence" >"${workspace}/openspec/changes/subagent-harness/tasks.md"
  printf -- '- [/] handoff証跡を残す。証跡: %s\n' "$(valid_payload)" >"${workspace}/openspec/changes/subagent-harness/handoff.md"
}

run_harness() {
  local workspace="$1"
  KDV_SUBAGENT_HARNESS_WORKSPACE_DIR="$workspace" \
    KDV_SUBAGENT_HARNESS_CHECK_EXTERNAL=0 \
    bash "$HARNESS_SCRIPT" >"${workspace}/stdout" 2>"${workspace}/stderr"
}

run_harness_with_inherited_git_dir() {
  local workspace="$1"
  local git_dir
  git_dir="$(git rev-parse --git-dir)"

  GIT_DIR="$git_dir" \
    KDV_SUBAGENT_HARNESS_WORKSPACE_DIR="$workspace" \
    KDV_SUBAGENT_HARNESS_CHECK_EXTERNAL=0 \
    bash "$HARNESS_SCRIPT" >"${workspace}/stdout" 2>"${workspace}/stderr"
}

expect_failure() {
  local label="$1"
  local evidence="$2"
  local expected="$3"
  local workspace
  workspace="$(mktemp -d)"
  trap 'rm -rf "$workspace"' RETURN

  write_workspace "$workspace" "$evidence"

  if run_harness "$workspace"; then
    fail_test "${label} should fail"
  fi

  if ! grep -Fq -- "$expected" "${workspace}/stderr"; then
    fail_test "${label} should explain ${expected}"
  fi
}

apply_mutation() {
  local workspace="$1"
  local mutation="$2"

  case "$mutation" in
    drop-check-dependency)
      sed -i.bak 's/check: check-subagent-harness/check: fmt-check/' \
    "${workspace}/Justfile"
      ;;
    hide-main-command-failure)
      sed -i.bak 's/^    bash scripts\/check-subagent-spark-harness.sh/    bash scripts\/check-subagent-spark-harness.sh || true/' "${workspace}/Justfile"
      ;;
    skip-ci-command)
      sed -i.bak 's/run: just check-subagent-harness/run: echo skipped/' "${workspace}/.github/workflows/test-and-build.yml"
      ;;
    optional-policy-term)
      printf '%s\n' '- Sparkを使うならmodel指定すればよい。' \
        >>"${workspace}/.codex/workflows/subagent-spark-policy.md"
      ;;
    *)
      fail_test "unknown mutation: ${mutation}"
      ;;
  esac
}

expect_mutated_failure() {
  local label="$1"
  local expected="$2"
  local mutation="$3"
  local workspace
  workspace="$(mktemp -d)"
  trap 'rm -rf "$workspace"' RETURN

  write_workspace "$workspace" "$(line_with_payload "/" "$(valid_payload)")"
  apply_mutation "$workspace" "$mutation"

  if run_harness "$workspace"; then
    fail_test "${label} should fail"
  fi

  if ! grep -Fq -- "$expected" "${workspace}/stderr"; then
    fail_test "${label} should explain ${expected}"
  fi
}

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
