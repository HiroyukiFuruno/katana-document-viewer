use super::*;

#[test]
fn interaction_loop_delay_accounts_for_frame_elapsed_time() {
    let delay =
        FrameLoopChanges::scroll_changed().delay_after_frame(false, Duration::from_millis(5));

    assert_eq!(Duration::from_millis(3), delay);
}

#[test]
fn scene_loop_delay_accounts_for_frame_elapsed_time() {
    let delay =
        FrameLoopChanges::scene_changed().delay_after_frame(false, Duration::from_millis(11));

    assert_eq!(Duration::from_millis(5), delay);
}

#[test]
fn interaction_loop_does_not_sleep_after_over_budget_frame() {
    let delay =
        FrameLoopChanges::scroll_changed().delay_after_frame(false, Duration::from_millis(9));

    assert_eq!(Duration::ZERO, delay);
}

#[test]
fn scroll_loop_defers_asset_update() {
    assert!(FrameLoopChanges::scroll_changed().should_defer_asset_update());
    assert!(FrameLoopChanges::input_changed().should_defer_asset_update());
    assert!(!FrameLoopChanges::hover_changed().should_defer_asset_update());
    assert!(!FrameLoopChanges::scene_changed().should_defer_asset_update());
}

#[test]
fn scroll_loop_pauses_loading_animation() {
    assert!(FrameLoopChanges::scroll_changed().should_pause_loading_animation());
    assert!(FrameLoopChanges::input_changed().should_pause_loading_animation());
    assert!(!FrameLoopChanges::asset_changed().should_pause_loading_animation());
    assert!(!FrameLoopChanges::idle().should_pause_loading_animation());
}

#[test]
fn preview_scroll_with_pointer_motion_keeps_delta_redraw_path() {
    assert!(
        FrameLoopChanges::scroll_and_input_changed().can_redraw_preview_only(false),
        "trackpad scroll normally arrives with pointer/input state and must not force full preview redraw"
    );
}

#[test]
fn pure_input_change_still_requires_full_redraw() {
    assert!(!FrameLoopChanges::input_changed().can_redraw_preview_only(false));
}
