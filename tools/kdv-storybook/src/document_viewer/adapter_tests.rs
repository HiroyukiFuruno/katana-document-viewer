use super::{KucViewerAdapter, KucViewerConfig, table_cell_height};
use katana_document_viewer::ViewerViewport;
use katana_ui_core::theme::ThemeSnapshot;

#[test]
fn table_cell_height_snaps_single_lines_without_shortening_wrapped_text() {
    assert_eq!(table_cell_height(20.272, 1), 20.0);
    assert_eq!(table_cell_height(20.272, 3), 61.0);
    assert_eq!(table_cell_height(20.272, 100), 2028.0);
    assert_eq!(table_cell_height(21.0, 1), 21.0);
}

#[test]
fn preview_content_and_media_width_split_matches_katana_preview_contract() {
    let config = KucViewerConfig::new(
        "preview",
        ViewerViewport {
            width: 1280.0,
            height: 720.0,
        },
    );

    assert_eq!(1280, KucViewerAdapter::content_width(1280.0, &config));
    assert_eq!(1280, KucViewerAdapter::media_content_width(1280.0, &config));
    assert_eq!(0, KucViewerAdapter::padding_horizontal(&config));
    assert_eq!(0, KucViewerAdapter::padding_right(&config));
}

#[test]
fn interactive_content_roi_has_no_internal_top_padding() {
    let light = KucViewerConfig::new(
        "preview-light",
        ViewerViewport {
            width: 1280.0,
            height: 720.0,
        },
    );
    let dark = KucViewerConfig::new(
        "preview-dark",
        ViewerViewport {
            width: 1280.0,
            height: 720.0,
        },
    )
    .theme(ThemeSnapshot::dark());

    assert_eq!(0, KucViewerAdapter::padding_top(&light));
    assert_eq!(0, KucViewerAdapter::padding_top(&dark));
}

#[test]
fn export_content_width_keeps_document_page_padding() {
    let mut config = KucViewerConfig::new(
        "export",
        ViewerViewport {
            width: 1280.0,
            height: 720.0,
        },
    );
    config.export_surface = true;

    assert_eq!(1168, KucViewerAdapter::content_width(1280.0, &config));
    assert_eq!(56, KucViewerAdapter::padding_top(&config));
    assert_eq!(56, KucViewerAdapter::padding_right(&config));
}
