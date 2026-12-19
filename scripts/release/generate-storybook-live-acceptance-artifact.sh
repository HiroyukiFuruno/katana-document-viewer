#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

# Default artifacts live under target/acceptance.
OUT_DIR="${STORYBOOK_LIVE_ACCEPTANCE_DIR:-target/acceptance}"
LIVE_OUT="${STORYBOOK_LIVE_ACCEPTANCE_OUT:-$OUT_DIR/kdv-storybook-live-interactive.png}"
LIGHT_OUT="${STORYBOOK_LIVE_ACCEPTANCE_LIGHT_OUT:-$OUT_DIR/kdv-storybook-live-light-toggle.png}"
MANIFEST_OUT="${STORYBOOK_LIVE_ACCEPTANCE_MANIFEST_OUT:-$OUT_DIR/kdv-storybook-live-acceptance-artifacts.sha256}"
LOG_OUT="${STORYBOOK_LIVE_ACCEPTANCE_LOG:-$OUT_DIR/kdv-storybook-live-acceptance.log}"
CANVAS_WIDTH="${STORYBOOK_LIVE_ACCEPTANCE_WIDTH:-1280}"
CANVAS_HEIGHT="${STORYBOOK_LIVE_ACCEPTANCE_HEIGHT:-932}"
EXPECTED_WIDTH="${STORYBOOK_LIVE_ACCEPTANCE_EXPECTED_WIDTH:-2560}"
EXPECTED_HEIGHT="${STORYBOOK_LIVE_ACCEPTANCE_EXPECTED_HEIGHT:-1864}"
MIN_CHANGED_PIXELS="${STORYBOOK_LIVE_ACCEPTANCE_MIN_CHANGED_PIXELS:-100000}"
MIN_BRIGHT_DELTA="${STORYBOOK_LIVE_ACCEPTANCE_MIN_BRIGHT_DELTA:-100000}"
MIN_DARK_DELTA="${STORYBOOK_LIVE_ACCEPTANCE_MIN_DARK_DELTA:-50000}"
MIN_BRIGHT_CONTENT_PIXELS="${STORYBOOK_LIVE_INTERACTIVE_MIN_BRIGHT_PIXELS:-20000}"
MIN_UNIQUE_COLORS="${STORYBOOK_LIVE_INTERACTIVE_MIN_UNIQUE_COLORS:-128}"
LIVE_BINARY="${CARGO_TARGET_DIR:-target}/release/kdv-storybook"

mkdir -p "$OUT_DIR"
rm -f "$LIVE_OUT" "$LIGHT_OUT" "$MANIFEST_OUT" "$LOG_OUT"
"$LIVE_BINARY" \
  --live-acceptance-artifact --width "$CANVAS_WIDTH" --height "$CANVAS_HEIGHT" \
  --screenshot-output "$LIVE_OUT" --light-screenshot-output "$LIGHT_OUT" \
  >> "$LOG_OUT" 2>&1
test -s "$LIVE_OUT"
test -s "$LIGHT_OUT"

if ! /usr/bin/grep -q "storybook live acceptance headless artifact ready" "$LOG_OUT"; then
  echo "live acceptance headless artifact marker missing from log" >&2
  cat "$LOG_OUT" >&2 || true
  exit 1
fi
if ! /usr/bin/grep -q "storybook live acceptance clicked dark toggle" "$LOG_OUT"; then
  echo "live acceptance dark toggle action marker missing from log" >&2
  cat "$LOG_OUT" >&2 || true
  exit 1
fi

python3 "$ROOT/scripts/release/verify-live-acceptance-png.py" \
  "$LIVE_OUT" "$LIGHT_OUT" "$EXPECTED_WIDTH" "$EXPECTED_HEIGHT" \
  "$MIN_CHANGED_PIXELS" "$MIN_BRIGHT_DELTA" "$MIN_DARK_DELTA" \
  "$MIN_BRIGHT_CONTENT_PIXELS" "$MIN_UNIQUE_COLORS" | tee -a "$LOG_OUT"

/usr/bin/shasum -a 256 "$LIVE_OUT" "$LIGHT_OUT" "$LOG_OUT" > "$MANIFEST_OUT"
test -s "$MANIFEST_OUT"
printf 'storybook live acceptance screenshot: %s\n' "$LIVE_OUT"
printf 'storybook live light-toggle screenshot: %s\n' "$LIGHT_OUT"
printf 'storybook live acceptance log: %s\n' "$LOG_OUT"
printf 'storybook live acceptance manifest: %s\n' "$MANIFEST_OUT"
