use super::*;

pub(super) fn catalog_with(label: &str) -> FixtureCatalog {
    FixtureCatalog {
        fixtures: vec![StorybookFixture {
            label: label.to_string(),
            path: fixture_path(&format!("assets/fixtures/{label}")),
        }],
    }
}

pub(super) fn catalog_with_real_labels(labels: &[&str]) -> FixtureCatalog {
    FixtureCatalog {
        fixtures: labels
            .iter()
            .map(|label| StorybookFixture {
                label: (*label).to_string(),
                path: fixture_path(&format!("assets/fixtures/{label}")),
            })
            .collect(),
    }
}

pub(super) fn catalog_with_many_katana_labels() -> FixtureCatalog {
    let fixtures = (0..40)
        .map(|index| StorybookFixture {
            label: format!("katana/group/file-{index}.md"),
            path: PathBuf::from(format!("katana/group/file-{index}.md")),
        })
        .collect();
    FixtureCatalog { fixtures }
}

pub(super) fn fixture_path(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../{path}"))
}

pub(super) fn temp_markdown_fixture(
    label: &str,
    content: &str,
) -> Result<StorybookFixture, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let path =
        std::env::temp_dir().join(format!("kdv-storybook-{}-{nanos}.md", std::process::id()));
    std::fs::write(&path, content)?;
    Ok(StorybookFixture {
        label: label.to_string(),
        path,
    })
}

pub(super) fn scene_contains_label(storybook: &StorybookWindow, fragment: &str) -> bool {
    storybook
        .scene
        .as_ref()
        .is_some_and(|scene| node_contains_label(scene.tree.root(), fragment))
}

pub(super) fn scene_document_id(
    storybook: &StorybookWindow,
) -> Result<&str, Box<dyn std::error::Error>> {
    storybook
        .scene
        .as_ref()
        .map(|scene| scene.document_id.as_str())
        .ok_or_else(|| "missing preview scene".into())
}

pub(super) fn node_contains_label(node: &UiNode, fragment: &str) -> bool {
    node.props().label.contains(fragment)
        || node
            .children()
            .iter()
            .any(|child| node_contains_label(child, fragment))
}

pub(super) fn node_role_count(node: &UiNode, role: &str) -> usize {
    usize::from(node.props().text.role == role)
        + node
            .children()
            .iter()
            .map(|child| node_role_count(child, role))
            .sum::<usize>()
}

pub(super) fn pixel_diff_count(
    left: &crate::canvas::Canvas,
    right: &crate::canvas::Canvas,
) -> usize {
    left.pixels()
        .iter()
        .zip(right.pixels().iter())
        .filter(|(left, right)| left != right)
        .count()
}

pub(super) fn frame_render_request(
    storybook: &StorybookWindow,
    width: usize,
    height: usize,
) -> FrameRenderRequest<'_> {
    FrameRenderRequest {
        width,
        height,
        fixtures: &storybook.catalog.fixtures,
        selected_index: storybook.selected_index,
        scene: storybook.scene.as_ref(),
        scroll_y: storybook.scroll_y,
        sidebar_scroll: storybook.sidebar_scroll,
        file_tree_state: storybook.file_tree_state.clone(),
        settings_state: &storybook.settings_state,
        dark: storybook.dark,
        interaction: &storybook.interaction,
        typography: storybook.typography,
        last_command_label: &storybook.last_command_label,
        task_context_menu: storybook.task_context_menu.as_ref(),
        hovered_node_id: storybook.hovered_node_id.as_deref(),
        hovered_action_node_id: storybook.hovered_action_node_id.as_ref(),
        animation_phase: 0,
    }
}

pub(super) struct TextDiagramEngine;

impl DiagramRenderEngine for TextDiagramEngine {
    fn render(&self, request: DiagramRenderRequest<'_>) -> Result<RenderedDiagram, String> {
        Ok(RenderedDiagram {
            node_id: request.node_id.to_string(),
            kind: "mermaid".to_string(),
            svg: r#"<svg xmlns="http://www.w3.org/2000/svg"><text>Artifact Needle</text></svg>"#
                .to_string(),
        })
    }
}
