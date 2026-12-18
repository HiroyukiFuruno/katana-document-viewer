use katana_document_viewer::{
    KdvThemeMode, KdvThemeSnapshot, ViewerNodePlanMetrics, ViewerTypographyConfig,
};
use katana_ui_core::raster_host::{UiTreeDocumentTypography, UiTreeTextRoleBaselineTypography};
use katana_ui_core::text_raster::{
    PlatformTextFaceSelection, PlatformTextMetricsRequest, PlatformTextRasterConfig,
    PlatformTextRasterizer,
};
use katana_ui_core::theme::{ColorToken, FontFamily, FontToken, Rgba, ThemeId, ThemeSnapshot};
use katana_ui_core_storybook::UiTreeSurfaceHost;
use std::collections::HashMap;
#[cfg(any(target_os = "windows", target_os = "linux"))]
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

const KATANA_HEADING_1_SIZE_RATIO: f32 = 1.5;
const KATANA_HEADING_2_PROGRESS: f32 = 0.835;
const KATANA_HEADING_3_PROGRESS: f32 = 0.668;
const KATANA_HEADING_4_PROGRESS: f32 = 0.501;
const KATANA_HEADING_5_PROGRESS: f32 = 0.334;
const KATANA_HEADING_6_PROGRESS: f32 = 0.167;
// KatanA's CommonMark renderer uses this logical item spacing between widgets.
// It is independent of the surface scale factor, which is applied by the
// render surface rather than the viewer node plan.
const KATANA_MARKDOWN_ITEM_SPACING_Y: f32 = 4.0;

pub(crate) struct KucThemeBridge;

#[derive(Clone)]
struct MeasuredViewerTypography {
    plan: ViewerNodePlanMetrics,
    body_baseline: f32,
    heading_baselines: [f32; 6],
}

type ViewerMetricsCache = Mutex<HashMap<u16, MeasuredViewerTypography>>;

static VIEWER_METRICS_CACHE: OnceLock<ViewerMetricsCache> = OnceLock::new();

