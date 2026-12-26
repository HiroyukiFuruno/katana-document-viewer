use super::super::planned_node::PlannedNode;
use super::super::types::ViewerNodeKind;
use super::{MEDIA_VERTICAL_MARGIN, ViewerHeightMode, ViewerMediaHeight};
use crate::ViewerImageSurfaceFactory;
use crate::html_sanitizer::HtmlFragmentNormalizer;

const SVG_DATA_PREFIXES: [&str; 3] = [
    "data:image/svg+xml,",
    "data:image/svg+xml;charset=utf-8,",
    "data:image/svg+xml;utf8,",
];
const PERCENT_ESCAPE_LEN: usize = 3;
const HEX_RADIX: u32 = 16;
const EXPORT_IMAGE_VERTICAL_MARGIN: f32 = 36.0;

pub(super) struct HtmlDataImageHeight;

impl HtmlDataImageHeight {
    pub(super) fn height(
        planned: &PlannedNode,
        content_width: u32,
        height_mode: ViewerHeightMode,
    ) -> Option<f32> {
        if !matches!(planned.kind, ViewerNodeKind::Html { .. }) {
            return None;
        }
        let fragment = Self::normalized_fragment(planned, height_mode)?;
        Self::surface_height(&fragment, content_width, height_mode)
    }

    fn normalized_fragment(planned: &PlannedNode, height_mode: ViewerHeightMode) -> Option<String> {
        if height_mode == ViewerHeightMode::InteractivePreview
            && HtmlFragmentNormalizer::has_malformed_image_source_attribute(
                &planned.source.raw.text,
            )
        {
            return None;
        }
        let fragment = HtmlFragmentNormalizer::normalize(&planned.source.raw.text);
        if HtmlFragmentNormalizer::has_malformed_image_source_attribute(&fragment) {
            return None;
        }
        Some(fragment)
    }

    fn surface_height(
        fragment: &str,
        content_width: u32,
        height_mode: ViewerHeightMode,
    ) -> Option<f32> {
        let image_tag = Self::first_image_tag(fragment)?;
        let src = Self::quoted_attribute_value(image_tag, "src")?;
        let svg = Self::svg_payload(&src)?;
        let requested_width = Self::quoted_attribute_value(image_tag, "width")
            .and_then(crate::html_style::HtmlStyle::image_width);
        let max_width = requested_width.unwrap_or(content_width);
        let surface =
            ViewerImageSurfaceFactory::from_svg_str("html-data-image", &svg, max_width).ok()?;
        let vertical_margin = match height_mode {
            ViewerHeightMode::InteractivePreview => MEDIA_VERTICAL_MARGIN,
            ViewerHeightMode::ExportSurface => EXPORT_IMAGE_VERTICAL_MARGIN,
        };
        Some(
            ViewerMediaHeight::scaled_height_to_max_width(
                surface.logical_width(),
                surface.logical_height(),
                max_width,
            ) + vertical_margin,
        )
    }

    fn first_image_tag(fragment: &str) -> Option<&str> {
        let image_start = fragment.find("<img")?;
        let rest = &fragment[image_start..];
        let image_end = rest.find('>')?;
        Some(&rest[..image_end])
    }

    fn quoted_attribute_value(tag: &str, name: &str) -> Option<String> {
        let pattern = format!("{name}=\"");
        let start = tag.find(&pattern)? + pattern.len();
        let rest = &tag[start..];
        let end = rest.find('"')?;
        Some(rest[..end].to_string())
    }

    fn svg_payload(src: &str) -> Option<String> {
        for prefix in SVG_DATA_PREFIXES {
            if src.len() >= prefix.len() && src[..prefix.len()].eq_ignore_ascii_case(prefix) {
                return Self::percent_decode(&src[prefix.len()..]);
            }
        }
        None
    }

    fn percent_decode(value: &str) -> Option<String> {
        let mut bytes = Vec::with_capacity(value.len());
        let mut index = 0;
        let source = value.as_bytes();
        while index < source.len() {
            if source[index] == b'%' {
                let encoded = value.get(index + 1..index + PERCENT_ESCAPE_LEN)?;
                let decoded = u8::from_str_radix(encoded, HEX_RADIX).ok()?;
                bytes.push(decoded);
                index += PERCENT_ESCAPE_LEN;
            } else {
                bytes.push(source[index]);
                index += 1;
            }
        }
        String::from_utf8(bytes).ok()
    }
}
