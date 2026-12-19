use super::{
    KATANA_HEADING_1_SIZE_RATIO, KATANA_HEADING_2_PROGRESS, KATANA_HEADING_3_PROGRESS,
    KATANA_HEADING_4_PROGRESS, KATANA_HEADING_5_PROGRESS, KATANA_HEADING_6_PROGRESS,
    KucThemeBridge,
};
use katana_document_viewer::ViewerTypographyConfig;
use katana_ui_core::raster_host::{UiTreeDocumentTypography, UiTreeTextRoleBaselineTypography};
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::UiTreeSurfaceHost;

impl KucThemeBridge {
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

    #[cfg(test)]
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
}
