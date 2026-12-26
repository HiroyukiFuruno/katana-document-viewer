use super::*;

pub(super) fn assert_blockquote_labels(children: &[UiNode]) {
    assert_eq!(
        "Outer quote",
        children[OUTER_QUOTE_CHILD_INDEX].props().label
    );
    assert_eq!(
        "Inner quote",
        children[INNER_QUOTE_CHILD_INDEX].props().label
    );
    assert_eq!("List item", children[LIST_QUOTE_CHILD_INDEX].props().label);
    assert_eq!(
        "let quoted_code = true;",
        children[QUOTED_CODE_CHILD_INDEX].props().label
    );
}

pub(super) fn assert_quoted_code_node(node: &UiNode) {
    assert_eq!("code", node.props().text.role);
    assert!(
        node.props()
            .text
            .spans
            .iter()
            .any(|span| span.style.color_rgba[RGBA_ALPHA_INDEX] > 0),
        "quoted code must carry syntax-colored spans"
    );
}

pub(super) fn assert_blockquote_styles(children: &[UiNode]) {
    assert_margin_left_px(
        &children[OUTER_QUOTE_CHILD_INDEX],
        OUTER_QUOTE_MARGIN_LEFT_PX,
    );
    assert_margin_left_px(
        &children[INNER_QUOTE_CHILD_INDEX],
        INNER_QUOTE_MARGIN_LEFT_PX,
    );
    assert_padding_left_px(
        &children[LIST_QUOTE_CHILD_INDEX],
        LIST_QUOTE_PADDING_LEFT_PX,
    );
    assert_quote_background_theme_slot(children);
    assert_no_quote_style_classes(children);
    assert!(!has_style_class(
        &children[QUOTED_CODE_CHILD_INDEX],
        "kdv-document-code"
    ));
    assert!(
        children[QUOTED_CODE_CHILD_INDEX]
            .props()
            .common
            .border
            .visible
    );
    assert_eq!(
        UiDimension::Px(QUOTED_CODE_PADDING_LEFT_PX),
        children[QUOTED_CODE_CHILD_INDEX]
            .props()
            .common
            .padding
            .left
    );
    assert_eq!(
        UiDimension::Px(QUOTED_CODE_PADDING_TOP_PX),
        children[QUOTED_CODE_CHILD_INDEX].props().common.padding.top
    );
    assert_margin_left_px(
        &children[QUOTED_CODE_CHILD_INDEX],
        OUTER_QUOTE_MARGIN_LEFT_PX,
    );
}

pub(super) fn assert_quote_background_theme_slot(children: &[UiNode]) {
    for node in children {
        assert_eq!("quote-background", node.props().common.theme_slot);
    }
}

pub(super) fn assert_blockquote_heights(children: &[UiNode]) {
    assert_eq!(
        UiDimension::Px(OUTER_QUOTE_HEIGHT_PX),
        children[OUTER_QUOTE_CHILD_INDEX].props().common.height
    );
    assert_eq!(
        UiDimension::Px(QUOTED_CODE_HEIGHT_PX),
        children[QUOTED_CODE_CHILD_INDEX].props().common.height
    );
}
