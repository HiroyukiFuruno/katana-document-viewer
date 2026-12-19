use super::{
    KATANA_HEADING_1_SIZE_RATIO, KATANA_HEADING_2_PROGRESS, KATANA_HEADING_3_PROGRESS,
    KATANA_HEADING_4_PROGRESS, KATANA_HEADING_5_PROGRESS, KATANA_HEADING_6_PROGRESS,
    KATANA_MARKDOWN_ITEM_SPACING_Y, KucThemeBridge, MeasuredViewerTypography, VIEWER_METRICS_CACHE,
    ViewerMetricsCache,
};
use katana_document_viewer::{ViewerNodePlanMetrics, ViewerTypographyConfig};
use katana_ui_core::text_raster::{
    PlatformTextMetricsRequest, PlatformTextRasterResources, PlatformTextRasterizer,
};
use katana_ui_core::theme::{FontFamily, FontToken};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

static TEXT_RESOURCES: OnceLock<PlatformTextRasterResources> = OnceLock::new();

impl KucThemeBridge {
    pub(super) fn text_resources() -> &'static PlatformTextRasterResources {
        TEXT_RESOURCES
            .get_or_init(|| PlatformTextRasterResources::new(Self::katana_text_raster_config()))
    }

    pub(crate) fn measure_body_advance(
        text: &str,
        typography: ViewerTypographyConfig,
    ) -> Result<f32, String> {
        let mut rasterizer = Self::text_resources()
            .rasterizer_with_face_selection(Self::katana_text_face_selection());
        let req = PlatformTextMetricsRequest::from_text(
            text,
            FontToken {
                name: "viewer-plan-metrics".to_string(),
                family: FontFamily::Proportional,
                size: f32::from(typography.preview_font_size),
                weight: 400,
            },
            1.0,
        );
        rasterizer
            .measure_text(&req)
            .map(|metrics| metrics.advance_px)
            .map_err(|error| format!("KUC body width measurement failed: {error:?}"))
    }

    pub(crate) fn viewer_node_plan_metrics(
        typography: ViewerTypographyConfig,
    ) -> Result<ViewerNodePlanMetrics, String> {
        let font_size = typography.preview_font_size;
        let cache = VIEWER_METRICS_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Some(metrics) = cache
            .lock()
            .map_err(|_| "viewer metrics cache lock poisoned".to_string())?
            .get(&font_size)
            .cloned()
        {
            return Ok(metrics.plan);
        }

        let measured = Self::measure_viewer_node_plan_metrics(typography);
        Self::cache_successful_measurement(cache, font_size, &measured)?;
        measured.map(|metrics| metrics.plan)
    }

    pub(super) fn measure_viewer_node_plan_metrics(
        typography: ViewerTypographyConfig,
    ) -> Result<MeasuredViewerTypography, String> {
        let mut rasterizer = Self::text_resources()
            .rasterizer_with_face_selection(Self::katana_text_face_selection());
        let body_size = f32::from(typography.preview_font_size);
        let heading_sizes = [
            body_size * KATANA_HEADING_1_SIZE_RATIO,
            body_size
                + (body_size * KATANA_HEADING_1_SIZE_RATIO - body_size) * KATANA_HEADING_2_PROGRESS,
            body_size
                + (body_size * KATANA_HEADING_1_SIZE_RATIO - body_size) * KATANA_HEADING_3_PROGRESS,
            body_size
                + (body_size * KATANA_HEADING_1_SIZE_RATIO - body_size) * KATANA_HEADING_4_PROGRESS,
            body_size
                + (body_size * KATANA_HEADING_1_SIZE_RATIO - body_size) * KATANA_HEADING_5_PROGRESS,
            body_size
                + (body_size * KATANA_HEADING_1_SIZE_RATIO - body_size) * KATANA_HEADING_6_PROGRESS,
        ];
        let body = Self::measure_line(&mut rasterizer, body_size)?;
        let mut heading_row_heights = [0.0; 6];
        let mut heading_baselines = [0.0; 6];
        for (index, size) in heading_sizes.into_iter().enumerate() {
            let metrics = Self::measure_line(&mut rasterizer, size)?;
            heading_row_heights[index] = metrics.line_height_px;
            heading_baselines[index] = metrics.baseline_px;
        }
        Ok(MeasuredViewerTypography {
            plan: ViewerNodePlanMetrics::new_with_layout(
                body.line_height_px,
                heading_row_heights,
                body.line_height_px - KATANA_MARKDOWN_ITEM_SPACING_Y,
                KATANA_MARKDOWN_ITEM_SPACING_Y,
            ),
            body_baseline: body.baseline_px,
            heading_baselines,
        })
    }

    pub(super) fn measure_line(
        rasterizer: &mut PlatformTextRasterizer,
        size: f32,
    ) -> Result<katana_ui_core::text_raster::PlatformTextMetrics, String> {
        let request = PlatformTextMetricsRequest::from_text(
            "Ag",
            FontToken {
                name: "viewer-plan-metrics".to_string(),
                family: FontFamily::Proportional,
                size,
                weight: 400,
            },
            1.0,
        );
        rasterizer
            .measure_text(&request)
            .map_err(|error| format!("KUC viewer line-height measurement failed: {error:?}"))
    }

    pub(super) fn measured_viewer_typography(
        typography: ViewerTypographyConfig,
    ) -> Result<MeasuredViewerTypography, String> {
        let cache = VIEWER_METRICS_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Some(measured) = cache
            .lock()
            .map_err(|_| "viewer metrics cache lock poisoned".to_string())?
            .get(&typography.preview_font_size)
            .cloned()
        {
            return Ok(measured);
        }
        let measured = Self::measure_viewer_node_plan_metrics(typography);
        Self::cache_successful_measurement(cache, typography.preview_font_size, &measured)?;
        measured
    }

    pub(super) fn cache_successful_measurement(
        cache: &ViewerMetricsCache,
        font_size: u16,
        measured: &Result<MeasuredViewerTypography, String>,
    ) -> Result<(), String> {
        if let Ok(metrics) = measured {
            cache
                .lock()
                .map_err(|_| "viewer metrics cache lock poisoned".to_string())?
                .insert(font_size, metrics.clone());
        }
        Ok(())
    }
}
