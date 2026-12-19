use super::*;

pub(super) fn style_count(node: &UiNode, style: &str) -> usize {
    usize::from(
        node.props()
            .style_classes
            .iter()
            .any(|value| value == style),
    ) + node
        .children()
        .iter()
        .map(|child| style_count(child, style))
        .sum::<usize>()
}

pub(super) fn indented_list_node_count(node: &UiNode) -> usize {
    usize::from(matches!(
        node.props().common.margin.left,
        UiDimension::Px(value) if value > 0
    )) + node
        .children()
        .iter()
        .map(indented_list_node_count)
        .sum::<usize>()
}

pub(super) fn action_count(node: &UiNode, action: &str) -> usize {
    usize::from(node.props().interaction.value == action)
        + node
            .children()
            .iter()
            .map(|child| action_count(child, action))
            .sum::<usize>()
}

pub(super) fn role_count(node: &UiNode, role: &str) -> usize {
    usize::from(node.props().text.role == role)
        + node
            .children()
            .iter()
            .map(|child| role_count(child, role))
            .sum::<usize>()
}

pub(super) fn first_node_for_role<'a>(node: &'a UiNode, role: &str) -> Option<&'a UiNode> {
    if node.props().text.role == role {
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| first_node_for_role(child, role))
}

pub(super) fn first_label_for_role(node: &UiNode, role: &str) -> String {
    if node.props().text.role == role {
        return node.props().label.clone();
    }
    for child in node.children() {
        let label = first_label_for_role(child, role);
        if !label.is_empty() {
            return label;
        }
    }
    String::new()
}

pub(super) fn first_node_with_label_fragment<'a>(
    node: &'a UiNode,
    fragment: &str,
) -> Option<&'a UiNode> {
    if node.props().label.contains(fragment) {
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| first_node_with_label_fragment(child, fragment))
}

pub(super) fn text_span_label(node: &UiNode) -> String {
    node.props()
        .text
        .spans
        .iter()
        .map(|span| span.text.as_str())
        .collect()
}

pub(super) fn text_span_texts(node: &UiNode) -> Vec<&str> {
    node.props()
        .text
        .spans
        .iter()
        .map(|span| span.text.as_str())
        .collect()
}

pub(super) fn kind_count(node: &UiNode, expected: UiNodeKind) -> usize {
    usize::from(node.kind() == expected)
        + node
            .children()
            .iter()
            .map(|child| kind_count(child, expected))
            .sum::<usize>()
}

pub(super) fn label_fragment_count(node: &UiNode, fragment: &str) -> usize {
    usize::from(node.props().label.contains(fragment))
        + node
            .children()
            .iter()
            .map(|child| label_fragment_count(child, fragment))
            .sum::<usize>()
}
