use super::{FrameRenderRequest, StorybookFrameRenderer};
use crate::canvas::Canvas;
use crate::catalog::StorybookFixture;
use crate::layout::{HEADER_HEIGHT, preview_content_width};
use crate::preview::{PreviewBuilder, PreviewScene};
use katana_document_viewer::{ViewerInteractionConfig, ViewerViewport};
use std::path::PathBuf;

#[path = "frame_html_alignment_support.rs"]
mod support;

use support::{PreviewBounds, TextBand, TextBandCollector};

const FRAME_HEIGHT: usize = 960;
const NARROW_FRAME_WIDTH: usize = 1280;
const WIDE_FRAME_WIDTH: usize = 1600;

#[derive(Clone, Copy, Debug)]
struct LinkBlueBounds {
    min_x: usize,
    max_x: usize,
    count: usize,
}

struct HtmlAlignmentFrameSupport;

impl HtmlAlignmentFrameSupport {
    fn render(frame_width: usize) -> Result<RenderedHtmlFixture, Box<dyn std::error::Error>> {
        Self::render_fixture(frame_width, "direct/html-alignment.html")
    }

    fn render_fixture(
        frame_width: usize,
        path: &str,
    ) -> Result<RenderedHtmlFixture, Box<dyn std::error::Error>> {
        let fixture = Self::fixture(path);
        let scene = PreviewBuilder::default().build(
            &fixture,
            ViewerViewport {
                width: Self::preview_width(frame_width) as f32,
                height: Self::preview_height(FRAME_HEIGHT) as f32,
            },
            true,
            ViewerInteractionConfig::default(),
        )?;
        let canvas = Self::render_scene(frame_width, &fixture, &scene);
        Ok(RenderedHtmlFixture { canvas })
    }

    fn render_scene(
        frame_width: usize,
        fixture: &StorybookFixture,
        scene: &PreviewScene,
    ) -> Canvas {
        StorybookFrameRenderer::render(FrameRenderRequest {
            width: frame_width,
            height: FRAME_HEIGHT,
            fixtures: std::slice::from_ref(fixture),
            selected_index: 0,
            scene: Some(scene),
            scroll_y: 0.0,
            sidebar_scroll: Default::default(),
            file_tree_state: Default::default(),
            settings_state: &Default::default(),
            dark: true,
            interaction: &ViewerInteractionConfig::default(),
            typography: Default::default(),
            last_command_label: "none",
            task_context_menu: None,
            hovered_node_id: None,
            hovered_action_node_id: None,
            animation_phase: 0,
        })
    }

    fn semantic_bands(canvas: &Canvas) -> Result<HtmlAlignmentBands, Box<dyn std::error::Error>> {
        let bands = Self::text_bands(canvas)
            .into_iter()
            .filter(|band| band.height() > 1)
            .collect::<Vec<_>>();
        HtmlAlignmentBands::new(&bands)
    }

    fn text_bands(canvas: &Canvas) -> Vec<TextBand> {
        TextBandCollector::new(canvas, PreviewBounds::for_canvas(canvas)).collect()
    }

    fn fixture(path: &str) -> StorybookFixture {
        StorybookFixture {
            label: path.to_string(),
            path: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../assets/fixtures")
                .join(path),
        }
    }

    fn preview_width(frame_width: usize) -> usize {
        preview_content_width(frame_width)
    }

    fn preview_height(frame_height: usize) -> usize {
        frame_height.saturating_sub(HEADER_HEIGHT + 32)
    }
}

#[derive(Clone, Copy, Debug)]
struct HtmlAlignmentBands {
    centered_heading: TextBand,
    centered_subheading: TextBand,
    centered_paragraph: TextBand,
    right_link: TextBand,
    right_uppercase_link: TextBand,
    left_text: TextBand,
}

impl HtmlAlignmentBands {
    fn new(bands: &[TextBand]) -> Result<Self, Box<dyn std::error::Error>> {
        if bands.len() < 6 {
            return Err(format!("expected at least 6 HTML text bands, got {bands:?}").into());
        }
        Ok(Self {
            centered_heading: bands[0],
            centered_subheading: bands[1],
            centered_paragraph: bands[2],
            right_link: bands[3],
            right_uppercase_link: bands[4],
            left_text: bands[5],
        })
    }
}

struct RenderedHtmlFixture {
    canvas: Canvas,
}

#[path = "frame_html_alignment_tests/alignment_tests.rs"]
mod alignment;

#[path = "frame_html_alignment_tests/link_bounds_tests.rs"]
mod link_bounds;

use link_bounds::{count_link_blue_pixels, link_blue_bounds};
