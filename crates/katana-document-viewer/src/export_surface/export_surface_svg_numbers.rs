pub(super) fn parse_leading_number(value: &str) -> Option<f32> {
    let number_end = value
        .char_indices()
        .find_map(|(index, character)| {
            (!matches!(character, '0'..='9' | '.' | '-' | '+')).then_some(index)
        })
        .unwrap_or(value.len());
    match value[..number_end].trim().parse::<f32>() {
        Ok(parsed) => Some(parsed),
        Err(error) => {
            tracing::debug!(%error,"invalid SVG number");
            None
        }
    }
}

pub(super) fn format_svg_number(value: f32) -> String {
    if value.fract().abs() < f32::EPSILON {
        return format!("{value:.0}");
    }
    format!("{value:.3}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}

#[cfg(test)]
#[path = "export_surface_svg_numbers_tests.rs"]
mod tests;
