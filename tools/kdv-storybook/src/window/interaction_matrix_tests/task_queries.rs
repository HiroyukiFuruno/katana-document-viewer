use super::*;

pub(super) fn node_value_for_state<'a>(
    node: &'a UiNode,
    state_id: &str,
) -> Result<&'a str, std::io::Error> {
    if node.props().state_id.as_str() == state_id {
        return Ok(node.props().interaction.value.as_str());
    }
    node.children()
        .iter()
        .find_map(|child| node_value_for_state(child, state_id).ok())
        .ok_or_else(|| {
            std::io::Error::other(format!(
                "state node missing: requested={state_id} available={:?}",
                task_state_ids(node)
            ))
        })
}

pub(super) fn task_state_ids(node: &UiNode) -> Vec<String> {
    let mut values = Vec::new();
    collect_task_state_ids(node, &mut values);
    values
}

pub(super) fn task_state_values(node: &UiNode) -> BTreeMap<String, String> {
    let mut values = BTreeMap::new();
    collect_task_state_values(node, &mut values);
    values
}

pub(super) fn collect_task_state_values(node: &UiNode, values: &mut BTreeMap<String, String>) {
    if node.props().state_id.as_str().starts_with("ui-task-state:") {
        values.insert(
            node.props().state_id.as_str().to_string(),
            node.props().interaction.value.clone(),
        );
    }
    for child in node.children() {
        collect_task_state_values(child, values);
    }
}

pub(super) fn collect_task_state_ids(node: &UiNode, values: &mut Vec<String>) {
    if node.props().state_id.as_str().starts_with("ui-task-state:") {
        values.push(node.props().state_id.as_str().to_string());
    }
    for child in node.children() {
        collect_task_state_ids(child, values);
    }
}

pub(super) fn only_task_override(
    storybook: &super::super::StorybookWindow,
    expected: ViewerTaskState,
) -> Result<String, std::io::Error> {
    let mut overrides = storybook.task_state_overrides.iter();
    let Some((state_id, state)) = overrides.next() else {
        return Err(std::io::Error::other("task override missing"));
    };
    if overrides.next().is_some() {
        return Err(std::io::Error::other("multiple task overrides"));
    }
    assert_eq!(expected, *state);
    Ok(state_id.clone())
}
