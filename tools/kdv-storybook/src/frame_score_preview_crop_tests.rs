#[path = "frame_score_preview_crop_input_contract.rs"]
mod input_contract;
use input_contract::{
    CROP_HEIGHT, Canvas, GANTT_BOTTOM_ROWS, GANTT_WINDOW, KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
    KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH, KATANA_PREVIEW_CROP_LINUX_X64_REFERENCE,
    KATANA_PREVIEW_CROP_MACOS_REFERENCE, KATANA_PREVIEW_CROP_REFERENCE,
    KATANA_REFERENCE_CROP_PHYSICAL_HEIGHT, KATANA_REFERENCE_CROP_PHYSICAL_WIDTH,
    KATANA_REFERENCE_DEVICE_SCALE, KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE,
    KATANA_SAMPLE_DIAGRAMS_TALL_REFERENCE, KucThemeBridge, LEGACY_SCORE_RENDER_SCALE,
    PREVIEW_FONT_SIZE, Path, PathBuf, PreviewBuilder, SURFACE_WIDTH, StorybookFixture,
    StorybookPalette, SurfaceArea, UiImageSurfaceRenderPlan, UiNode, VISUAL_SCORE_THRESHOLD,
    ViewerInteractionConfig, ViewerTypographyConfig, ViewerViewport,
    assert_current_preview_crop_score, current_png_fixture, current_png_fixture_for,
    reject_corrupt_current_png, verify_current_crop_provenance,
};

#[path = "frame_score_preview_crop_provenance.rs"]
mod provenance;
use provenance::{
    ContentBand, LocalBadgeMetrics, LocalRuleHeadingMetrics, LocalTextMetrics, PreviewCrop,
    PreviewCropRender, linux_reference_table_gap, sample_badge_targets,
    stable_table_header_fill_starts, within_percent,
};

#[path = "frame_score_preview_crop_table.rs"]
mod table;
use table::{
    BlueBounds, DiagramBboxWindow, LocalDiagramBbox, LocalDiagramMetrics, wide_horizontal_band,
};

#[path = "frame_score_preview_crop_heading.rs"]
mod heading;

#[path = "frame_score_preview_crop_models.rs"]
mod models;
use models::score_visual_interaction;

#[path = "frame_score_preview_crop_render.rs"]
mod render;
use render::{
    assert_no_overlay_controls, assert_preview_crop_score, bright_row_counts, bright_row_profile,
    collect_image_surface_nodes, find_text_node, max_consecutive_rows, workspace_root,
};

#[path = "frame_score_preview_crop_render_labels.rs"]
mod render_labels;
use render_labels::dimension_label;

#[path = "frame_score_preview_crop_image.rs"]
mod image;
use image::{
    canvas_to_logical_rgba, content_bands, content_bands_by, dark_content_bands,
    image_surface_foreground_bbox, is_badge_foreground_pixel, is_non_background_pixel,
    link_blue_bounds,
};

#[path = "frame_score_preview_crop_tail.rs"]
mod tail;
use tail::{logical_extent, right_edge_scrollbar_pixels};

#[path = "frame_score_preview_crop_provenance_tests.rs"]
mod provenance_tests;

#[path = "frame_score_preview_crop_table_tests.rs"]
mod table_tests;

#[path = "frame_score_preview_crop_heading_tests_core.rs"]
mod heading_tests_core;

#[path = "frame_score_preview_crop_heading_tests_layout.rs"]
mod heading_tests_layout;

#[path = "frame_score_preview_crop_heading_tests_contract.rs"]
mod heading_tests_contract;

#[path = "frame_score_preview_crop_score_metrics_core.rs"]
mod score_metrics_core;

#[path = "frame_score_preview_crop_yugothic.rs"]
mod yugothic;

#[path = "frame_score_preview_crop_score_metrics_text.rs"]
mod score_metrics_text;

#[path = "frame_score_preview_crop_score_metrics_diagrams.rs"]
mod score_metrics_diagrams;

#[path = "frame_score_preview_crop_score_metrics_gantt.rs"]
mod score_metrics_gantt;

#[path = "frame_score_preview_crop_final_regression_tests.rs"]
mod final_regression_tests;

#[test]
#[ignore = "requires explicit immutable KatanA crop/full/geometry/manifest inputs"]
fn storybook_current_katana_diagrams_crop_visual_score() -> Result<(), Box<dyn std::error::Error>> {
    assert_current_preview_crop_score("katana/sample_diagrams.md", true)
}

#[test]
#[ignore = "requires explicit immutable KatanA crop/full/geometry/manifest inputs"]
fn storybook_current_katana_sample_crop_visual_score() -> Result<(), Box<dyn std::error::Error>> {
    assert_current_preview_crop_score("katana/sample.md", false)
}
