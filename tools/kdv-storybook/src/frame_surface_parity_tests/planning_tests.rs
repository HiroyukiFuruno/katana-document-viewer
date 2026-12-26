use super::*;

impl SurfaceParitySupport {
    pub(super) fn build_parity_scene(
        builder: &PreviewBuilder,
        fixture: &StorybookFixture,
        viewport: ViewerViewport,
        dark: bool,
        interaction: ViewerInteractionConfig,
        accordion_open_overrides: BTreeMap<String, bool>,
    ) -> Result<crate::preview::PreviewScene, Box<dyn std::error::Error>> {
        Self::build_parity_scene_with_surface_attachment(
            builder,
            fixture,
            viewport,
            dark,
            interaction,
            accordion_open_overrides,
            true,
        )
    }

    pub(super) fn build_parity_scene_with_surface_attachment(
        builder: &PreviewBuilder,
        fixture: &StorybookFixture,
        viewport: ViewerViewport,
        dark: bool,
        interaction: ViewerInteractionConfig,
        accordion_open_overrides: BTreeMap<String, bool>,
        attach_surface: bool,
    ) -> Result<crate::preview::PreviewScene, Box<dyn std::error::Error>> {
        builder.build_scene(PreviewBuildRequest {
            fixture,
            viewport,
            dark,
            theme: None,
            interaction,
            mode: ViewerMode::Document,
            typography: Default::default(),
            search: ViewerSearchState::default(),
            diagram_viewports: BTreeMap::new(),
            image_viewports: BTreeMap::new(),
            task_state_overrides: BTreeMap::new(),
            accordion_open_overrides,
            copied_code_node_ids: Default::default(),
            asset_mode: PreviewBuildAssetMode::VisibleAndNearViewport,
            attach_surface,
            export_surface: true,
        })
    }

    pub(super) fn accordion_open_overrides(
        scene: &crate::preview::PreviewScene,
    ) -> BTreeMap<String, bool> {
        let mut overrides = BTreeMap::new();
        Self::collect_accordion_open_overrides(scene.tree.root(), &mut overrides);
        overrides
    }

    pub(super) fn collect_accordion_open_overrides(
        node: &katana_ui_core::render_model::UiNode,
        overrides: &mut BTreeMap<String, bool>,
    ) {
        if node.props().text.role == "html-accordion" {
            overrides.insert(node.id().as_str().to_string(), true);
        }
        for child in node.children() {
            Self::collect_accordion_open_overrides(child, overrides);
        }
    }

    pub(super) fn surface_parity_interaction() -> ViewerInteractionConfig {
        ViewerInteractionConfig {
            hover_highlight_enabled: false,
            selection_enabled: false,
            image_controls_enabled: false,
            diagram_controls_enabled: false,
            code_controls_enabled: false,
        }
    }

    pub(super) fn preview_rgba(canvas: &Canvas, surface_height: u32) -> Vec<u8> {
        let mut rgba = Vec::with_capacity(SURFACE_WIDTH * surface_height as usize * RGBA_CHANNELS);
        let start_x = SIDEBAR_WIDTH + 16;
        let start_y = HEADER_HEIGHT + 16;
        for y in 0..surface_height as usize {
            let row = start_y + y;
            for x in start_x..start_x + SURFACE_WIDTH {
                Self::push_color(&mut rgba, canvas.pixels()[row * canvas.width() + x]);
            }
        }
        rgba
    }

    pub(super) fn push_color(rgba: &mut Vec<u8>, color: u32) {
        rgba.push(((color >> 16) & 0xff) as u8);
        rgba.push(((color >> 8) & 0xff) as u8);
        rgba.push((color & 0xff) as u8);
        rgba.push(0xff);
    }
}
