use super::HtmlStyleProperties;

#[test]
fn rgb_and_hex_colors_reject_invalid_channels() {
    for channel in ["not-a-number", "256"] {
        let html = format!("<span style=\"color: rgb(1, {channel}, 3)\">x</span>");
        assert_eq!(None, HtmlStyleProperties::from_fragment(&html).color_rgba);
    }
    let valid = r#"<span style="color: #aabbcc">x</span>"#;
    assert_eq!(
        Some([170, 187, 204, 255]),
        HtmlStyleProperties::from_fragment(valid).color_rgba
    );
    for value in ["#gg0000", "#00gg00", "#0000gg"] {
        let html = format!("<span style=\"color: {value}\">x</span>");
        assert_eq!(None, HtmlStyleProperties::from_fragment(&html).color_rgba);
    }
}
