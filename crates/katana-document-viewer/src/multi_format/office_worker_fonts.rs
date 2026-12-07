const FONT_FILES: [&[u8]; 5] = [
    include_bytes!("../../assets/fonts/Carlito-Regular.ttf"),
    include_bytes!("../../assets/fonts/Carlito-Bold.ttf"),
    include_bytes!("../../assets/fonts/Carlito-Italic.ttf"),
    include_bytes!("../../assets/fonts/Carlito-BoldItalic.ttf"),
    include_bytes!("../../assets/fonts/NotoSansJP-VariableFont_wght.ttf"),
];

pub(super) fn deterministic_font_bytes() -> Vec<Vec<u8>> {
    FONT_FILES.into_iter().map(|bytes| bytes.to_vec()).collect()
}

#[cfg(test)]
mod tests {
    use super::{FONT_FILES, deterministic_font_bytes};

    #[test]
    fn returns_every_trusted_font_as_owned_bytes() {
        let fonts = deterministic_font_bytes();
        assert_eq!(FONT_FILES.len(), fonts.len());
        for (expected, actual) in FONT_FILES.into_iter().zip(fonts) {
            assert_eq!(expected, actual.as_slice());
        }
    }
}
