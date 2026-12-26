use super::support::{MediaControlFrameSupport, frame_rect_for_hit};
use crate::KucDiagramControlResolver;
use crate::canvas::Canvas;
use crate::document_viewer::media_control_icons::KucMediaControlIconSet;
use crate::layout::preview_content_width;
use crate::preview_theme_bridge::KucThemeBridge;
use katana_ui_core_storybook::UiTreeRenderArea;

const ICON_SCAN_SIZE: usize = 20;
const MIN_ICON_PIXELS: usize = 14;
const MAX_FILLED_RATIO_PERCENT: usize = 58;
const MIN_EDGE_PIXELS: usize = 8;

#[test]
fn diagram_control_icons_render_as_katana_glyphs_not_blocky_squares()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = MediaControlFrameSupport::build_scene(true)?;
    let canvas = MediaControlFrameSupport::render_scene(&scene, true);

    let fullscreen = MediaControlFrameSupport::diagram_action_hits(&scene)?
        .into_iter()
        .find(|hit| hit.command == "fullscreen")
        .ok_or_else(|| std::io::Error::other("fullscreen control missing"))?;
    assert_icon_glyph_shape(&canvas, "fullscreen", frame_rect_for_hit(&fullscreen.hit));

    let internal_hits = internal_diagram_control_hits(&scene);
    assert_eq!(
        [
            "pan-up",
            "zoom-in",
            "pan-left",
            "reset-view",
            "pan-right",
            "trackpad-help",
            "pan-down",
            "zoom-out"
        ],
        internal_hits
            .iter()
            .map(|hit| hit.command.as_str())
            .collect::<Vec<_>>()
            .as_slice(),
        "diagram internal controls must keep the full KatanA control set"
    );
    for hit in internal_hits {
        assert_icon_glyph_shape(&canvas, hit.command.as_str(), hit.rect);
    }

    Ok(())
}

#[test]
fn kuc_default_diagram_control_icons_match_katana_asset_files()
-> Result<(), Box<dyn std::error::Error>> {
    let icons = KucMediaControlIconSet::katana_default();

    for (command, asset, path_summary) in KucMediaControlIconSet::katana_default_asset_sources() {
        let icon = icons.icon_for(command, "");
        assert_eq!(
            normalize_svg(asset),
            normalize_svg(&icon.svg_source),
            "{command} must default to the embedded KatanA icon preset"
        );
        assert_eq!(path_summary, icon.path_summary, "{command} summary");
    }

    Ok(())
}

#[derive(Debug, Clone, Copy)]
struct ScanRect {
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
}

#[derive(Debug)]
struct IconGlyphMetrics {
    icon_pixels: usize,
    edge_pixels: usize,
}

fn normalize_svg(value: &str) -> String {
    value
        .split_ascii_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("> <", "><")
}

fn internal_diagram_control_hits(scene: &crate::preview::PreviewScene) -> Vec<InternalControlHit> {
    KucThemeBridge::document_host(scene.theme.clone(), scene.typography)
        .document_node_hits(
            scene.tree.root(),
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: preview_content_width(super::support::FRAME_WIDTH),
                height: scene.content_height.ceil().max(1.0) as usize,
                scroll_y: 0.0,
            },
        )
        .into_iter()
        .filter_map(|hit| {
            let action = KucDiagramControlResolver::internal_action_for_node(
                scene.tree.root(),
                &hit.node_id,
            )?;
            Some(InternalControlHit {
                command: action.command,
                rect: (
                    super::support::FRAME_PREVIEW_LEFT + hit.rect.x,
                    super::support::FRAME_PREVIEW_TOP + hit.rect.y,
                    super::support::FRAME_PREVIEW_LEFT + hit.rect.x + hit.rect.width,
                    super::support::FRAME_PREVIEW_TOP + hit.rect.y + hit.rect.height,
                ),
            })
        })
        .collect()
}

struct InternalControlHit {
    command: String,
    rect: (usize, usize, usize, usize),
}

#[path = "icon_tests/glyph_metrics_tests.rs"]
mod glyph_metrics;

use glyph_metrics::assert_icon_glyph_shape;
