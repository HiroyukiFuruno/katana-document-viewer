use super::*;

impl PreviewBuildSupport {
    pub(crate) fn kdv_theme(dark: bool) -> KdvThemeSnapshot {
        let mut theme = if dark {
            KdvThemeSnapshot::katana_dark()
        } else {
            KdvThemeSnapshot::katana_light()
        };
        theme.diagram_background = theme.background.clone();
        theme.diagram_text = theme.text.clone();
        theme
    }

    pub(super) fn theme_fingerprint(theme: &KdvThemeSnapshot) -> String {
        let mut fingerprint = String::new();
        let _ = write!(
            fingerprint,
            "name={};mode={:?};background={};text={};diagram_background={};diagram_text={};diagram_fill={};diagram_stroke={};diagram_arrow={};mermaid={};syntax_dark={};syntax_light={}",
            theme.name,
            theme.mode,
            theme.background,
            theme.text,
            theme.diagram_background,
            theme.diagram_text,
            theme.diagram_fill,
            theme.diagram_stroke,
            theme.diagram_arrow,
            theme.mermaid_theme,
            theme.syntax_theme_dark,
            theme.syntax_theme_light
        );
        fingerprint
    }

    pub(super) fn is_image_fixture(path: &Path) -> bool {
        path.extension()
            .and_then(std::ffi::OsStr::to_str)
            .map(str::to_ascii_lowercase)
            .is_some_and(|extension| {
                matches!(
                    extension.as_str(),
                    "bmp" | "gif" | "jpeg" | "jpg" | "png" | "svg" | "webp"
                )
            })
    }

    pub(super) fn document_id_for_path(path: &Path) -> String {
        let normalized = path.display().to_string().replace('\\', "/");
        normalized
            .strip_prefix("//?/")
            .unwrap_or(&normalized)
            .to_owned()
    }

    pub(super) fn file_uri_for_document_id(document_id: &str) -> String {
        if document_id.starts_with("file://") {
            return document_id.to_string();
        }
        if document_id.starts_with('/') {
            return format!("file://{document_id}");
        }
        if Self::starts_with_windows_drive(document_id) {
            return format!("file:///{document_id}");
        }
        format!("file://{document_id}")
    }

    pub(super) fn starts_with_windows_drive(value: &str) -> bool {
        let bytes = value.as_bytes();
        bytes.len() >= 3
            && bytes[0].is_ascii_alphabetic()
            && bytes[1] == b':'
            && matches!(bytes[2], b'/' | b'\\')
    }
}
