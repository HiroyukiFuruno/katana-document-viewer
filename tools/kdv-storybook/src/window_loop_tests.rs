use super::{
    FrameLoopChanges, StorybookFrameCache, StorybookWindow, default_storybook_scale_factor,
    interactive_window_size, render_size_for_window,
};
use crate::args::StorybookArgs;
use crate::canvas::Canvas;
use crate::catalog::{FixtureCatalog, StorybookFixture};
use crate::layout::{preview_content_width, preview_viewport_height};
use crate::media_host_action::StorybookMediaHostAction;
use crate::preview::PreviewBuilder;
use crate::window_host_event::StorybookHostEvent;
use katana_document_viewer::{DiagramViewportState, ViewerMediaControlKind};
use katana_ui_core::render_model::UiHostActionPlan;
use std::path::PathBuf;
use std::time::Duration;

const TEST_WINDOW_WIDTH: usize = 1280;
const TEST_WINDOW_HEIGHT: usize = 900;

#[test]
fn window_loop_delegates_window_presentation_to_kuc() {
    let source = concat!(
        include_str!("window_loop/presentation.rs"),
        include_str!("window_loop/redraw_tests_support.rs")
    );

    assert!(source.contains("present_frame_for_window"));
    assert!(!source.contains("fn should_present_physical_frame_directly"));
    assert!(!source.contains("fn should_present_cached_frame_directly"));
    assert!(!source.contains("scale_factor() > 1.0"));
    assert!(!source.contains("present_frame(frame.canvas()"));
}

#[test]
fn diagram_screenshot_current_alias_keeps_initial_frame_not_mutated_control_state() {
    let source = include_str!("window_loop/diagram_capture.rs").replace("\r\n", "\n");

    assert!(source.contains("let base = self.presented_frame_for_current_window(width, height)?;"));
    assert!(source.contains("let mut last = base.clone();"));
    assert!(
        source.contains("write_canvas_png_with_current_alias(\n            &self.args.screenshot_output,\n            &base,")
    );
    assert!(
        !source.contains("write_canvas_png_with_current_alias(\n            &self.args.screenshot_output,\n            &last,")
    );
}

#[test]
fn diagram_screenshot_fullscreen_smoke_uses_window_viewport_height()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook("katana/sample_diagrams.md");
    storybook
        .update_full_height_diagram_scene_for_window_smoke(TEST_WINDOW_WIDTH, TEST_WINDOW_HEIGHT)?;
    let node_id =
        first_media_action_node_id(&storybook, ViewerMediaControlKind::Diagram, "fullscreen")?;
    storybook.diagram_viewports.insert(
        node_id,
        DiagramViewportState {
            fullscreen_open: true,
            ..DiagramViewportState::default()
        },
    );

    storybook
        .update_full_height_diagram_scene_for_window_smoke(TEST_WINDOW_WIDTH, TEST_WINDOW_HEIGHT)?;
    let frame = storybook.render_canvas(TEST_WINDOW_WIDTH, TEST_WINDOW_HEIGHT);
    let visible = non_background_pixels(&frame);

    assert!(
        visible > 800,
        "fullscreen screenshot smoke must keep the active diagram and controls inside the window viewport: visible={visible}"
    );
    Ok(())
}

#[test]
fn diagram_fullscreen_host_event_is_overlay_only_and_does_not_native_fullscreen() {
    let mut storybook = storybook("katana/sample_diagrams.md");
    storybook
        .host_events
        .push(StorybookHostEvent::DiagramFullscreen {
            node_id: "diagram-1".to_string(),
            open: true,
        });

    assert!(storybook.drain_diagram_fullscreen_events());
    assert!(
        storybook.host_events.is_empty(),
        "diagram fullscreen host event is a typed overlay notification and must be consumed without OS window side effects"
    );

    storybook
        .host_events
        .push(StorybookHostEvent::DiagramFullscreen {
            node_id: "diagram-1".to_string(),
            open: false,
        });

    assert!(storybook.drain_diagram_fullscreen_events());
    assert!(storybook.host_events.is_empty());
}

fn storybook(label: &str) -> StorybookWindow {
    StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: vec![StorybookFixture {
                label: label.to_string(),
                path: fixture_path(&format!("assets/fixtures/{label}")),
            }],
        },
        PreviewBuilder::default(),
    )
}

fn first_media_action_node_id(
    storybook: &StorybookWindow,
    kind: ViewerMediaControlKind,
    command: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    UiHostActionPlan::collect_from_tree(&scene.tree)
        .into_iter()
        .filter_map(|plan| {
            let action =
                StorybookMediaHostAction::from_host_action_plan(&plan)?.into_viewer_action();
            (action.kind == kind && action.command == command).then_some(action.node_id)
        })
        .find(|node_id| scene.target_for_node_id(node_id).is_some())
        .ok_or_else(|| std::io::Error::other("media action node id missing").into())
}

fn non_background_pixels(canvas: &Canvas) -> usize {
    let background = canvas.pixels().first().copied().unwrap_or_default();
    canvas
        .pixels()
        .iter()
        .filter(|pixel| **pixel != background)
        .count()
}

fn fixture_path(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../{path}"))
}

#[path = "window_loop_tests/scheduling.rs"]
mod scheduling;
#[path = "window_loop_tests/sizing.rs"]
mod sizing;
