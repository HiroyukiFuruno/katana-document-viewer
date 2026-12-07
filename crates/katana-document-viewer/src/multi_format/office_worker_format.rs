use crate::multi_format::OfficeDocumentFormat;
use office2pdf::config::{ConvertOptions, Format};
pub(super) fn conversion_options(font_bytes: Vec<Vec<u8>>) -> ConvertOptions {
    ConvertOptions {
        font_bytes,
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

    #[test]
    fn updated_engine_preserves_fonts_and_hidden_slide_exclusion() {
        let options = conversion_options(vec![vec![1, 2, 3]]);
        assert_eq!(vec![vec![1, 2, 3]], options.font_bytes);
        assert!(!options.include_hidden_slides);
    }
}
