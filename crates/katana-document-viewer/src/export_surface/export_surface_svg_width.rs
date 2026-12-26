use quick_xml::events::{BytesStart, Event};

pub(super) fn percentage_svg_css_max_width(svg_text: &str, available_width: u32) -> Option<f32> {
    let mut reader = quick_xml::Reader::from_str(svg_text);
    loop {
        match reader.read_event().ok()? {
            Event::Start(tag) | Event::Empty(tag) if tag.local_name().as_ref() == "svg" => {
                let width = root_css_max_width(&tag)?;
                return Some(width.min(available_width as f32).max(1.0));
            }
            Event::Eof => return None,
            _ => {}
        }
    }
}

fn root_css_max_width(tag: &BytesStart<'_>) -> Option<f32> {
    let mut width = None;
    let mut style = None;
    for attribute in tag.attributes() {
        let attribute = attribute.ok()?;
        match attribute.key.as_ref() {
            "width" => width = Some(attribute.value.into_owned()),
            "height" => return None,
            "style" => style = Some(attribute.value.into_owned()),
            _ => {}
        }
    }
    if width.as_deref() != Some("100%") {
        return None;
    }
    css_max_width(&style?)
}

fn css_max_width(style: &str) -> Option<f32> {
    let mut max_width = None;
    for declaration in style.split(';') {
        let Some((name, value)) = declaration.split_once(':') else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case("width") {
            return None;
        }
        if name.trim().eq_ignore_ascii_case("max-width") {
            let value = match value.trim().strip_suffix("px")?.trim().parse::<f32>() {
                Ok(parsed) => Some(parsed),
                Err(error) => {
                    tracing::debug!(%error,"invalid SVG pixel width");
                    None
                }
            }?;
            max_width = (value.is_finite() && value > 0.0).then_some(value);
        }
    }
    max_width
}

#[cfg(test)]
#[path = "export_surface_svg_width_tests.rs"]
mod tests;
