#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
just_bin="${JUST:-just}"

cd "$repo_root"

expanded_recipe="$("$just_bin" --dry-run storybook 2>&1)"
score_recipe="$("$just_bin" --dry-run storybook-score-check 2>&1)"
storybook_check_recipe="$("$just_bin" --dry-run storybook-check 2>&1)"

# 同じCargo実行を包む容量guardだけ正規化し、既存の必須引数検査を維持する。
expanded_recipe="${expanded_recipe//scripts\/maintenance\/cargo-guard /cargo }"
score_recipe="${score_recipe//scripts\/maintenance\/cargo-guard /cargo }"
storybook_check_recipe="${storybook_check_recipe//scripts\/maintenance\/cargo-guard /cargo }"

source "$repo_root/scripts/storybook-entrypoint/suite.sh"
source "$repo_root/scripts/storybook-entrypoint/interaction.sh"
source "$repo_root/scripts/storybook-entrypoint/render.sh"
case "$expanded_recipe" in
  *" run --release --locked -p kdv-storybook -- --interactive "*)
    ;;
  *)
    echo "just storybook must launch the interactive KUC Storybook binary." >&2
    echo "$expanded_recipe" >&2
    exit 1
    ;;
esac

case "$expanded_recipe" in
  *"storybook-kuc-smoke.sh"* | *" cargo test "* | *" test -p "*)
    echo "just storybook must not be a smoke/test-only entrypoint." >&2
    echo "$expanded_recipe" >&2
    exit 1
    ;;
esac

require_recipe_contains \
  "storybook-score-check" \
  "$score_recipe" \
  "fixture_score_matrix" \
  "just storybook-score-check must run the Storybook score gate tests."

require_recipe_contains \
  "storybook-score-check" \
  "$score_recipe" \
  "frame::test_modules::surface_parity_tests::storybook_frame_matches_export_surface_for_katana_viewer -- --ignored --exact --test-threads=1" \
  "just storybook-score-check must run exact real Storybook surface parity tests."

require_recipe_contains \
  "storybook-score-check" \
  "$score_recipe" \
  "frame::test_modules::surface_parity_tests::storybook_frame_matches_export_surface_for_katana_viewer_diagrams -- --ignored --exact --test-threads=1" \
  "just storybook-score-check must run exact diagram-heavy Storybook surface parity tests."

require_recipe_contains \
  "storybook-score-check" \
  "$score_recipe" \
  "storybook_score_visual_uses_katana_preview_crop_reference" \
  "just storybook-score-check must run the KatanA preview crop visual score gate."

require_recipe_contains \
  "storybook-score-check" \
  "$score_recipe" \
  "storybook_score_visual_uses_katana_sample_diagrams_crop_reference" \
  "just storybook-score-check must run the KatanA sample diagrams crop visual score gate."

require_recipe_contains \
  "storybook-score-check" \
  "$score_recipe" \
  "storybook_preview_crop_score_uses_scaled_canvas_pixels" \
  "just storybook-score-check must run the scaled canvas visual score gate."

require_recipe_contains \
  "storybook-score-check" \
  "$score_recipe" \
  "storybook_score_visual_uses_katana_export_png_reference" \
  "just storybook-score-check must run the KatanA export PNG visual score gate."

require_recipe_contains \
  "storybook-score-check" \
  "$score_recipe" \
  "storybook_score_audit" \
  "just storybook-score-check must run broken UI audit tests."

require_recipe_contains \
  "storybook-score-check" \
  "$score_recipe" \
  "storybook-window-diagram-screenshot-smoke" \
  "just storybook-score-check must run real window diagram control screenshot evidence."

require_recipe_contains \
  "storybook-score-check" \
  "$score_recipe" \
  "storybook-window-drawio-diagram-screenshot-smoke" \
  "just storybook-score-check must run real window drawio diagram control screenshot evidence."

for required in "${interaction_evidence[@]}" "${render_evidence[@]}"
do
  require_storybook_check_evidence "$required"
done

echo "storybook-entrypoint-check: ok"
