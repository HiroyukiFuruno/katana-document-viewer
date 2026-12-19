crop_dir="target/acceptance/text-regression-crops"
review_dir="$crop_dir/review"
comparison_dir="$crop_dir/reference-comparison"
mkdir -p "$crop_dir"
mkdir -p "$review_dir"
mkdir -p "$comparison_dir"

"$MAGICK_BIN" target/kdv-storybook-window-hover-smoke.png -crop 740x180+500+45 +repage "$crop_dir/title-body.png"
"$MAGICK_BIN" target/kdv-storybook-window-hover-smoke.png -crop 640x100+590+170 +repage "$crop_dir/language-link.png"
# 正式sampleのHTML見出し・段落を既存の走査帯へ収めるため、隣接cropと同じ65px上へ合わせる。
"$MAGICK_BIN" target/kdv-storybook-window-hover-smoke.png -crop 720x390+500+210 +repage "$crop_dir/html-margin-center.png"
"$MAGICK_BIN" target/kdv-storybook-window-html-margin-smoke.png -crop 740x260+500+75 +repage "$crop_dir/direct-html-margin-left.png"
"$MAGICK_BIN" target/kdv-storybook-window-hover-smoke-hover.png -crop 740x180+500+45 +repage "$crop_dir/hover-highlight.png"
"$MAGICK_BIN" target/kdv-storybook-window-hover-wide-smoke.png -crop 1480x460+500+80 +repage "$crop_dir/wide-title-link-html.png"
"$MAGICK_BIN" target/kdv-storybook-window-diagram-hidpi-smoke-hover-reset-view.png -crop 110x150+1160+135 +repage "$crop_dir/diagram-control-icons.png"
"$MAGICK_BIN" target/kdv-storybook-window-table-smoke.png -crop 740x780+514+80 +repage "$crop_dir/table-section.png"

require_png_size "$crop_dir/title-body.png" 740 180
require_png_size "$crop_dir/language-link.png" 640 100
require_png_size "$crop_dir/html-margin-center.png" 720 390
require_png_size "$crop_dir/direct-html-margin-left.png" 740 260
require_png_size "$crop_dir/hover-highlight.png" 740 180
require_png_size "$crop_dir/wide-title-link-html.png" 1480 460
require_png_size "$crop_dir/diagram-control-icons.png" 110 150
require_png_size "$crop_dir/table-section.png" 740 780

require_min_unique_colors "$crop_dir/title-body.png" 300
require_min_unique_colors "$crop_dir/language-link.png" 80
require_min_unique_colors "$crop_dir/html-margin-center.png" 80
require_min_unique_colors "$crop_dir/direct-html-margin-left.png" 150
require_min_unique_colors "$crop_dir/hover-highlight.png" 300
require_min_unique_colors "$crop_dir/wide-title-link-html.png" 300
require_min_unique_colors "$crop_dir/table-section.png" 300

require_min_bright_pixels "$crop_dir/title-body.png" 2500
require_min_bright_pixels "$crop_dir/language-link.png" 300
require_min_bright_pixels "$crop_dir/html-margin-center.png" 5000
require_min_bright_pixels "$crop_dir/direct-html-margin-left.png" 1500
require_min_bright_pixels "$crop_dir/hover-highlight.png" 2500
require_min_bright_pixels "$crop_dir/wide-title-link-html.png" 7500
require_min_bright_pixels "$crop_dir/diagram-control-icons.png" 300
require_min_bright_pixels "$crop_dir/table-section.png" 5000

require_min_blue_pixels "$crop_dir/language-link.png" 100
require_min_blue_pixels "$crop_dir/wide-title-link-html.png" 100
require_min_blue_pixels "$crop_dir/diagram-control-icons.png" 100
require_min_changed_pixels "$crop_dir/title-body.png" "$crop_dir/hover-highlight.png" 250
require_min_edge_pixels "$crop_dir/diagram-control-icons.png" 300
require_min_edge_pixels "$crop_dir/table-section.png" 10000

"$MAGICK_BIN" "$crop_dir/title-body.png" -background '#202020' -gravity center -extent 740x180 "$review_dir/title-body-review.png"
"$MAGICK_BIN" "$crop_dir/language-link.png" -background '#202020' -gravity center -extent 740x100 "$review_dir/language-link-review.png"
"$MAGICK_BIN" "$crop_dir/html-margin-center.png" -background '#202020' -gravity center -extent 740x390 "$review_dir/html-margin-center-review.png"
"$MAGICK_BIN" "$crop_dir/direct-html-margin-left.png" -background '#202020' -gravity center -extent 740x260 "$review_dir/direct-html-margin-left-review.png"
"$MAGICK_BIN" "$crop_dir/hover-highlight.png" -background '#202020' -gravity center -extent 740x180 "$review_dir/hover-highlight-review.png"
"$MAGICK_BIN" "$crop_dir/wide-title-link-html.png" -resize 740x230 -background '#202020' -gravity center -extent 740x230 "$review_dir/wide-title-link-html-review.png"
"$MAGICK_BIN" "$crop_dir/diagram-control-icons.png" -background '#202020' -gravity center -extent 740x180 "$review_dir/diagram-control-icons-review.png"
"$MAGICK_BIN" "$crop_dir/table-section.png" -background '#202020' -gravity center -extent 740x780 "$review_dir/table-section-review.png"

