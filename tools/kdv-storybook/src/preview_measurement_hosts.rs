use super::KucThemeBridge;
use katana_ui_core::raster_host::UiTreeDocumentTypography;
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::UiTreeSurfaceHost;

// 同じ読み込み処理の途中経過と最終表示だけで共有し、文書をまたいで保持しない。
#[derive(Default)]
pub(crate) struct MeasurementHosts {
    entries: Vec<(ThemeSnapshot, UiTreeDocumentTypography, UiTreeSurfaceHost)>,
}

impl MeasurementHosts {
    pub(crate) fn get(
        &mut self,
        theme: &ThemeSnapshot,
        typography: UiTreeDocumentTypography,
    ) -> &UiTreeSurfaceHost {
        let index = self
            .entries
            .iter()
            .position(|(saved_theme, saved_type, _)| {
                saved_theme == theme && *saved_type == typography
            })
            .unwrap_or_else(|| {
                let host = KucThemeBridge::document_host_with_typography(theme.clone(), typography);
                self.entries.push((theme.clone(), typography, host));
                self.entries.len() - 1
            });
        &self.entries[index].2
    }
}

#[cfg(test)]
mod tests {
    use super::{KucThemeBridge, MeasurementHosts, ThemeSnapshot, UiTreeDocumentTypography};
    use katana_document_viewer::ViewerTypographyConfig;

    #[test]
    fn measurement_hosts_reuse_only_identical_theme_and_typography() -> Result<(), String> {
        let mut hosts = MeasurementHosts::default();
        let mut theme = ThemeSnapshot::light();
        let normal = KucThemeBridge::try_document_typography(Default::default())?;
        let large = KucThemeBridge::try_document_typography(ViewerTypographyConfig {
            preview_font_size: 24,
        })?;
        hosts.get(&theme, normal);
        hosts.get(&ThemeSnapshot::dark(), normal);
        hosts.get(&theme, normal);
        assert_eq!(hosts.entries.len(), 2);
        hosts.get(&theme, large);
        hosts.get(&theme, UiTreeDocumentTypography::new());
        theme.fonts[0].size += 1.0;
        hosts.get(&theme, normal);
        assert_eq!(hosts.entries.len(), 5);
        Ok(())
    }
}
