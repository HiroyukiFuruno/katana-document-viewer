use crate::multi_format::OfficeDocumentFormat;
use crate::multi_format::office_worker_fonts::carlito_font_bytes;
use office2pdf::config::{ConvertOptions, Format};
use std::path::Path;
#[cfg(not(target_os = "macos"))]
use std::path::PathBuf;

pub(super) struct PreparedFonts {
    #[cfg(not(target_os = "macos"))]
    path: PathBuf,
}

pub(super) fn prepare_fonts(workspace: &Path) -> Result<PreparedFonts, (String, String)> {
    #[cfg(target_os = "macos")]
    {
        let _ = workspace;
        Ok(PreparedFonts {})
    }
    #[cfg(not(target_os = "macos"))]
    Ok(PreparedFonts {
        path: super::super::office_worker_fonts::stage_fallback_font(workspace)?,
    })
}

pub(super) fn conversion_options(prepared: PreparedFonts) -> ConvertOptions {
    #[cfg(target_os = "macos")]
    {
        let PreparedFonts {} = prepared;
        // macOS では追加ディレクトリの探索が初回変換を遅くするため、同じフォントを直接登録する。
        let mut font_bytes = carlito_font_bytes();
        font_bytes.push(crate::multi_format::office_worker_fonts::NOTO_BYTES.to_vec());
        ConvertOptions {
            font_bytes,
            ..ConvertOptions::default()
        }
    }
    #[cfg(not(target_os = "macos"))]
    ConvertOptions {
        font_paths: vec![prepared.path],
        font_bytes: carlito_font_bytes(),
        ..ConvertOptions::default()
    }
}

pub(super) const fn engine_format(format: OfficeDocumentFormat) -> Format {
    match format {
        OfficeDocumentFormat::Docx => Format::Docx,
        OfficeDocumentFormat::Pptx => Format::Pptx,
        OfficeDocumentFormat::Xlsx => Format::Xlsx,
    }
}

#[cfg(test)]
mod tests {
    use super::{conversion_options, prepare_fonts};
    #[test]
    fn updated_engine_preserves_fonts_and_hidden_slide_exclusion()
    -> Result<(), Box<dyn std::error::Error>> {
        let workspace = tempfile::tempdir()?;
        let prepared = prepare_fonts(workspace.path()).map_err(|(_, message)| message)?;
        let options = conversion_options(prepared);
        #[cfg(not(target_os = "macos"))]
        {
            assert_eq!(vec![workspace.path().join("fonts")], options.font_paths);
            assert!(
                options.font_paths[0]
                    .join("NotoSansJP-VariableFont_wght.ttf")
                    .is_file()
            );
            assert_eq!(
                options.font_bytes,
                crate::multi_format::office_worker_fonts::carlito_font_bytes()
            );
        }
        #[cfg(target_os = "macos")]
        {
            assert!(options.font_paths.is_empty());
            let mut expected = crate::multi_format::office_worker_fonts::carlito_font_bytes();
            expected.push(crate::multi_format::office_worker_fonts::NOTO_BYTES.to_vec());
            assert_eq!(options.font_bytes, expected);
        }
        assert!(!options.include_hidden_slides);
        Ok(())
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn macos_does_not_write_unused_fallback_font() -> Result<(), Box<dyn std::error::Error>> {
        let workspace = tempfile::tempdir()?;
        let missing = workspace.path().join("not-created");
        let prepared = prepare_fonts(&missing).map_err(|(_, message)| message)?;
        let options = conversion_options(prepared);
        assert!(options.font_paths.is_empty());
        assert!(!missing.exists());
        Ok(())
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn fallback_font_setup_failure_is_preserved() -> Result<(), Box<dyn std::error::Error>> {
        let file = tempfile::NamedTempFile::new()?;
        assert!(matches!(prepare_fonts(file.path()), Err((stage, _)) if stage == "font_setup"));
        Ok(())
    }
}
