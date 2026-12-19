required=(
  target/kdv-storybook-window-hover-smoke.png
  target/kdv-storybook-window-sidebar-smoke.png
  target/kdv-storybook-window-sidebar-smoke-file-hover.png
  target/kdv-storybook-window-sidebar-smoke-file-click.png
  target/kdv-storybook-window-sidebar-smoke-settings-hover.png
  target/kdv-storybook-window-sidebar-smoke-settings-click.png
  target/kdv-storybook-window-sidebar-narrow-smoke.png
  target/kdv-storybook-window-sidebar-narrow-smoke-file-hover.png
  target/kdv-storybook-window-sidebar-narrow-smoke-file-click.png
  target/kdv-storybook-window-sidebar-narrow-smoke-settings-hover.png
  target/kdv-storybook-window-sidebar-narrow-smoke-settings-click.png
  target/kdv-storybook-window-sidebar-large-smoke.png
  target/kdv-storybook-window-sidebar-large-smoke-file-hover.png
  target/kdv-storybook-window-sidebar-large-smoke-file-click.png
  target/kdv-storybook-window-sidebar-large-smoke-settings-hover.png
  target/kdv-storybook-window-sidebar-large-smoke-settings-click.png
  target/kdv-storybook-window-diagram-smoke.png
  target/kdv-storybook-window-html-margin-smoke.png
  target/kdv-storybook-window-hover-wide-smoke.png
  target/kdv-storybook-window-drawio-diagram-smoke.png
  target/kdv-storybook-window-drawio-diagram-smoke-hover-zoom-in.png
  target/kdv-storybook-window-drawio-diagram-smoke-zoom-in.png
  target/kdv-storybook-window-drawio-diagram-smoke-hover-pan-right.png
  target/kdv-storybook-window-drawio-diagram-smoke-pan-right.png
  target/kdv-storybook-window-drawio-diagram-smoke-hover-pan-down.png
  target/kdv-storybook-window-drawio-diagram-smoke-pan-down.png
  target/kdv-storybook-window-drawio-diagram-smoke-hover-reset-view.png
  target/kdv-storybook-window-drawio-diagram-smoke-reset-view.png
  target/kdv-storybook-window-drawio-diagram-smoke-hover-pan-left.png
  target/kdv-storybook-window-drawio-diagram-smoke-pan-left.png
  target/kdv-storybook-window-drawio-diagram-smoke-hover-pan-up.png
  target/kdv-storybook-window-drawio-diagram-smoke-pan-up.png
  target/kdv-storybook-window-drawio-diagram-smoke-hover-zoom-out.png
  target/kdv-storybook-window-drawio-diagram-smoke-zoom-out.png
  target/kdv-storybook-window-drawio-diagram-smoke-hover-trackpad-help.png
  target/kdv-storybook-window-drawio-diagram-smoke-trackpad-help.png
  target/kdv-storybook-window-drawio-diagram-smoke-hover-fullscreen.png
  target/kdv-storybook-window-drawio-diagram-smoke-fullscreen.png
  target/kdv-storybook-window-footnote-smoke.png
  target/kdv-storybook-window-footnote-smoke-reference.png
  target/kdv-storybook-window-footnote-smoke-definition.png
  target/kdv-storybook-window-table-smoke.png
  target/kdv-storybook-window-code-copy-smoke.png
  target/kdv-storybook-window-code-copy-smoke-hover.png
  target/kdv-storybook-window-code-copy-smoke-copied.png
  target/kdv-storybook-window-selection-smoke.png
  target/kdv-storybook-window-slideshow-smoke.png
  target/kdv-storybook-window-slideshow-smoke-mode.png
  target/kdv-storybook-window-slideshow-smoke-next.png
  target/kdv-storybook-window-slideshow-smoke-previous.png
  target/kdv-storybook-window-slideshow-smoke-close.png
  target/kdv-storybook-window-diagram-smoke-hover-zoom-in.png
  target/kdv-storybook-window-diagram-smoke-zoom-in.png
  target/kdv-storybook-window-diagram-smoke-hover-pan-right.png
  target/kdv-storybook-window-diagram-smoke-pan-right.png
  target/kdv-storybook-window-diagram-smoke-hover-pan-down.png
  target/kdv-storybook-window-diagram-smoke-pan-down.png
  target/kdv-storybook-window-diagram-smoke-hover-reset-view.png
  target/kdv-storybook-window-diagram-hidpi-smoke-hover-reset-view.png
  target/kdv-storybook-window-diagram-smoke-reset-view.png
  target/kdv-storybook-window-diagram-smoke-hover-pan-left.png
  target/kdv-storybook-window-diagram-smoke-pan-left.png
  target/kdv-storybook-window-diagram-smoke-hover-pan-up.png
  target/kdv-storybook-window-diagram-smoke-pan-up.png
  target/kdv-storybook-window-diagram-smoke-hover-zoom-out.png
  target/kdv-storybook-window-diagram-smoke-zoom-out.png
  target/kdv-storybook-window-diagram-smoke-hover-trackpad-help.png
  target/kdv-storybook-window-diagram-smoke-trackpad-help.png
  target/kdv-storybook-window-diagram-smoke-hover-fullscreen.png
  target/kdv-storybook-window-diagram-smoke-fullscreen.png
  target/acceptance/kdv-storybook-scroll-performance.txt
)

