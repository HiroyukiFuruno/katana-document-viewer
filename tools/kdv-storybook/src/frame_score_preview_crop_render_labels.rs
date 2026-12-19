pub(super) fn dimension_label(value: &katana_ui_core::render_model::UiDimension) -> String {
    match value {
        katana_ui_core::render_model::UiDimension::Px(value) => value.to_string(),
        katana_ui_core::render_model::UiDimension::Auto => "auto".to_string(),
        katana_ui_core::render_model::UiDimension::Percent(value) => format!("{value}%"),
        katana_ui_core::render_model::UiDimension::Fill => "fill".to_string(),
        katana_ui_core::render_model::UiDimension::FitContent => "fit-content".to_string(),
        katana_ui_core::render_model::UiDimension::Token(value) => value.clone(),
    }
}
