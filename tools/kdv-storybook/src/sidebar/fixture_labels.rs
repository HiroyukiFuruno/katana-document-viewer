use super::{FileTreeItem, StorybookFixture};

pub(crate) fn fixture_items(fixtures: &[StorybookFixture], selected: &str) -> Vec<FileTreeItem> {
    fixtures
        .iter()
        .filter(|fixture| should_show_fixture(&fixture.label) || fixture.label == selected)
        .map(|fixture| {
            FileTreeItem::new(fixture.label.clone(), fixture_tree_label(&fixture.label))
                .icon(fixture_icon(&fixture.label))
        })
        .collect()
}

pub(super) fn fixture_icon(label: &str) -> &'static str {
    match extension(label) {
        "markdown" | "md" | "txt" => "markdown",
        "bmp" | "gif" | "jpeg" | "jpg" | "png" | "svg" | "webp" => "image",
        _ => "document",
    }
}

pub(super) fn should_show_fixture(label: &str) -> bool {
    if !label.starts_with("direct/") {
        return true;
    }
    matches!(
        label,
        "direct/html-alignment.html"
            | "direct/kdv-icon.png"
            | "direct/sample.drawio"
            | "direct/sample.mmd"
            | "direct/sample.puml"
    )
}

pub(super) fn fixture_tree_label(label: &str) -> String {
    let Some((category, rest)) = label.split_once('/') else {
        return label.to_string();
    };
    match category {
        "direct" => format!("direct/{}/{}", direct_fixture_group(rest), rest),
        "katana" => katana_fixture_label(rest),
        _ => label.to_string(),
    }
}

pub(super) fn katana_fixture_label(rest: &str) -> String {
    if rest.starts_with("sample_html") {
        return format!("katana/html/{rest}");
    }
    if rest.starts_with("sample_diagrams") || rest.starts_with("sample_mermaid") {
        return format!("katana/diagram/{rest}");
    }
    if rest.starts_with("sample") {
        return format!("katana/markdown/{rest}");
    }
    format!("katana/{rest}")
}

pub(super) fn direct_fixture_group(path: &str) -> &'static str {
    match extension(path) {
        "htm" | "html" => "html",
        "bmp" | "gif" | "jpeg" | "jpg" | "png" | "svg" | "webp" => "image",
        "drawio" | "drowio" | "mermaid" | "mmd" | "plantuml" | "puml" => "diagram",
        "markdown" | "md" | "txt" => "markdown",
        _ => "other",
    }
}

pub(super) fn extension(path: &str) -> &str {
    path.rsplit_once('.')
        .map(|(_, value)| value)
        .unwrap_or_default()
}
