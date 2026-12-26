use super::{
    SidebarHit, SidebarHitRequest, SidebarHitResult, SidebarInteraction, StorybookPointer,
    StorybookPointerPosition, StorybookSidebarFrameCacheKey, StorybookSidebarFrameCacheKeyInput,
    StorybookSidebarInteractionCache, StorybookSidebarInteractionSurfaceCache, StorybookWindow,
};

impl StorybookWindow {
    pub(super) fn sidebar_hit(
        &mut self,
        pointer: StorybookPointer,
        width: usize,
        height: usize,
    ) -> Option<SidebarHitResult> {
        self.cache_sidebar_interaction_for_canvas_point(pointer.x, pointer.y, width, height)
            .action
    }

    pub(super) fn sidebar_interaction_for_canvas_point(
        &self,
        x: f32,
        y: f32,
        width: usize,
        height: usize,
    ) -> SidebarInteraction {
        let pointer = StorybookPointerPosition::new(x, y);
        let key = self.sidebar_interaction_surface_cache_key(width, height);
        if let Some(interaction) = self
            .sidebar_interaction_cache
            .as_ref()
            .and_then(|cache| cache.interaction_for(pointer, width, height, &key))
        {
            return interaction;
        }
        if let Some(cache) = self
            .sidebar_interaction_surface_cache
            .as_ref()
            .filter(|cache| cache.matches(&key))
        {
            return cache.canvas_interaction_at(x, y, height);
        }
        self.compute_sidebar_interaction_for_canvas_point(x, y, width, height)
    }

    pub(super) fn cache_sidebar_interaction_for_canvas_point(
        &mut self,
        x: f32,
        y: f32,
        width: usize,
        height: usize,
    ) -> SidebarInteraction {
        let pointer = StorybookPointerPosition::new(x, y);
        let key = self.sidebar_interaction_surface_cache_key(width, height);
        if let Some(interaction) = self
            .sidebar_interaction_cache
            .as_ref()
            .and_then(|cache| cache.interaction_for(pointer, width, height, &key))
        {
            return interaction;
        }
        let interaction =
            self.cached_sidebar_interaction_for_canvas_point_with_key(x, y, width, height, &key);
        self.sidebar_interaction_cache = Some(StorybookSidebarInteractionCache::new(
            pointer,
            width,
            height,
            key,
            interaction.clone(),
        ));
        interaction
    }

    fn cached_sidebar_interaction_for_canvas_point_with_key(
        &mut self,
        x: f32,
        y: f32,
        width: usize,
        height: usize,
        key: &StorybookSidebarFrameCacheKey,
    ) -> SidebarInteraction {
        if !self
            .sidebar_interaction_surface_cache
            .as_ref()
            .is_some_and(|cache| cache.matches(key))
        {
            let surface = SidebarHit::interaction_surface(&SidebarHitRequest {
                fixtures: &self.catalog.fixtures,
                selected_index: self.selected_index,
                scene: self.scene.as_ref(),
                dark: self.dark,
                interaction: &self.interaction,
                typography: self.typography,
                settings_state: self.settings_state.clone(),
                file_tree_state: self.file_tree_state.clone(),
                scroll: self.sidebar_scroll,
                width,
                height,
            });
            #[cfg(test)]
            {
                self.sidebar_interaction_surface_cache_misses += 1;
            }
            self.sidebar_interaction_surface_cache = Some(
                StorybookSidebarInteractionSurfaceCache::new(key.clone(), surface),
            );
        }
        self.sidebar_interaction_surface_cache.as_ref().map_or_else(
            || self.compute_sidebar_interaction_for_canvas_point(x, y, width, height),
            |cache| cache.canvas_interaction_at(x, y, height),
        )
    }

    fn sidebar_interaction_surface_cache_key(
        &self,
        width: usize,
        height: usize,
    ) -> StorybookSidebarFrameCacheKey {
        let mut file_tree_state = self.file_tree_state.clone();
        file_tree_state.set_hovered_item(None);
        let mut settings_state = self.settings_state.clone();
        settings_state.set_hovered_node_id(None);
        StorybookSidebarFrameCacheKey::new(StorybookSidebarFrameCacheKeyInput {
            width,
            height,
            selected_index: self.selected_index,
            scroll: self.sidebar_scroll,
            file_tree_state,
            settings_state,
            dark: self.dark,
            interaction: self.interaction.clone(),
            typography: self.typography,
            scene: self.scene.as_ref(),
        })
    }

    pub(in crate::window) fn compute_sidebar_interaction_for_canvas_point(
        &self,
        x: f32,
        y: f32,
        width: usize,
        height: usize,
    ) -> SidebarInteraction {
        SidebarHit::interaction(
            x,
            y,
            SidebarHitRequest {
                fixtures: &self.catalog.fixtures,
                selected_index: self.selected_index,
                scene: self.scene.as_ref(),
                dark: self.dark,
                interaction: &self.interaction,
                typography: self.typography,
                settings_state: self.settings_state.clone(),
                file_tree_state: self.file_tree_state.clone(),
                scroll: self.sidebar_scroll,
                width,
                height,
            },
        )
    }
}
