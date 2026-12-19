use super::{
    CROP_HEIGHT, Canvas, KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
    KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH, KATANA_REFERENCE_DEVICE_SCALE, KucThemeBridge,
    LEGACY_SCORE_RENDER_SCALE, PREVIEW_FONT_SIZE, PreviewBuilder, PreviewCrop, PreviewCropRender,
    SURFACE_WIDTH, StorybookFixture, StorybookPalette, SurfaceArea, ViewerInteractionConfig,
    ViewerTypographyConfig, ViewerViewport, canvas_to_logical_rgba, workspace_root,
};

impl PreviewCrop {
    pub(super) fn render_storybook_tall_diagram_crop() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self::render_storybook_top_with_canvas_scales(
            "katana/sample_diagrams.md",
            (KATANA_REFERENCE_DEVICE_SCALE, KATANA_REFERENCE_DEVICE_SCALE),
            (KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH, 2_680),
            (SURFACE_WIDTH, 2_890),
            true,
        )?
        .crop)
    }

    pub(super) fn load(relative_path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let image = image::open(workspace_root()?.join(relative_path))?.to_rgba8();
        Ok(Self {
            width: image.width() as usize,
            height: image.height() as usize,
            rgba: image.into_raw(),
        })
    }

    pub(super) fn render_storybook_top_score_crop(
        path: &str,
        dark: bool,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self::render_storybook_top_score_crop_info(path, dark)?.crop)
    }

    pub(super) fn render_storybook_top_score_crop_info(
        path: &str,
        dark: bool,
    ) -> Result<PreviewCropRender, Box<dyn std::error::Error>> {
        let capture = ScoreCapture::for_fixture(path);
        Self::render_storybook_top_with_canvas_scales(
            path,
            (capture.layout_scale, capture.raster_scale),
            (capture.logical_width, capture.logical_height),
            (SURFACE_WIDTH, CROP_HEIGHT),
            dark,
        )
    }

    pub(super) fn render_storybook_top_with_canvas_scales(
        path: &str,
        canvas_scales: (f32, f32),
        render_size: (usize, usize),
        crop_size: (usize, usize),
        dark: bool,
    ) -> Result<PreviewCropRender, Box<dyn std::error::Error>> {
        let (layout_scale, raster_scale) = canvas_scales;
        let (render_width, render_height) = render_size;
        let (crop_width, crop_height) = crop_size;
        let scene = Self::render_score_scene_for_viewport(path, render_width, render_height, dark)?;
        let background = StorybookPalette::new(dark).preview_background();
        let mut canvas = Canvas::new_scaled_with_raster_scale(
            render_width,
            render_height,
            layout_scale,
            raster_scale,
            background,
        )
        .with_reference_capture_image_surface_extents();
        KucThemeBridge::document_host_with_typography(
            scene.theme.clone(),
            scene.document_typography,
        )
        .render(
            &mut canvas,
            scene.tree.root(),
            SurfaceArea {
                x: 0,
                y: 0,
                width: render_width,
                height: render_height,
                scroll_y: 0.0,
            },
        );
        let physical_width = canvas.width();
        let physical_height = canvas.height();
        let rgba = canvas_to_logical_rgba(&canvas, crop_width, crop_height);
        let crop = Self {
            width: crop_width,
            height: crop_height,
            rgba,
        };
        Ok(PreviewCropRender {
            crop,
            rendered_logical_width: render_width,
            rendered_logical_height: render_height,
            rendered_physical_width: physical_width,
            rendered_physical_height: physical_height,
            crop_physical_width: physical_width,
            crop_physical_height: physical_height,
        })
    }

    pub(super) fn render_score_scene(
        path: &str,
        dark: bool,
    ) -> Result<crate::preview::PreviewScene, Box<dyn std::error::Error>> {
        Self::render_score_scene_for_viewport(path, SURFACE_WIDTH, CROP_HEIGHT, dark)
    }

    pub(super) fn render_score_scene_for_viewport(
        path: &str,
        width: usize,
        height: usize,
        dark: bool,
    ) -> Result<crate::preview::PreviewScene, Box<dyn std::error::Error>> {
        let fixture = StorybookFixture {
            label: path.to_string(),
            path: workspace_root()?.join(format!("assets/fixtures/{path}")),
        };
        PreviewBuilder::default().build_with_typography_and_interaction(
            &fixture,
            ViewerViewport {
                width: width as f32,
                height: height as f32,
            },
            dark,
            ViewerTypographyConfig {
                preview_font_size: PREVIEW_FONT_SIZE,
            },
            score_visual_interaction(),
        )
    }

    pub(super) fn pixel(&self, x: usize, y: usize) -> [u8; 4] {
        let index = (y * self.width + x) * 4;
        [
            self.rgba[index],
            self.rgba[index + 1],
            self.rgba[index + 2],
            self.rgba[index + 3],
        ]
    }

    pub(super) fn brightness(&self, x: usize, y: usize) -> u8 {
        let [red, green, blue, _alpha] = self.pixel(x, y);
        ((u16::from(red) + u16::from(green) + u16::from(blue)) / 3) as u8
    }
}
#[derive(Clone, Copy)]
pub(super) struct ScoreCapture {
    pub(super) logical_width: usize,
    pub(super) logical_height: usize,
    pub(super) layout_scale: f32,
    pub(super) raster_scale: f32,
}
impl ScoreCapture {
    pub(super) fn for_fixture(path: &str) -> Self {
        if matches!(path, "katana/sample.md" | "katana/sample_diagrams.md") {
            return Self {
                logical_width: KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
                logical_height: KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
                layout_scale: KATANA_REFERENCE_DEVICE_SCALE,
                raster_scale: KATANA_REFERENCE_DEVICE_SCALE,
            };
        }
        Self {
            logical_width: SURFACE_WIDTH,
            logical_height: CROP_HEIGHT,
            layout_scale: LEGACY_SCORE_RENDER_SCALE,
            raster_scale: KATANA_REFERENCE_DEVICE_SCALE,
        }
    }
}
pub(super) fn score_visual_interaction() -> ViewerInteractionConfig {
    ViewerInteractionConfig {
        hover_highlight_enabled: false,
        selection_enabled: false,
        image_controls_enabled: false,
        diagram_controls_enabled: false,
        code_controls_enabled: false,
    }
}
