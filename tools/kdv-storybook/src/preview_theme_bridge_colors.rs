use super::KucThemeBridge;
use katana_document_viewer::{KdvThemeMode, KdvThemeSnapshot};
use katana_ui_core::theme::{ColorToken, Rgba, ThemeId, ThemeSnapshot};

impl KucThemeBridge {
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

    pub(super) fn color_tokens(theme: &KdvThemeSnapshot) -> Vec<(&'static str, &str)> {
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

    pub(super) fn quote_background(theme: &KdvThemeSnapshot) -> &str {
        &theme.alert_background
    }

    pub(super) fn footnote_background(theme: &KdvThemeSnapshot) -> &str {
        &theme.alert_background
    }

    pub(super) fn highlight_background(theme: &KdvThemeSnapshot) -> Result<String, String> {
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

    pub(super) fn inline_code_background(theme: &KdvThemeSnapshot) -> &str {
        match theme.mode {
            KdvThemeMode::Light => "#f6f8fa",
            KdvThemeMode::Dark => &theme.code_background,
        }
    }

    pub(super) fn hyperlink_color(theme: &KdvThemeSnapshot) -> &'static str {
        match theme.mode {
            KdvThemeMode::Light => "#009bff",
            KdvThemeMode::Dark => "#5aaaff",
        }
    }

    pub(super) fn set_color(
        snapshot: &mut ThemeSnapshot,
        name: &str,
        value: &str,
    ) -> Result<(), String> {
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

    pub(super) fn parse_hex_color(name: &str, value: &str) -> Result<Rgba, String> {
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

    pub(super) fn hex_pair(name: &str, value: &str, pair: &str) -> Result<u8, String> {
        u8::from_str_radix(pair, 16)
            .map_err(|error| format!("theme color {name} is invalid {value}: {error}"))
    }
}
