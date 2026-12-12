#[cfg(any(test, not(target_os = "macos")))]
use std::path::{Path, PathBuf};

const CARLITO_FONTS: [&[u8]; 4] = [
    include_bytes!("../../assets/fonts/Carlito-Regular.ttf"),
    include_bytes!("../../assets/fonts/Carlito-Bold.ttf"),
    include_bytes!("../../assets/fonts/Carlito-Italic.ttf"),
    include_bytes!("../../assets/fonts/Carlito-BoldItalic.ttf"),
];

pub(super) fn carlito_font_bytes() -> Vec<Vec<u8>> {
    CARLITO_FONTS
        .into_iter()
        .map(|bytes| bytes.to_vec())
        .collect()
}

#[cfg(any(test, not(target_os = "macos")))]
const NOTO_FILENAME: &str = "NotoSansJP-VariableFont_wght.ttf";
pub(super) const NOTO_BYTES: &[u8] =
    include_bytes!("../../assets/fonts/NotoSansJP-VariableFont_wght.ttf");

// Linuxでも記号のフォールバックにNotoを選べるよう、office2pdfのディレクトリ探索に登録する。
#[cfg(any(test, not(target_os = "macos")))]
pub(super) fn stage_fallback_font(workspace: &Path) -> Result<PathBuf, (String, String)> {
    let directory = workspace.join("fonts");
    std::fs::create_dir_all(&directory).map_err(font_failure)?;
    std::fs::write(directory.join(NOTO_FILENAME), NOTO_BYTES).map_err(font_failure)?;
    Ok(directory)
}

#[cfg(any(test, not(target_os = "macos")))]
fn font_failure(error: std::io::Error) -> (String, String) {
    ("font_setup".to_owned(), error.to_string())
}

#[cfg(test)]
mod tests {
    use super::{
        CARLITO_FONTS, NOTO_BYTES, NOTO_FILENAME, carlito_font_bytes, font_failure,
        stage_fallback_font,
    };

    #[test]
    fn returns_all_carlito_faces_as_owned_bytes() {
        let fonts = carlito_font_bytes();
        assert_eq!(CARLITO_FONTS.len(), fonts.len());
        for (expected, actual) in CARLITO_FONTS.into_iter().zip(fonts) {
            assert_eq!(expected, actual.as_slice());
        }
    }

    #[test]
    fn registers_only_noto_in_the_fallback_directory() -> Result<(), (String, String)> {
        let workspace = tempfile::tempdir().map_err(font_failure)?;
        let path = stage_fallback_font(workspace.path())?;
        assert_eq!(std::fs::read_dir(&path).map_err(font_failure)?.count(), 1);
        assert_eq!(
            std::fs::read(path.join(NOTO_FILENAME)).map_err(font_failure)?,
            NOTO_BYTES
        );
        Ok(())
    }

    #[test]
    fn reports_a_typed_stage_when_the_workspace_is_not_a_directory()
    -> Result<(), Box<dyn std::error::Error>> {
        let workspace = tempfile::NamedTempFile::new()?;
        assert!(matches!(
            stage_fallback_font(workspace.path()),
            Err((stage, message)) if stage == "font_setup" && !message.is_empty()
        ));
        Ok(())
    }
}
