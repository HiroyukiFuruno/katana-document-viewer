use super::*;

pub(super) fn dark_theme_rgb(name: &str) -> Result<u32, Box<dyn std::error::Error>> {
    let theme = KucThemeBridge::from_kdv(&KdvThemeSnapshot::katana_dark())?;
    let rgba = theme
        .color(name)
        .ok_or_else(|| format!("missing KUC theme color token: {name}"))?;
    Ok(((rgba[0] as u32) << 16) | ((rgba[1] as u32) << 8) | rgba[2] as u32)
}

pub(super) fn assert_alert_token_reaches_scene(alerts: &[&UiNode], token: &str) {
    assert!(
        alerts
            .iter()
            .any(|node| node.props().common.border.color_token == token),
        "alert token missing from KDV->KUC scene: {token}"
    );
}

pub(super) fn assert_alert_color_reaches_frame(
    canvas: &Canvas,
    token: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let color = alert_token_color(token)?;
    assert!(
        count_color(canvas, color) >= 16,
        "alert color #{color:06x} missing from Storybook frame for {token}"
    );
    Ok(())
}

pub(super) fn alert_token_color(token: &str) -> Result<u32, Box<dyn std::error::Error>> {
    match token {
        "alert-tip" => dark_theme_rgb("alert-tip"),
        "alert-important" => dark_theme_rgb("alert-important"),
        "alert-warning" => dark_theme_rgb("alert-warning"),
        "alert-caution" => dark_theme_rgb("alert-caution"),
        "alert-note" => dark_theme_rgb("alert-note"),
        token => Err(format!("unexpected alert color token: {token}").into()),
    }
}

pub(super) fn render_single_alert(node: &UiNode) -> Result<Canvas, Box<dyn std::error::Error>> {
    let theme = KucThemeBridge::from_kdv(&KdvThemeSnapshot::katana_dark())?;
    let background = dark_theme_rgb("background")?;
    let mut canvas = Canvas::new(420, 160, background);
    UiTreeStorybookHost::new(theme).render(
        &mut canvas,
        node,
        UiTreeRenderArea {
            x: 16,
            y: 16,
            width: 380,
            height: 128,
            scroll_y: 0.0,
        },
    );
    Ok(canvas)
}

pub(super) fn collect_alert_nodes(node: &UiNode) -> Vec<&UiNode> {
    let mut alerts = Vec::new();
    collect_alert_nodes_into(node, &mut alerts);
    alerts
}

pub(super) fn collect_alert_nodes_into<'a>(node: &'a UiNode, alerts: &mut Vec<&'a UiNode>) {
    if node.props().text.role == "alert" {
        alerts.push(node);
    }
    for child in node.children() {
        collect_alert_nodes_into(child, alerts);
    }
}
