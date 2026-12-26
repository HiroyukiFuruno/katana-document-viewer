use super::{KdvThemeMode, KdvThemeSnapshot};
use katana_markdown_model::DiagramKind;
use katana_render_runtime::{RenderThemeMode, RenderThemeSnapshot};

impl KdvThemeSnapshot {
    pub fn katana_light() -> Self {
        super::theme_presets::katana_light()
    }
    pub fn katana_export_reference() -> Self {
        let mut theme = Self::katana_light();
        theme.name = "katana-export-reference".to_string();
        theme.text = "#333333".to_string();
        theme.code_background = "#f6f8fa".to_string();
        theme.code_border = "#d0d7de".to_string();
        theme
    }
    pub fn katana_dark() -> Self {
        super::theme_presets::katana_dark()
    }
    pub(crate) fn diagram_theme_label(&self) -> &'static str {
        match self.mode {
            KdvThemeMode::Light => "light",
            KdvThemeMode::Dark => "dark",
        }
    }
    pub(crate) fn krr_theme(&self) -> RenderThemeSnapshot {
        RenderThemeSnapshot {
            mode: match self.mode {
                KdvThemeMode::Light => RenderThemeMode::Light,
                KdvThemeMode::Dark => RenderThemeMode::Dark,
            },
            background: self.diagram_background.clone(),
            text: self.diagram_text.clone(),
            fill: self.diagram_fill.clone(),
            stroke: self.diagram_stroke.clone(),
            arrow: self.diagram_arrow.clone(),
            drawio_label_color: self.krr_drawio_label_color(),
            mermaid_theme: self.mermaid_theme.clone(),
            plantuml_class_bg: self.krr_plantuml_class_background(),
            plantuml_note_bg: self.krr_plantuml_note_background(),
            plantuml_note_text: self.diagram_text.clone(),
            syntax_theme_dark: self.syntax_theme_dark.clone(),
            syntax_theme_light: self.syntax_theme_light.clone(),
            preview_text: self.diagram_text.clone(),
        }
    }
    pub(crate) fn krr_theme_for_diagram(&self, kind: &DiagramKind) -> RenderThemeSnapshot {
        let mut snapshot = self.krr_theme();
        if matches!(kind, DiagramKind::Mermaid | DiagramKind::DrawIo) {
            snapshot.text = self.text.clone();
            snapshot.preview_text = self.text.clone();
        }
        snapshot
    }
    pub(crate) fn krr_math_theme(&self) -> RenderThemeSnapshot {
        let text = self.text.clone();
        let mut snapshot = self.krr_theme();
        snapshot.text = text.clone();
        snapshot.fill = text.clone();
        snapshot.stroke = text.clone();
        snapshot.drawio_label_color = text.clone();
        snapshot.plantuml_note_text = text.clone();
        snapshot.preview_text = text;
        snapshot
    }
    pub(crate) fn export_table_border(&self) -> &str {
        let p = self.mode_preset();
        if self.should_derive_export_table_token(&self.table_border, &p.table_border) {
            &self.code_border
        } else {
            &self.table_border
        }
    }
    pub(crate) fn export_table_header_background(&self) -> &str {
        let p = self.mode_preset();
        if self.table_header_background == p.table_header_background {
            self.export_accent_color()
        } else {
            &self.table_header_background
        }
    }
    pub(crate) fn export_table_header_text(&self) -> &str {
        let p = self.mode_preset();
        if self.table_header_background == p.table_header_background {
            &self.background
        } else {
            &self.text
        }
    }
    pub(crate) fn export_table_even_row_background(&self) -> &str {
        let p = self.mode_preset();
        if self.should_derive_export_table_token(
            &self.table_even_row_background,
            &p.table_even_row_background,
        ) {
            &self.background
        } else {
            &self.table_even_row_background
        }
    }
    fn should_derive_export_table_token(&self, value: &str, preset_value: &str) -> bool {
        value == preset_value && self.document_surface_roles_differ_from_mode_preset()
    }
    fn export_accent_color(&self) -> &str {
        &self.alert_note
    }
    fn document_surface_roles_differ_from_mode_preset(&self) -> bool {
        let p = self.mode_preset();
        self.background != p.background
            || self.code_background != p.code_background
            || self.code_border != p.code_border
    }
    fn mode_preset(&self) -> Self {
        match self.mode {
            KdvThemeMode::Light => Self::katana_light(),
            KdvThemeMode::Dark => Self::katana_dark(),
        }
    }
    fn krr_drawio_label_color(&self) -> String {
        match self.mode {
            KdvThemeMode::Light => "#333333".to_string(),
            KdvThemeMode::Dark => "#1A1A1A".to_string(),
        }
    }
    fn krr_plantuml_class_background(&self) -> String {
        match self.mode {
            KdvThemeMode::Light => "#FEFECE".to_string(),
            KdvThemeMode::Dark => "#2D2D2D".to_string(),
        }
    }
    fn krr_plantuml_note_background(&self) -> String {
        match self.mode {
            KdvThemeMode::Light => "#FBFB77".to_string(),
            KdvThemeMode::Dark => "#3A3A3A".to_string(),
        }
    }
}

impl Default for KdvThemeSnapshot {
    fn default() -> Self {
        Self::katana_light()
    }
}
