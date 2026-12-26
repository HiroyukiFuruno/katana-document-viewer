use crate::catalog::StorybookFixture;
use crate::preview::PreviewScene;
use crate::sidebar_settings_state::StorybookSettingsState;
use katana_document_viewer::{ViewerInteractionConfig, ViewerTypographyConfig};
use katana_ui_core::layout::{Column, ScrollArea, ScrollAxis};
use katana_ui_core::molecule::{FileTree, FileTreeItem, FileTreeState, SettingsList};
use katana_ui_core::render_model::UiTree;

#[path = "sidebar_settings.rs"]
pub(crate) mod sidebar_settings;

pub struct StorybookSidebar;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct StorybookSidebarScroll {
    pub(crate) tree_y: u32,
    pub(crate) settings_y: u32,
}

pub(crate) struct StorybookSidebarRequest<'a> {
    pub(crate) fixtures: &'a [StorybookFixture],
    pub(crate) selected_index: usize,
    pub(crate) scene: Option<&'a PreviewScene>,
    pub(crate) dark: bool,
    pub(crate) interaction: &'a ViewerInteractionConfig,
    pub(crate) typography: ViewerTypographyConfig,
    pub(crate) file_tree_state: FileTreeState,
    pub(crate) settings_state: &'a StorybookSettingsState,
    pub(crate) width: usize,
    pub(crate) height: usize,
    pub(crate) preview_width: usize,
    pub(crate) preview_height: usize,
    pub(crate) scroll: StorybookSidebarScroll,
}

pub(crate) struct SettingsListHitContractRequest<'a> {
    pub(crate) scene: Option<&'a PreviewScene>,
    pub(crate) dark: bool,
    pub(crate) interaction: &'a ViewerInteractionConfig,
    pub(crate) typography: ViewerTypographyConfig,
    pub(crate) settings_state: &'a StorybookSettingsState,
    pub(crate) preview_width: usize,
    pub(crate) preview_height: usize,
}

pub(crate) struct StorybookSidebarBoundsRequest<'a> {
    pub(crate) fixtures: &'a [StorybookFixture],
    pub(crate) selected_index: usize,
    pub(crate) scene: Option<&'a PreviewScene>,
    pub(crate) dark: bool,
    pub(crate) interaction: &'a ViewerInteractionConfig,
    pub(crate) typography: ViewerTypographyConfig,
    pub(crate) file_tree_state: &'a FileTreeState,
    pub(crate) settings_state: &'a StorybookSettingsState,
    pub(crate) height: usize,
    pub(crate) preview_width: usize,
    pub(crate) preview_height: usize,
    pub(crate) scroll: StorybookSidebarScroll,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct StorybookSidebarPaneBounds {
    pub(crate) offset_y: f32,
    pub(crate) viewport_height: f32,
    pub(crate) content_height: f32,
}

struct StorybookSettingsListRequest<'a> {
    scene: Option<&'a PreviewScene>,
    dark: bool,
    interaction: &'a ViewerInteractionConfig,
    typography: ViewerTypographyConfig,
    settings_state: &'a StorybookSettingsState,
    width: usize,
    height: usize,
    preview_width: usize,
    preview_height: usize,
    offset_y: u32,
}

pub(crate) fn file_tree(
    fixtures: &[StorybookFixture],
    selected_index: usize,
    state: &FileTreeState,
    width: usize,
    height: usize,
    offset_y: u32,
) -> UiTree {
    let selected = &fixtures[selected_index].label;
    FileTree::render_with_state_and_offset(
        &fixture_items(fixtures, selected),
        selected,
        width as u32,
        (height).max(1) as u32,
        offset_y,
        state,
    )
}

fn settings_list(request: StorybookSettingsListRequest<'_>) -> UiTree {
    let list = sidebar_settings::settings_list(
        request.scene,
        request.dark,
        request.interaction,
        request.typography,
        request.settings_state,
        request.preview_width,
        request.preview_height,
    );
    settings_list_tree(&list, request.width, request.height, request.offset_y)
}

pub(crate) fn settings_list_tree(
    list: &SettingsList,
    width: usize,
    height: usize,
    offset_y: u32,
) -> UiTree {
    let content_height = StorybookSidebar::settings_content_height(list, height);
    UiTree::new(
        ScrollArea::new()
            .axis(ScrollAxis::Vertical)
            .viewport(width as u32, height.max(1) as u32)
            .content_extent(width as u32, content_height.max(1) as u32)
            .offset(0, offset_y)
            .child(list.clone()),
    )
}

pub(crate) fn split_height(height: usize) -> usize {
    (height / 2).max(1)
}

fn clamped_offset(offset_y: u32, content_height: u32, viewport_height: usize) -> f32 {
    let max_offset = content_height.saturating_sub(viewport_height as u32);
    offset_y.min(max_offset) as f32
}

#[cfg(test)]
#[path = "sidebar_tests.rs"]
mod tests;

#[path = "sidebar/render.rs"]
mod render;

#[path = "sidebar/fixture_labels.rs"]
mod fixture_labels;

pub(crate) use fixture_labels::fixture_items;
