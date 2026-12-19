use super::{scroll_redraw_band_y_for_diagram_boundaries, sensitive_scroll_redraw_kind};
use katana_document_viewer::{ViewerNodeKind, ViewerRect};

#[test]
fn table_remains_scroll_redraw_sensitive_after_heading_shift() {
    assert!(sensitive_scroll_redraw_kind(&ViewerNodeKind::Table, 1.0));
    assert!(!sensitive_scroll_redraw_kind(
        &ViewerNodeKind::Paragraph,
        95.0
    ));
    assert!(sensitive_scroll_redraw_kind(
        &ViewerNodeKind::Paragraph,
        96.0
    ));
}

#[test]
fn diagram_boundary_extends_redraw_band_at_boundary_offsets() {
    let current_scroll_y = 8_343.0;
    let viewport_height = 600;
    let default_band_y = 520;
    for offset in [-1.0, 0.0, 1.0] {
        let boundary = ViewerRect {
            x: 0.0,
            y: current_scroll_y + default_band_y as f32 - 58.0 + offset,
            width: 240.0,
            height: 178.0,
        };
        assert_eq!(
            (default_band_y as f32 - 58.0 + offset).floor() as usize,
            scroll_redraw_band_y_for_diagram_boundaries(
                &[boundary],
                current_scroll_y,
                viewport_height,
                default_band_y,
            )
        );
    }
}

#[test]
fn diagram_boundary_outside_redraw_band_keeps_default_start() {
    let boundary = ViewerRect {
        x: 0.0,
        y: 8_343.0 + 640.0,
        width: 240.0,
        height: 120.0,
    };
    assert_eq!(
        520,
        scroll_redraw_band_y_for_diagram_boundaries(&[boundary], 8_343.0, 600, 520)
    );
}
