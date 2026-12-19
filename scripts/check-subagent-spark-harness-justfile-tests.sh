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