"$MAGICK_BIN" target/acceptance/preview-crop-reference/katana_sample_md-preview-crop_reference.ppm -crop 1280x520+0+0 +repage -resize 740x300 -background '#202020' -gravity center -extent 740x320 "$comparison_dir/sample-top-reference.png"
"$MAGICK_BIN" target/acceptance/preview-crop-reference/katana_sample_md-preview-crop_preview.ppm -crop 1280x520+0+0 +repage -resize 740x300 -background '#202020' -gravity center -extent 740x320 "$comparison_dir/sample-top-candidate.png"
"$MAGICK_BIN" target/acceptance/preview-crop-reference/katana_sample_diagrams_md-preview-crop_reference.ppm -crop 1280x920+0+250 +repage -resize 740x532 -background '#202020' -gravity center -extent 740x560 "$comparison_dir/sample-diagrams-reference.png"
"$MAGICK_BIN" target/acceptance/preview-crop-reference/katana_sample_diagrams_md-preview-crop_preview.ppm -crop 1280x920+0+250 +repage -resize 740x532 -background '#202020' -gravity center -extent 740x560 "$comparison_dir/sample-diagrams-candidate.png"
"$MAGICK_BIN" "$comparison_dir/sample-top-reference.png" "$comparison_dir/sample-top-candidate.png" -compose difference -composite -auto-level -background '#202020' -gravity center -extent 740x320 "$comparison_dir/sample-top-diff.png"
"$MAGICK_BIN" "$comparison_dir/sample-diagrams-reference.png" "$comparison_dir/sample-diagrams-candidate.png" -compose difference -composite -auto-level -background '#202020' -gravity center -extent 740x560 "$comparison_dir/sample-diagrams-diff.png"

require_png_size "$review_dir/title-body-review.png" 740 180
require_png_size "$review_dir/language-link-review.png" 740 100
require_png_size "$review_dir/html-margin-center-review.png" 740 390
require_png_size "$review_dir/direct-html-margin-left-review.png" 740 260
require_png_size "$review_dir/hover-highlight-review.png" 740 180
require_png_size "$review_dir/wide-title-link-html-review.png" 740 230
require_png_size "$review_dir/diagram-control-icons-review.png" 740 180
require_png_size "$review_dir/table-section-review.png" 740 780
require_png_size "$comparison_dir/sample-top-reference.png" 740 320
require_png_size "$comparison_dir/sample-top-candidate.png" 740 320
require_png_size "$comparison_dir/sample-top-diff.png" 740 320
require_png_size "$comparison_dir/sample-diagrams-reference.png" 740 560
require_png_size "$comparison_dir/sample-diagrams-candidate.png" 740 560
require_png_size "$comparison_dir/sample-diagrams-diff.png" 740 560

require_min_unique_colors "$comparison_dir/sample-top-reference.png" 300
require_min_unique_colors "$comparison_dir/sample-top-candidate.png" 300
require_min_unique_colors "$comparison_dir/sample-top-diff.png" 60
require_min_unique_colors "$comparison_dir/sample-diagrams-reference.png" 150
require_min_unique_colors "$comparison_dir/sample-diagrams-candidate.png" 150
require_min_unique_colors "$comparison_dir/sample-diagrams-diff.png" 60
require_min_blue_pixels "$comparison_dir/sample-top-reference.png" 100
require_min_blue_pixels "$comparison_dir/sample-top-candidate.png" 100
require_min_edge_pixels "$comparison_dir/sample-diagrams-reference.png" 1000
require_min_edge_pixels "$comparison_dir/sample-diagrams-candidate.png" 1000

"$MAGICK_BIN" montage -font "$FONT" \
  -label 'title and body text crop' "$review_dir/title-body-review.png" \
  -label 'language link underline crop' "$review_dir/language-link-review.png" \
  -label 'html centering and margin-left crop' "$review_dir/html-margin-center-review.png" \
  -label 'direct html margin-left fixture crop' "$review_dir/direct-html-margin-left-review.png" \
  -label 'hover highlight crop' "$review_dir/hover-highlight-review.png" \
  -label 'wide title / link / html crop' "$review_dir/wide-title-link-html-review.png" \
  -label 'diagram control icon crop' "$review_dir/diagram-control-icons-review.png" \
  -label 'table section crop' "$review_dir/table-section-review.png" \
  -geometry +16+42 \
  -tile 1x8 \
  -background '#202020' \
  -fill '#f2f2f2' \
  -pointsize 18 \
  "$TEXT_OUT"

test -s "$TEXT_OUT"

"$MAGICK_BIN" montage -font "$FONT" \
  -label 'KatanA text / link reference' "$comparison_dir/sample-top-reference.png" \
  -label 'KDV text / link candidate' "$comparison_dir/sample-top-candidate.png" \
  -label 'KatanA/KDV text diff heatmap' "$comparison_dir/sample-top-diff.png" \
  -label 'KatanA SVG / diagram reference' "$comparison_dir/sample-diagrams-reference.png" \
  -label 'KDV SVG / diagram candidate' "$comparison_dir/sample-diagrams-candidate.png" \
  -label 'KatanA/KDV SVG diff heatmap' "$comparison_dir/sample-diagrams-diff.png" \
  -geometry +16+42 \
  -tile 3x2 \
  -background '#202020' \
  -fill '#f2f2f2' \
  -pointsize 18 \
  "$REFERENCE_COMPARISON_OUT"
test -s "$REFERENCE_COMPARISON_OUT"
