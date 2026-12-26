const STORYBOOK_SCALE_ENV: &str = "KDV_STORYBOOK_SCALE";
pub(super) fn storybook_scale_factor() -> f32 {
    match std::env::var(STORYBOOK_SCALE_ENV) {
        Ok(value) => {
            parse_storybook_scale_factor(&value).unwrap_or_else(default_storybook_scale_factor)
        }
        Err(std::env::VarError::NotPresent) => default_storybook_scale_factor(),
        Err(error) => {
            eprintln!("invalid {STORYBOOK_SCALE_ENV}: {error}");
            default_storybook_scale_factor()
        }
    }
}

fn parse_storybook_scale_factor(value: &str) -> Option<f32> {
    let scale = match value.parse::<u32>() {
        Ok(scale) => scale,
        Err(error) => {
            eprintln!("invalid {STORYBOOK_SCALE_ENV}: {error}");
            return None;
        }
    };
    match scale {
        1 | 2 => Some(scale as f32),
        _ => None,
    }
}

pub(super) fn default_storybook_scale_factor() -> f32 {
    if cfg!(target_os = "macos") { 2.0 } else { 1.0 }
}
