use super::support::{MediaActionHit, MediaControlFrameSupport, color, frame_rect_for_hit};
use crate::KucDiagramControlResolver;
use crate::canvas::Canvas;
use crate::layout::preview_content_width;
use katana_ui_core_storybook::UiTreeHostActionHit;
use katana_ui_core_storybook::{UiTreeRenderArea, UiTreeSurfaceHost};

#[test]
fn diagram_control_buttons_keep_transparent_base_in_dark_and_light()
-> Result<(), Box<dyn std::error::Error>> {
    assert_transparent_control_base(true)?;
    assert_transparent_control_base(false)
}

#[test]
fn image_control_buttons_keep_transparent_base_in_dark_and_light()
-> Result<(), Box<dyn std::error::Error>> {
    assert_transparent_image_control_base(true)?;
    assert_transparent_image_control_base(false)
}

fn assert_transparent_control_base(dark: bool) -> Result<(), Box<dyn std::error::Error>> {
    let scene = MediaControlFrameSupport::build_scene(dark)?;
    let canvas = MediaControlFrameSupport::render_scene(&scene, dark);
    let hits = MediaControlFrameSupport::diagram_action_hits(&scene)?;
    let fill = color(&scene.theme, "selection")?;

    assert_eq!(
        1,
        hits.len(),
        "KatanA normal diagram top control exposes fullscreen only"
    );
    for action_hit in hits {
        assert_transparent_hit(&canvas, &action_hit, fill, dark);
    }
    let hits = MediaControlFrameSupport::diagram_action_hits(&scene)?;
    assert_no_selection_fill_between_controls(&canvas, &hits, fill, dark);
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
    for action_hit in &internal_hits {
        assert_transparent_internal_hit(&canvas, action_hit, fill, dark);
    }
    assert_no_selection_fill_between_internal_controls(&canvas, &internal_hits, fill, dark);
    Ok(())
}

fn internal_diagram_control_hits(scene: &crate::preview::PreviewScene) -> Vec<InternalControlHit> {
    UiTreeSurfaceHost::new(scene.theme.clone())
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
                left: super::support::FRAME_PREVIEW_LEFT + hit.rect.x,
                top: super::support::FRAME_PREVIEW_TOP + hit.rect.y,
                right: super::support::FRAME_PREVIEW_LEFT + hit.rect.x + hit.rect.width,
                bottom: super::support::FRAME_PREVIEW_TOP + hit.rect.y + hit.rect.height,
            })
        })
        .collect()
}

struct InternalControlHit {
    command: String,
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
}

#[path = "transparent_tests/fill_tests.rs"]
mod fill;

use fill::{
    assert_transparent_hit, assert_transparent_image_control_base, assert_transparent_internal_hit,
};

#[path = "transparent_tests/selection_tests.rs"]
mod selection;

use selection::{
    assert_no_selection_fill_between_controls, assert_no_selection_fill_between_internal_controls,
};
