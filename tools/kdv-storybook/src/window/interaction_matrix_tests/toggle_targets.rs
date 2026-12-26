use super::*;

#[derive(Clone, Copy, Debug)]
pub(super) enum ToggleEdge {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum HorizontalEdge {
    Left,
    Right,
}

pub(super) fn settings_toggle_edge_point(
    storybook: &super::super::StorybookWindow,
    edge: ToggleEdge,
) -> Result<(f32, f32), Box<dyn std::error::Error>> {
    let target = settings_field_target(storybook, StorybookSettingsField::Dark)?;
    let half_width = target.center_x - target.left;
    let y = SIDEBAR_CONTENT_INSET as f32 + target.center_y;
    let x = match edge {
        ToggleEdge::Left => sidebar_content_x() as f32 + target.left + 1.0,
        ToggleEdge::Right => sidebar_content_x() as f32 + target.center_x + half_width - 1.0,
    };
    Ok((x, y))
}

pub(super) fn is_hover_highlight_enabled(storybook: &super::super::StorybookWindow) -> bool {
    storybook.interaction.hover_highlight_enabled
}

pub(super) fn is_selection_enabled(storybook: &super::super::StorybookWindow) -> bool {
    storybook.interaction.selection_enabled
}

pub(super) fn is_image_controls_enabled(storybook: &super::super::StorybookWindow) -> bool {
    storybook.interaction.image_controls_enabled
}

pub(super) fn is_diagram_controls_enabled(storybook: &super::super::StorybookWindow) -> bool {
    storybook.interaction.diagram_controls_enabled
}

pub(super) fn is_code_controls_enabled(storybook: &super::super::StorybookWindow) -> bool {
    storybook.interaction.code_controls_enabled
}

pub(super) fn section_header_edge_point(
    storybook: &super::super::super::StorybookWindow,
    section_id: &str,
    edge: HorizontalEdge,
) -> Result<(f32, f32), Box<dyn std::error::Error>> {
    let target = settings_section_target(storybook, section_id)?;
    if target.right <= target.left + 2.0 {
        return Err(std::io::Error::other(format!(
            "settings section hit rect is too narrow: {section_id}"
        ))
        .into());
    }
    let y = SIDEBAR_CONTENT_INSET as f32 + target.center_y;
    let x = match edge {
        HorizontalEdge::Left => sidebar_content_x() as f32 + target.left + 1.0,
        HorizontalEdge::Right => sidebar_content_x() as f32 + target.right - 1.0,
    };
    Ok((x, y))
}