score_required=(
  target/acceptance/preview-crop-reference/katana_sample_md-preview-crop_reference.ppm
  target/acceptance/preview-crop-reference/katana_sample_md-preview-crop_preview.ppm
  target/acceptance/preview-crop-reference/katana_sample_diagrams_md-preview-crop_reference.ppm
  target/acceptance/preview-crop-reference/katana_sample_diagrams_md-preview-crop_preview.ppm
)

missing=()
for path in "${required[@]}"; do
  if [[ ! -s "$path" ]]; then
    missing+=("$path")
  fi
done
for path in "${score_required[@]}"; do
  if [[ ! -s "$path" ]]; then
    missing+=("$path")
  fi
done

if (( ${#missing[@]} > 0 )); then
  echo "missing Storybook screenshot artifact(s):" >&2
  printf '  %s\n' "${missing[@]}" >&2
  echo "run: /opt/homebrew/bin/rtk just storybook-acceptance-artifact" >&2
  exit 1
fi
grep -q '^scenario=large_loaded_diagram_wheel_present$' target/acceptance/kdv-storybook-scroll-performance.txt
grep -q '^full_preview_redraw_fallback_count=0$' target/acceptance/kdv-storybook-scroll-performance.txt

mkdir -p "$(dirname "$OUT")"
mkdir -p "$(dirname "$TEXT_OUT")"
mkdir -p "$(dirname "$REFERENCE_COMPARISON_OUT")"
mkdir -p "$(dirname "$MANIFEST_OUT")"

for stale_sheet in "$(dirname "$OUT")"/kdv-storybook-acceptance-contact-sheet-*.png; do
  if [[ -e "$stale_sheet" ]]; then
    /bin/rm -f -- "$stale_sheet"
  fi
done

"$MAGICK_BIN" montage -font "$FONT" \
  -label 'viewer text / hover / status' target/kdv-storybook-window-hover-smoke.png \
  -label 'sidebar hit targets' target/kdv-storybook-window-sidebar-smoke.png \
  -label 'sidebar narrow layout' target/kdv-storybook-window-sidebar-narrow-smoke.png \
  -label 'sidebar large layout' target/kdv-storybook-window-sidebar-large-smoke.png \
  -label 'mermaid controls' target/kdv-storybook-window-diagram-smoke.png \
  -label 'drawio controls' target/kdv-storybook-window-drawio-diagram-smoke.png \
  -label 'wide text / link / padding' target/kdv-storybook-window-hover-wide-smoke.png \
  -label 'footnote jump' target/kdv-storybook-window-footnote-smoke.png \
  -label 'tables / cell layout' target/kdv-storybook-window-table-smoke.png \
  -label 'code copy copied state' target/kdv-storybook-window-code-copy-smoke-copied.png \
  -label 'selection / copy' target/kdv-storybook-window-selection-smoke.png \
  -label 'slideshow base' target/kdv-storybook-window-slideshow-smoke.png \
  -label 'slideshow mode' target/kdv-storybook-window-slideshow-smoke-mode.png \
  -label 'slideshow next' target/kdv-storybook-window-slideshow-smoke-next.png \
  -label 'slideshow previous' target/kdv-storybook-window-slideshow-smoke-previous.png \
  -label 'slideshow close' target/kdv-storybook-window-slideshow-smoke-close.png \
  -geometry 480x320+16+34 \
  -tile 4x4 \
  -background '#202020' \
  -fill '#f2f2f2' \
  -pointsize 18 \
  "$OUT"

test -s "$OUT"
