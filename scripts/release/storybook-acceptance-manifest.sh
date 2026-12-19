/usr/bin/shasum -a 256 \
  "$OUT" \
  "$TEXT_OUT" \
  "$REFERENCE_COMPARISON_OUT" \
  "$crop_dir/title-body.png" \
  "$crop_dir/language-link.png" \
  "$crop_dir/html-margin-center.png" \
  "$crop_dir/direct-html-margin-left.png" \
  "$crop_dir/hover-highlight.png" \
  "$crop_dir/wide-title-link-html.png" \
  "$crop_dir/diagram-control-icons.png" \
  "$crop_dir/table-section.png" \
  "$comparison_dir/sample-top-reference.png" \
  "$comparison_dir/sample-top-candidate.png" \
  "$comparison_dir/sample-top-diff.png" \
  "$comparison_dir/sample-diagrams-reference.png" \
  "$comparison_dir/sample-diagrams-candidate.png" \
  "$comparison_dir/sample-diagrams-diff.png" \
  "${score_required[@]}" \
  "${required[@]}" \
  > "$MANIFEST_OUT"
test -s "$MANIFEST_OUT"
printf 'storybook acceptance contact sheet: %s\n' "$OUT"
printf 'storybook text regression crops: %s\n' "$TEXT_OUT"
printf 'storybook KatanA reference comparison: %s\n' "$REFERENCE_COMPARISON_OUT"
printf 'storybook acceptance artifact manifest: %s\n' "$MANIFEST_OUT"
