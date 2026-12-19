#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

if [[ -n "${MAGICK:-}" ]]; then
  MAGICK_BIN="$MAGICK"
elif command -v magick >/dev/null 2>&1; then
  MAGICK_BIN="$(command -v magick)"
elif [[ -x /opt/homebrew/bin/magick ]]; then
  MAGICK_BIN="/opt/homebrew/bin/magick"
else
  echo "magick is required to generate the Storybook acceptance artifact" >&2
  exit 1
fi

FONT="${STORYBOOK_ACCEPTANCE_FONT:-/System/Library/Fonts/Helvetica.ttc}"
OUT="${STORYBOOK_ACCEPTANCE_OUT:-target/acceptance/kdv-storybook-acceptance-contact-sheet.png}"
TEXT_OUT="${STORYBOOK_TEXT_REGRESSION_OUT:-target/acceptance/kdv-storybook-text-regression-crops.png}"
REFERENCE_COMPARISON_OUT="${STORYBOOK_REFERENCE_COMPARISON_OUT:-target/acceptance/kdv-storybook-katana-reference-comparison.png}"
MANIFEST_OUT="${STORYBOOK_ACCEPTANCE_MANIFEST_OUT:-target/acceptance/kdv-storybook-acceptance-artifacts.sha256}"
