use crate::multi_format::OfficeDocumentFormat;
use crate::multi_format::office_worker_fonts::carlito_font_bytes;
use office2pdf::config::{ConvertOptions, Format};
use std::path::PathBuf;

pub(super) fn conversion_options(font_path: PathBuf) -> ConvertOptions {
    #[cfg(target_os = "macos")]
    {
        // macOS では追加ディレクトリの探索が初回変換を遅くするため、同じフォントを直接登録する。
        let mut font_bytes = carlito_font_bytes();
        font_bytes.push(crate::multi_format::office_worker_fonts::NOTO_BYTES.to_vec());
        drop(font_path);
        ConvertOptions {
            font_bytes,
            ..ConvertOptions::default()
        }
    }
    #[cfg(not(target_os = "macos"))]
    ConvertOptions {
        font_paths: vec![font_path],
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
    use super::conversion_options;
    use std::path::PathBuf;

    #[test]
    fn updated_engine_preserves_fonts_and_hidden_slide_exclusion() {
        let path = PathBuf::from("deterministic-fonts");
        let options = conversion_options(path.clone());
        #[cfg(not(target_os = "macos"))]
        {
            assert_eq!(vec![path], options.font_paths);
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
    }
}
