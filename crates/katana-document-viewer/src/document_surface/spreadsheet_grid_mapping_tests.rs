use super::{mapping::materialized_cell_content, test_support::sample_materialized_cell};
use crate::{SpreadsheetBorderSideArtifact, SpreadsheetCoordinate};
use katana_ui_core::render_model::UiGridBorderLineStyle;

fn color(bytes: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", bytes[0], bytes[1], bytes[2])
}

#[test]
fn spreadsheet_border_sides_project_to_public_kuc_grid_model() {
    let mut cell = sample_materialized_cell(SpreadsheetCoordinate::new(2, 2));
    cell.borders.right = Some(SpreadsheetBorderSideArtifact {
        style: "double".to_owned(),
        color: Some(color([0x11, 0x33, 0x55])),
    });
    cell.borders.top = Some(SpreadsheetBorderSideArtifact {
        style: "dotted".to_owned(),
        color: Some(color([0xAA, 0x55, 0x00])),
    });
    cell.borders.bottom = Some(SpreadsheetBorderSideArtifact {
        style: "future-visible-style".to_owned(),
        color: Some(color([0x88, 0x44, 0x00])),
    });

    let content = materialized_cell_content(cell);
    let borders = content.appearance.borders;

    assert_eq!(UiGridBorderLineStyle::Thin, borders.left.line_style);
    assert_eq!(Some("#B7C4CE"), borders.left.color.as_deref());
    assert_eq!(UiGridBorderLineStyle::Double, borders.right.line_style);
    assert_eq!(Some("#113355"), borders.right.color.as_deref());
    assert_eq!(UiGridBorderLineStyle::Dotted, borders.top.line_style);
    assert_eq!(Some("#AA5500"), borders.top.color.as_deref());
    assert_eq!(UiGridBorderLineStyle::Solid, borders.bottom.line_style);
    assert_eq!(Some("#884400"), borders.bottom.color.as_deref());
}

#[test]
fn spreadsheet_border_line_styles_project_absence_and_width_values() {
    assert_left_border_line_styles(&[
        ("", UiGridBorderLineStyle::None),
        ("none", UiGridBorderLineStyle::None),
        ("hair", UiGridBorderLineStyle::Hair),
        ("thin", UiGridBorderLineStyle::Thin),
        ("medium", UiGridBorderLineStyle::Medium),
        ("thick", UiGridBorderLineStyle::Thick),
        ("double", UiGridBorderLineStyle::Double),
    ]);
}

#[test]
fn spreadsheet_border_line_styles_project_dotted_and_dash_values() {
    assert_left_border_line_styles(&[
        ("dotted", UiGridBorderLineStyle::Dotted),
        ("dashed", UiGridBorderLineStyle::Dashed),
        ("dashdot", UiGridBorderLineStyle::DashDot),
        ("dash-dot", UiGridBorderLineStyle::DashDot),
        ("dashdotdot", UiGridBorderLineStyle::DashDotDot),
        ("dash-dot-dot", UiGridBorderLineStyle::DashDotDot),
        ("slantdashdot", UiGridBorderLineStyle::SlantDashDot),
        ("slant-dash-dot", UiGridBorderLineStyle::SlantDashDot),
    ]);
}

#[test]
fn spreadsheet_border_line_styles_project_medium_dash_aliases() {
    assert_left_border_line_styles(&[
        ("mediumdashed", UiGridBorderLineStyle::MediumDashed),
        ("medium-dashed", UiGridBorderLineStyle::MediumDashed),
        ("mediumdashdot", UiGridBorderLineStyle::MediumDashDot),
        ("medium-dash-dot", UiGridBorderLineStyle::MediumDashDot),
        ("mediumdashdotdot", UiGridBorderLineStyle::MediumDashDotDot),
        (
            "medium-dash-dot-dot",
            UiGridBorderLineStyle::MediumDashDotDot,
        ),
    ]);
}

#[test]
fn spreadsheet_border_line_styles_project_solid_and_future_visible_values() {
    assert_left_border_line_styles(&[
        ("solid", UiGridBorderLineStyle::Solid),
        ("future-visible-style", UiGridBorderLineStyle::Solid),
    ]);
}

fn assert_left_border_line_styles(cases: &[(&str, UiGridBorderLineStyle)]) {
    for &(style, expected) in cases {
        let mut cell = sample_materialized_cell(SpreadsheetCoordinate::new(2, 2));
        cell.borders.left = Some(SpreadsheetBorderSideArtifact {
            style: style.to_owned(),
            color: Some(color([0x11, 0x33, 0x55])),
        });

        let content = materialized_cell_content(cell);
        assert_eq!(
            expected, content.appearance.borders.left.line_style,
            "{style}"
        );
        assert_eq!(
            Some("#113355"),
            content.appearance.borders.left.color.as_deref(),
            "{style}"
        );
    }
}
