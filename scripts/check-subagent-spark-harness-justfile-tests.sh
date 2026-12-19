#!/usr/bin/env bash
set -euo pipefail

readonly SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "${SCRIPT_DIR}/subagent-spark-harness-diff.sh"

is_harness_owned_path Justfile
is_harness_owned_path just/quality.just
if is_harness_owned_path just/storybook-score.just; then
  printf '%s\n' 'unrelated Storybook recipes must not be treated as harness changes' >&2
  exit 1
fi

# Windows で標準出力が西欧の文字コードでも、日本語と改行を保持する。
fixture="$(mktemp -d)"
trap 'rm -f "$fixture/Justfile" "$fixture/output" "$fixture/error"; rmdir "$fixture"' EXIT
printf '# 日本語の検査\ncheck:\n' >"$fixture/Justfile"
PYTHONIOENCODING=cp1252 python3 "${SCRIPT_DIR}/release/justfile_source.py" \
  "$fixture/Justfile" >"$fixture/output"
cmp "$fixture/Justfile" "$fixture/output"

# 展開エラーの診断を残し、検査用の中間ファイルだけを回収する。
source "${SCRIPT_DIR}/subagent-spark-harness-lib.sh"
source "${SCRIPT_DIR}/subagent-spark-harness-contracts.sh"
printf "import 'missing.just'\n" >"$fixture/Justfile"
if TMPDIR="$fixture" JUSTFILE="$fixture/Justfile" check_justfile_contract 2>"$fixture/error"; then
  printf '%s\n' 'missing import was accepted' >&2
  exit 1
fi
grep -Fq 'Justfile import is missing' "$fixture/error"
if grep -Fq 'unbound variable' "$fixture/error" || compgen -G "$fixture/tmp.*" >/dev/null; then
  printf '%s\n' 'failed Justfile expansion left an invalid cleanup state' >&2
  exit 1
fi
