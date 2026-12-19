use super::{KucThemeBridge, MeasuredViewerTypography};
use katana_document_viewer::{KdvThemeSnapshot, ViewerNodePlanMetrics};
use katana_ui_core::text_raster::PlatformTextFaceSelection;
#[cfg(not(any(target_os = "windows", target_os = "linux")))]
use katana_ui_core::text_raster::PlatformTextRasterConfig;
use std::collections::HashMap;
use std::sync::Mutex;

#[test]
fn body_measurements_reuse_font_catalog_and_keep_the_same_advance() -> Result<(), String> {
    let first_catalog = KucThemeBridge::text_resources().catalog();
    let first = KucThemeBridge::measure_body_advance("Document preview", Default::default())?;
    let second = KucThemeBridge::measure_body_advance("Document preview", Default::default())?;
    let second_catalog = KucThemeBridge::text_resources().catalog();
    assert!(std::sync::Arc::ptr_eq(&first_catalog, &second_catalog));
    assert_eq!(first, second);
    Ok(())
}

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
fn export_surface_bridge_uses_kdv_inline_code_background() -> Result<(), Box<dyn std::error::Error>>
{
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
