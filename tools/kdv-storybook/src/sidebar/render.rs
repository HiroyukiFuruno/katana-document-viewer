use super::{
    Column, FileTree, SettingsList, SettingsListHitContractRequest, StorybookSettingsListRequest,
    StorybookSidebar, StorybookSidebarBoundsRequest, StorybookSidebarPaneBounds,
    StorybookSidebarRequest, UiTree, clamped_offset, file_tree, fixture_items, settings_list,
    sidebar_settings, split_height,
};

impl StorybookSidebar {
    pub(crate) fn render(request: StorybookSidebarRequest<'_>) -> UiTree {
        let top_height = split_height(request.height);
        let bottom_height = request.height.saturating_sub(top_height);
        let tree = file_tree(
            request.fixtures,
            request.selected_index,
            &request.file_tree_state,
            request.width,
            top_height,
            request.scroll.tree_y,
        );
        let mut settings = settings_list(StorybookSettingsListRequest {
            scene: request.scene,
            dark: request.dark,
            interaction: request.interaction,
            typography: request.typography,
            settings_state: request.settings_state,
            width: request.width,
            height: bottom_height,
            preview_width: request.preview_width,
            preview_height: request.preview_height,
            offset_y: request.scroll.settings_y,
        });
        if let Some(hovered_id) = request.settings_state.hovered_node_id() {
            settings = settings.with_hovered_node_id(Some(&hovered_id));
        }
        UiTree::new(
            Column::new()
                .child(tree.root().clone())
                .child(settings.root().clone()),
        )
    }

    pub(crate) fn settings_content_height(list: &SettingsList, viewport_height: usize) -> usize {
        viewport_height.max(list.content_height() as usize)
    }

    pub(crate) fn settings_list_for_hit_contract(
        request: SettingsListHitContractRequest<'_>,
    ) -> SettingsList {
        sidebar_settings::settings_list(
            request.scene,
            request.dark,
            request.interaction,
            request.typography,
            request.settings_state,
            request.preview_width,
            request.preview_height,
        )
    }

    pub(crate) fn scroll_bounds(
        request: StorybookSidebarBoundsRequest<'_>,
    ) -> (StorybookSidebarPaneBounds, StorybookSidebarPaneBounds) {
        let top_height = split_height(request.height);
        let bottom_height = request.height.saturating_sub(top_height);
        let selected = &request.fixtures[request.selected_index].label;
        let items = fixture_items(request.fixtures, selected);
        let tree_content_height = FileTree::content_height_with_state(
            &items,
            top_height.max(1) as u32,
            request.file_tree_state,
        );
        let list = sidebar_settings::settings_list(
            request.scene,
            request.dark,
            request.interaction,
            request.typography,
            request.settings_state,
            request.preview_width,
            request.preview_height,
        );
        let settings_content_height = Self::settings_content_height(&list, bottom_height);
        (
            StorybookSidebarPaneBounds {
                offset_y: clamped_offset(request.scroll.tree_y, tree_content_height, top_height),
                viewport_height: top_height.max(1) as f32,
                content_height: tree_content_height as f32,
            },
            StorybookSidebarPaneBounds {
                offset_y: clamped_offset(
                    request.scroll.settings_y,
                    settings_content_height as u32,
                    bottom_height,
                ),
                viewport_height: bottom_height.max(1) as f32,
                content_height: settings_content_height.max(1) as f32,
            },
        )
    }
}
