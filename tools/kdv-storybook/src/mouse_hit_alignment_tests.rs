use super::StorybookMouse;
use super::mouse_test_support::{
    WINDOW_HEIGHT, WINDOW_WIDTH, pointer_for_task, sample_basic_scene,
    sample_diagram_controls_scene,
};
use katana_document_viewer::ViewerCommand;

#[path = "mouse_hit_alignment_scroll_tests.rs"]
mod scroll_tests;
#[path = "mouse_hit_alignment_support.rs"]
mod support;

use support::{CanvasPointer, hit_for_link_label, hit_for_media_action, hit_for_task_marker};

#[test]
fn link_hit_rect_center_click_matches_kuc_drawn_action() -> Result<(), Box<dyn std::error::Error>> {
    let scene = sample_basic_scene()?;
    let hit = hit_for_link_label(&scene, "Normal link")?;
    let pointer = CanvasPointer::from_hit_rect_center(&hit);
    let command = StorybookMouse::command_for_click(
        &scene,
        pointer.scroll_y,
        pointer.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing link command at KUC hit rect center"))?;
    let ViewerCommand::Link(link) = command else {
        return Err(std::io::Error::other("expected link command at hit rect center").into());
    };
    assert_eq!("https://github.com", link.uri);
    Ok(())
}

#[test]
fn task_hit_rect_center_click_toggles_task() -> Result<(), Box<dyn std::error::Error>> {
    let scene = sample_basic_scene()?;
    let hit = hit_for_task_marker(&scene, "[ ]")?;
    let pointer = CanvasPointer::from_hit_rect_center(&hit);
    let command = StorybookMouse::command_for_click(
        &scene,
        pointer.scroll_y,
        pointer.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing task command at KUC hit rect center"))?;
    assert!(matches!(command, ViewerCommand::Task(_)));
    Ok(())
}

#[test]
fn task_test_pointer_uses_kuc_hit_rect_center() -> Result<(), Box<dyn std::error::Error>> {
    let scene = sample_basic_scene()?;
    let hit = hit_for_task_marker(&scene, "[ ]")?;
    let pointer = pointer_for_task(&scene, "[ ]")?;
    let (center_x, center_y) = hit.center_point();
    let area = crate::layout::StorybookPreviewArea::for_window(
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        pointer.scroll_y,
    );
    let (document_x, document_y) = area
        .document_point(pointer.pointer.x, pointer.pointer.y)
        .ok_or_else(|| std::io::Error::other("task pointer outside preview area"))?;
    assert_eq!(center_x.round(), document_x.round());
    assert_eq!(center_y.round(), document_y.round());
    Ok(())
}

#[test]
fn diagram_control_hit_rect_center_click_matches_drawn_button()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = sample_diagram_controls_scene()?;
    let hit = hit_for_media_action(&scene, "fullscreen")?;
    let pointer = CanvasPointer::from_hit_rect_center(&hit);
    let command = StorybookMouse::command_for_click(
        &scene,
        pointer.scroll_y,
        pointer.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing diagram command at KUC hit rect center"))?;
    assert!(matches!(command, ViewerCommand::Diagram(_)));
    Ok(())
}