impl KucThemeBridge {
    pub(crate) fn measure_body_advance(
        text: &str,
        typography: ViewerTypographyConfig,
    ) -> Option<f32> {
        let mut rasterizer = PlatformTextRasterizer::new_with_face_selection(
            Self::katana_text_raster_config(),
            Self::katana_text_face_selection(),
        );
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
        rasterizer.measure_text(&req).ok().map(|m| m.advance_px)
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

    fn measure_viewer_node_plan_metrics(
        typography: ViewerTypographyConfig,
    ) -> Result<MeasuredViewerTypography, String> {
        let mut rasterizer = PlatformTextRasterizer::new_with_face_selection(
            Self::katana_text_raster_config(),
            Self::katana_text_face_selection(),
        );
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

    fn measure_line(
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

    pub(crate) fn body_line_height(typography: ViewerTypographyConfig) -> f32 {
        21.0 * f32::from(typography.preview_font_size) / 14.0
    }

    pub(crate) fn document_typography(
        typography: ViewerTypographyConfig,
    ) -> UiTreeDocumentTypography {
        let font_size = f32::from(typography.preview_font_size);
        let scale = font_size / 14.0;
        UiTreeDocumentTypography::new()
            .with_body_baseline(UiTreeTextRoleBaselineTypography::new(
                font_size,
                Self::body_line_height(typography),
                12.5 * scale,
            ))
            .with_heading_1_baseline(UiTreeTextRoleBaselineTypography::new(
                font_size * KATANA_HEADING_1_SIZE_RATIO,
                31.5 * scale,
                18.5 * scale,
            ))
            .with_heading_2_baseline(UiTreeTextRoleBaselineTypography::new(
                font_size + font_size * 0.5 * KATANA_HEADING_2_PROGRESS,
                30.0 * scale,
                17.5 * scale,
            ))
            .with_heading_3_baseline(UiTreeTextRoleBaselineTypography::new(
                font_size + font_size * 0.5 * KATANA_HEADING_3_PROGRESS,
                28.0 * scale,
                16.5 * scale,
            ))
            .with_heading_4_baseline(UiTreeTextRoleBaselineTypography::new(
                font_size + font_size * 0.5 * KATANA_HEADING_4_PROGRESS,
                26.5 * scale,
                15.5 * scale,
            ))
            .with_heading_5_baseline(UiTreeTextRoleBaselineTypography::new(
                font_size + font_size * 0.5 * KATANA_HEADING_5_PROGRESS,
                24.5 * scale,
                14.5 * scale,
            ))
            .with_heading_6_baseline(UiTreeTextRoleBaselineTypography::new(
                font_size + font_size * 0.5 * KATANA_HEADING_6_PROGRESS,
                23.0 * scale,
                13.5 * scale,
            ))
    }

    pub(crate) fn try_document_typography(
        typography: ViewerTypographyConfig,
    ) -> Result<UiTreeDocumentTypography, String> {
        let font_size = f32::from(typography.preview_font_size);
        let heading_1_font_size = font_size * KATANA_HEADING_1_SIZE_RATIO;
        let heading_2_font_size =
            font_size + (heading_1_font_size - font_size) * KATANA_HEADING_2_PROGRESS;
        let heading_3_font_size =
            font_size + (heading_1_font_size - font_size) * KATANA_HEADING_3_PROGRESS;
        let heading_4_font_size =
            font_size + (heading_1_font_size - font_size) * KATANA_HEADING_4_PROGRESS;
        let heading_5_font_size =
            font_size + (heading_1_font_size - font_size) * KATANA_HEADING_5_PROGRESS;
        let heading_6_font_size =
            font_size + (heading_1_font_size - font_size) * KATANA_HEADING_6_PROGRESS;
        let measured = Self::measured_viewer_typography(typography)?;
        Ok(UiTreeDocumentTypography::new()
            .with_body_baseline(UiTreeTextRoleBaselineTypography::new(
                font_size,
                measured.plan.body_row_height(),
                measured.body_baseline,
            ))
            .with_heading_1_baseline(UiTreeTextRoleBaselineTypography::new(
                heading_1_font_size,
                measured.plan.heading_row_height(1),
                measured.heading_baselines[0],
            ))
            .with_heading_2_baseline(UiTreeTextRoleBaselineTypography::new(
                heading_2_font_size,
                measured.plan.heading_row_height(2),
                measured.heading_baselines[1],
            ))
            .with_heading_3_baseline(UiTreeTextRoleBaselineTypography::new(
                heading_3_font_size,
                measured.plan.heading_row_height(3),
                measured.heading_baselines[2],
            ))
            .with_heading_4_baseline(UiTreeTextRoleBaselineTypography::new(
                heading_4_font_size,
                measured.plan.heading_row_height(4),
                measured.heading_baselines[3],
            ))
            .with_heading_5_baseline(UiTreeTextRoleBaselineTypography::new(
                heading_5_font_size,
                measured.plan.heading_row_height(5),
                measured.heading_baselines[4],
            ))
            .with_heading_6_baseline(UiTreeTextRoleBaselineTypography::new(
                heading_6_font_size,
                measured.plan.heading_row_height(6),
                measured.heading_baselines[5],
            )))
    }

    fn measured_viewer_typography(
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

    fn cache_successful_measurement(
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

    #[cfg(test)]
    pub(crate) fn document_host(
        theme: ThemeSnapshot,
        typography: ViewerTypographyConfig,
    ) -> UiTreeSurfaceHost {
        Self::document_host_for_surface(theme, typography, false)
    }

    pub(crate) fn document_host_for_surface(
        theme: ThemeSnapshot,
        typography: ViewerTypographyConfig,
        export_surface: bool,
    ) -> UiTreeSurfaceHost {
        // export role は KUC 自身が KDV export と同じ compact metrics を持つ。
        // interactive 用 baseline override を重ねると独立 export reference とずれるため分離する。
        let document_typography = if export_surface {
            UiTreeDocumentTypography::new()
        } else {
            Self::document_typography(typography)
        };
        UiTreeSurfaceHost::with_text_raster_config_and_document_typography(
            theme,
            Self::katana_text_raster_config(),
            Self::katana_text_face_selection(),
            document_typography,
        )
    }

    pub(crate) fn try_document_host(
        theme: ThemeSnapshot,
        typography: ViewerTypographyConfig,
    ) -> Result<UiTreeSurfaceHost, String> {
        Ok(
            UiTreeSurfaceHost::with_text_raster_config_and_document_typography(
                theme,
                Self::katana_text_raster_config(),
                Self::katana_text_face_selection(),
                Self::try_document_typography(typography)?,
            ),
        )
    }

    pub(crate) fn document_host_with_typography(
        theme: ThemeSnapshot,
        document_typography: UiTreeDocumentTypography,
    ) -> UiTreeSurfaceHost {
        UiTreeSurfaceHost::with_text_raster_config_and_document_typography(
            theme,
            Self::katana_text_raster_config(),
            Self::katana_text_face_selection(),
            document_typography,
        )
    }

    fn katana_text_face_selection() -> PlatformTextFaceSelection {
        // KatanA はOSごとの候補列から最初に解決できる本文fontをprimaryにする。
        // WindowsだけSystemへ委譲するとYu Gothic候補を使わず、本文の行高がKatanAと乖離する。
        PlatformTextFaceSelection::FirstCandidate
    }

    fn katana_text_raster_config() -> PlatformTextRasterConfig {
        let default = PlatformTextRasterConfig::default();

        // KUCの既定候補と異なるOSでは、KatanAのフォント優先順を使う。
        #[cfg(target_os = "windows")]
        {
            PlatformTextRasterConfig {
                proportional_candidates: Self::katana_windows_proportional_font_candidates(),
                monospace_candidates: Self::katana_windows_monospace_font_candidates(),
                ..default
            }
        }

        #[cfg(target_os = "linux")]
        {
            PlatformTextRasterConfig {
                proportional_candidates: Self::font_paths(&[
                    "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
                    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
                    "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
                ]),
                monospace_candidates: Self::font_paths(&[
                    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
                    "/usr/share/fonts/truetype/ubuntu/UbuntuMono-R.ttf",
                    "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
                ]),
                ..default
            }
        }

        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        default
    }

    #[cfg(target_os = "windows")]
    fn katana_windows_proportional_font_candidates() -> Vec<PathBuf> {
        Self::font_paths(&[
            "C:/Windows/Fonts/YuGothR.ttc",
            "C:/Windows/Fonts/yugothic.ttf",
            "C:/Windows/Fonts/meiryo.ttc",
            "C:/Windows/Fonts/segoeui.ttf",
        ])
    }

    #[cfg(target_os = "windows")]
    fn katana_windows_monospace_font_candidates() -> Vec<PathBuf> {
        Self::font_paths(&["C:/Windows/Fonts/consola.ttf", "C:/Windows/Fonts/cour.ttf"])
    }

    #[cfg(any(target_os = "windows", target_os = "linux"))]
    fn font_paths(paths: &[&str]) -> Vec<PathBuf> {
        paths.iter().map(PathBuf::from).collect()
    }

    pub(crate) fn from_kdv(theme: &KdvThemeSnapshot) -> Result<ThemeSnapshot, String> {
        let mut snapshot = match theme.mode {
            KdvThemeMode::Light => ThemeSnapshot::light(),
            KdvThemeMode::Dark => ThemeSnapshot::dark(),
        };
        snapshot.id = ThemeId::new(theme.name.clone());
        for token in Self::color_tokens(theme) {
            Self::set_color(&mut snapshot, token.0, token.1)?;
        }
        let highlight_background = Self::highlight_background(theme)?;
        Self::set_color(
            &mut snapshot,
            "text-highlight-background",
            &highlight_background,
        )?;
        Ok(snapshot)
    }

    pub(crate) fn from_kdv_export_surface(
        theme: &KdvThemeSnapshot,
    ) -> Result<ThemeSnapshot, String> {
        let mut snapshot = Self::from_kdv(theme)?;
        Self::set_color(&mut snapshot, "preview-text", &theme.text)?;
        Self::set_color(&mut snapshot, "inline-code-background", "#eff2f6")?;
        Ok(snapshot)
    }

    fn color_tokens(theme: &KdvThemeSnapshot) -> Vec<(&'static str, &str)> {
        vec![
            ("background", &theme.background),
            ("surface", &theme.background),
            ("panel", &theme.background),
            ("code-background", &theme.code_background),
            (
                "inline-code-background",
                Self::inline_code_background(theme),
            ),
            ("text", &theme.text),
            ("preview-text", &theme.text),
            ("link", Self::hyperlink_color(theme)),
            ("muted", &theme.quote_text),
            ("border", &theme.table_border),
            ("document-rule-border", &theme.table_border),
            ("selection", &theme.task_active_background),
            ("table-row-background", &theme.background),
            ("table-header-background", &theme.table_header_background),
            (
                "table-even-row-background",
                &theme.table_even_row_background,
            ),
            ("alert-background", &theme.alert_background),
            ("alert-note", &theme.alert_note),
            ("alert-tip", &theme.alert_tip),
            ("alert-important", &theme.alert_important),
            ("alert-warning", &theme.alert_warning),
            ("alert-caution", &theme.alert_caution),
            ("quote-background", Self::quote_background(theme)),
            ("footnote-background", Self::footnote_background(theme)),
        ]
    }

    fn quote_background(theme: &KdvThemeSnapshot) -> &str {
        &theme.alert_background
    }

    fn footnote_background(theme: &KdvThemeSnapshot) -> &str {
        &theme.alert_background
    }

    fn highlight_background(theme: &KdvThemeSnapshot) -> Result<String, String> {
        const MARK_YELLOW: [u8; 3] = [255, 255, 0];
        const MARK_ALPHA: u16 = 60;
        const OPAQUE: u16 = 255;
        let background = Self::parse_hex_color("background", &theme.background)?;
        let blend = |foreground: u8, background: u8| {
            ((u16::from(foreground) * MARK_ALPHA + u16::from(background) * (OPAQUE - MARK_ALPHA))
                / OPAQUE) as u8
        };
        Ok(format!(
            "#{:02x}{:02x}{:02x}",
            blend(MARK_YELLOW[0], background[0]),
            blend(MARK_YELLOW[1], background[1]),
            blend(MARK_YELLOW[2], background[2]),
        ))
    }

    fn inline_code_background(theme: &KdvThemeSnapshot) -> &str {
        match theme.mode {
            KdvThemeMode::Light => "#f6f8fa",
            KdvThemeMode::Dark => &theme.code_background,
        }
    }

    fn hyperlink_color(theme: &KdvThemeSnapshot) -> &'static str {
        match theme.mode {
            KdvThemeMode::Light => "#009bff",
            KdvThemeMode::Dark => "#5aaaff",
        }
    }

    fn set_color(snapshot: &mut ThemeSnapshot, name: &str, value: &str) -> Result<(), String> {
        let rgba = Self::parse_hex_color(name, value)?;
        if let Some(token) = snapshot.colors.iter_mut().find(|token| token.name == name) {
            token.rgba = rgba;
            return Ok(());
        }
        snapshot.colors.push(ColorToken {
            name: name.to_string(),
            rgba,
        });
        Ok(())
    }

    fn parse_hex_color(name: &str, value: &str) -> Result<Rgba, String> {
        let Some(hex) = value.strip_prefix('#') else {
            return Err(format!("theme color {name} must be #rrggbb: {value}"));
        };
        if hex.len() != 6 {
            return Err(format!("theme color {name} must be 6 hex digits: {value}"));
        }
        let red = Self::hex_pair(name, value, &hex[0..2])?;
        let green = Self::hex_pair(name, value, &hex[2..4])?;
        let blue = Self::hex_pair(name, value, &hex[4..6])?;
        Ok([red, green, blue, 255])
    }

    fn hex_pair(name: &str, value: &str, pair: &str) -> Result<u8, String> {
        u8::from_str_radix(pair, 16)
            .map_err(|error| format!("theme color {name} is invalid {value}: {error}"))
    }
}

#[cfg(test)]
mod tests {
    use super::{KucThemeBridge, MeasuredViewerTypography};
    use katana_document_viewer::{KdvThemeSnapshot, ViewerNodePlanMetrics};
    use katana_ui_core::text_raster::PlatformTextFaceSelection;
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    use katana_ui_core::text_raster::PlatformTextRasterConfig;
    use std::collections::HashMap;
    use std::sync::Mutex;

    #[test]
    fn failed_viewer_metrics_measurement_is_not_cached_before_retry() -> Result<(), String> {
        let cache = Mutex::new(HashMap::new());
        let failed = Err("transient measurement failure".to_string());

        KucThemeBridge::cache_successful_measurement(&cache, 14, &failed)?;
        assert!(cache.lock().map_err(|error| error.to_string())?.is_empty());

        let successful = Ok(MeasuredViewerTypography {
            plan: ViewerNodePlanMetrics::new_with_layout(20.0, [21.0; 6], 20.0, 4.0),
            body_baseline: 12.0,
            heading_baselines: [13.0; 6],
        });
        KucThemeBridge::cache_successful_measurement(&cache, 14, &successful)?;

        let cached = cache
            .lock()
            .map_err(|error| error.to_string())?
            .get(&14)
            .cloned()
            .ok_or("successful retry was not cached")?;
        assert_eq!(cached.plan.body_row_height(), 20.0);
        Ok(())
    }

    #[test]
    fn bridge_passes_kdv_table_theme_tokens_to_kuc() -> Result<(), Box<dyn std::error::Error>> {
        let snapshot = KucThemeBridge::from_kdv(&KdvThemeSnapshot::katana_light())?;

        assert_eq!(
            Some([243, 243, 243, 255]),
            snapshot.color("table-header-background")
        );
        assert_eq!(
            Some([255, 255, 255, 255]),
            snapshot.color("table-even-row-background")
        );
        assert_eq!(Some([220, 220, 220, 255]), snapshot.color("border"));
        assert_eq!(
            Some([220, 220, 220, 255]),
            snapshot.color("document-rule-border")
        );
        assert_eq!(
            Some([255, 255, 195, 255]),
            snapshot.color("text-highlight-background")
        );
        assert_eq!(Some([0, 155, 255, 255]), snapshot.color("link"));
        assert_eq!(Some([36, 36, 36, 255]), snapshot.color("preview-text"));
        assert_eq!(
            Some([246, 248, 250, 255]),
            snapshot.color("inline-code-background")
        );
        assert_eq!(Some([0, 120, 212, 255]), snapshot.color("alert-note"));
        assert_eq!(Some([64, 160, 43, 255]), snapshot.color("alert-tip"));
        assert_eq!(Some([130, 80, 223, 255]), snapshot.color("alert-important"));
        assert_eq!(Some([223, 142, 29, 255]), snapshot.color("alert-warning"));
        assert_eq!(Some([210, 15, 57, 255]), snapshot.color("alert-caution"));
        assert_eq!(
            Some([243, 243, 243, 255]),
            snapshot.color("quote-background")
        );
        assert_eq!(
            Some([243, 243, 243, 255]),
            snapshot.color("footnote-background")
        );
        Ok(())
    }

    #[test]
    fn bridge_blends_mark_background_over_custom_kdv_background()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut theme = KdvThemeSnapshot::katana_light();
        theme.background = "#112233".to_string();

        let snapshot = KucThemeBridge::from_kdv(&theme)?;

        assert_eq!(
            Some([73, 86, 39, 255]),
            snapshot.color("text-highlight-background")
        );
        Ok(())
    }

    #[test]
    fn bridge_passes_kdv_dark_document_role_backgrounds_to_kuc()
    -> Result<(), Box<dyn std::error::Error>> {
        let snapshot = KucThemeBridge::from_kdv(&KdvThemeSnapshot::katana_dark())?;

        assert_eq!(Some([90, 170, 255, 255]), snapshot.color("link"));
        assert_eq!(Some([212, 212, 212, 255]), snapshot.color("preview-text"));
        assert_eq!(
            Some([40, 40, 40, 255]),
            snapshot.color("inline-code-background")
        );
        assert_eq!(Some([40, 40, 40, 255]), snapshot.color("quote-background"));
        assert_eq!(
            Some([40, 40, 40, 255]),
            snapshot.color("footnote-background")
        );
        Ok(())
    }

    #[test]
    fn export_surface_bridge_uses_kdv_inline_code_background()
    -> Result<(), Box<dyn std::error::Error>> {
        let snapshot = KucThemeBridge::from_kdv_export_surface(&KdvThemeSnapshot::katana_light())?;

        assert_eq!(Some([36, 36, 36, 255]), snapshot.color("preview-text"));
        assert_eq!(
            Some([239, 242, 246, 255]),
            snapshot.color("inline-code-background")
        );
        Ok(())
    }

    #[test]
    #[cfg(not(target_os = "linux"))]
    fn bridge_uses_katana_windows_font_priority_without_overriding_canonical_profiles() {
        let config = KucThemeBridge::katana_text_raster_config();

        #[cfg(target_os = "windows")]
        assert_eq!(
            Some("C:/Windows/Fonts/YuGothR.ttc"),
            config
                .proportional_candidates
                .first()
                .and_then(|path| path.to_str())
        );
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        assert_eq!(PlatformTextRasterConfig::default(), config);
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn bridge_uses_katana_linux_font_priority() {
        let config = KucThemeBridge::katana_text_raster_config();
        let proportional: Vec<_> = config
            .proportional_candidates
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            proportional,
            [
                "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
                "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
                "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            ]
        );
        let monospace: Vec<_> = config
            .monospace_candidates
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            monospace,
            [
                "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
                "/usr/share/fonts/truetype/ubuntu/UbuntuMono-R.ttf",
                "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
            ]
        );
    }

    #[test]
    fn bridge_preserves_katana_platform_font_resolution_contract() {
        assert_eq!(
            PlatformTextFaceSelection::FirstCandidate,
            KucThemeBridge::katana_text_face_selection()
        );
    }
}
