use super::{ViewerHtmlRole, ViewerNodeKind, ViewerNodeMetrics};
use crate::viewer::settings_update::ViewerTypographyConfig;
#[test]
fn alert_height_uses_measured_body_rows_and_preserves_padding() {
    let typography = ViewerTypographyConfig {
        preview_font_size: 14,
    };
    let metrics = super::ViewerNodePlanMetrics::new(17.0, [30.0; 6]);
    let kind = ViewerNodeKind::Alert {
        label: "NOTE".to_string(),
    };
    let measured = ViewerNodeMetrics::block_height_with_profile(
        &kind,
        "NOTE: body",
        typography,
        1200,
        Some(&metrics),
    );
    let default =
        ViewerNodeMetrics::block_height_with_profile(&kind, "NOTE: body", typography, 1200, None);
    assert_eq!(measured, 2.0 * 17.0 + super::ALERT_VERTICAL_PADDING);
    assert_eq!(
        default,
        2.0 * ViewerNodeMetrics::body_line_height(typography) + super::ALERT_VERTICAL_PADDING
    );
}

#[test]
fn html_heading_uses_measured_heading_row() {
    let typography = ViewerTypographyConfig {
        preview_font_size: 14,
    };
    let metrics = super::ViewerNodePlanMetrics::new(17.0, [30.0; 6]);
    let heading = ViewerNodeKind::Html {
        role: ViewerHtmlRole::Heading {
            level: 2,
            alignment: super::super::types::ViewerHtmlAlignment::Left,
        },
    };
    assert_eq!(
        ViewerNodeMetrics::block_height_with_profile(
            &heading,
            "heading",
            typography,
            1200,
            Some(&metrics),
        ),
        30.0
    );
}

#[test]
fn html_accordion_uses_measured_body_rows() {
    let typography = ViewerTypographyConfig {
        preview_font_size: 14,
    };
    let metrics = super::ViewerNodePlanMetrics::new(17.0, [30.0; 6]);
    let accordion = ViewerNodeKind::Html {
        role: ViewerHtmlRole::Accordion,
    };
    assert_eq!(
        ViewerNodeMetrics::block_height_with_profile(
            &accordion,
            "body",
            typography,
            1200,
            Some(&metrics),
        ),
        34.0
    );
}

#[test]
fn measured_heading_height_is_used_by_block_height() {
    let typography = ViewerTypographyConfig {
        preview_font_size: 14,
    };
    let metrics = super::ViewerNodePlanMetrics::new(20.0, [30.0; 6]);
    assert_eq!(
        30.0,
        ViewerNodeMetrics::block_height_with_profile(
            &ViewerNodeKind::Heading { level: 2 },
            "short",
            typography,
            80,
            Some(&metrics),
        ),
    );
}

#[test]
fn markdown_heading_height_grows_for_long_level_2_title() {
    let typography = ViewerTypographyConfig {
        preview_font_size: 24,
    };
    let short =
        ViewerNodeMetrics::block_height(&ViewerNodeKind::Heading { level: 2 }, "short", typography);
    let long = ViewerNodeMetrics::block_height(
        &ViewerNodeKind::Heading { level: 2 },
        &"a".repeat(64),
        typography,
    );
    assert!(long > short);
}
