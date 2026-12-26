use super::*;

pub(super) fn paragraph_link_pointer(
    scene: &PreviewScene,
) -> Result<LinkPointer, Box<dyn std::error::Error>> {
    let hits = StorybookHostActionHits::hits(scene, WINDOW_WIDTH);
    for hit in hits {
        let Some(UiTextSpanAction::OpenLink { target }) = hit.action.text_span_action() else {
            continue;
        };
        if hit.action.label != "日本語" || target != "sample_basic.ja.md" {
            continue;
        }
        let (document_x, document_y) = hit.center_point();
        let scroll_y = (document_y - 120.0).max(0.0);
        let area = StorybookPreviewArea::for_window(WINDOW_WIDTH, WINDOW_HEIGHT, scroll_y);
        let (x, y) = area.canvas_point_for_document_point(document_x, document_y);
        let pointer = StorybookPointer::new(x, y, StorybookMouseButton::Left);
        let Some(ViewerCommand::Link(command)) = StorybookMouse::command_for_click(
            scene,
            scroll_y,
            pointer,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
        ) else {
            continue;
        };
        if command.target.source.raw.text.contains("- [Normal link]") {
            continue;
        }
        return Ok(LinkPointer { pointer, scroll_y });
    }
    Err(std::io::Error::other("missing paragraph link hit").into())
}

pub(super) struct LinkPointer {
    pub(super) pointer: StorybookPointer,
    pub(super) scroll_y: f32,
}
