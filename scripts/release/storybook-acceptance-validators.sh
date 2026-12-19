
require_png_size() {
  local path="$1"
  local expected_width="$2"
  local expected_height="$3"
  local actual

  actual="$("$MAGICK_BIN" identify -format '%w %h' "$path")"
  if [[ "$actual" != "$expected_width $expected_height" ]]; then
    echo "unexpected crop size for $path: got $actual, expected $expected_width $expected_height" >&2
    exit 1
  fi
}

require_min_unique_colors() {
  local path="$1"
  local minimum="$2"
  local actual

  actual="$("$MAGICK_BIN" identify -format '%k' "$path")"
  if (( actual < minimum )); then
    echo "crop has too few unique colors for $path: got $actual, expected at least $minimum" >&2
    exit 1
  fi
}

require_min_bright_pixels() {
  local path="$1"
  local minimum="$2"
  local actual

  actual="$("$MAGICK_BIN" "$path" -alpha off -colorspace Gray -threshold 35% -format '%[fx:mean*w*h]' info:)"
  if ! awk -v actual="$actual" -v minimum="$minimum" 'BEGIN { exit !(actual >= minimum) }'; then
    echo "crop has too few bright text pixels for $path: got $actual, expected at least $minimum" >&2
    exit 1
  fi
}

require_min_blue_pixels() {
  local path="$1"
  local minimum="$2"
  local actual

  actual="$("$MAGICK_BIN" "$path" -alpha off \
    -fx '(b > r + 0.08 && b > g + 0.02 && b > 0.35) ? 1 : 0' \
    -format '%[fx:mean*w*h]' info:)"
  if ! awk -v actual="$actual" -v minimum="$minimum" 'BEGIN { exit !(actual >= minimum) }'; then
    echo "crop has too few link-blue pixels for $path: got $actual, expected at least $minimum" >&2
    exit 1
  fi
}

require_min_changed_pixels() {
  local before="$1"
  local after="$2"
  local minimum="$3"
  local actual

  actual="$("$MAGICK_BIN" compare -metric AE "$before" "$after" null: 2>&1 || true)"
  actual="${actual%% *}"
  if ! awk -v actual="$actual" -v minimum="$minimum" 'BEGIN { exit !(actual >= minimum) }'; then
    echo "crop pair did not change enough: before=$before after=$after got $actual, expected at least $minimum" >&2
    exit 1
  fi
}

require_min_edge_pixels() {
  local path="$1"
  local minimum="$2"
  local actual

  actual="$("$MAGICK_BIN" "$path" -alpha off -edge 1 -colorspace Gray -threshold 10% -format '%[fx:mean*w*h]' info:)"
  if ! awk -v actual="$actual" -v minimum="$minimum" 'BEGIN { exit !(actual >= minimum) }'; then
    echo "crop has too few edge pixels for $path: got $actual, expected at least $minimum" >&2
    exit 1
  fi
}
