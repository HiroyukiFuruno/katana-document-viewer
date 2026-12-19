use super::PreviewBuilder;
use crate::catalog::StorybookFixture;
use crate::frame::StorybookFrameRenderer;
use crate::preview_build_request::{PreviewBuildAssetMode, PreviewBuildRequest};
use katana_document_viewer::{
    ViewerInteractionConfig, ViewerMode, ViewerSearchState, ViewerTypographyConfig, ViewerViewport,
};
use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind};
use std::path::PathBuf;

#[path = "preview_assets_tests.rs"]
mod assets;
#[path = "preview_support_tests.rs"]
mod support;
#[path = "preview_tree_tests.rs"]
mod tree;
use support::{
    action_count, first_label_for_role, first_node_for_role, first_node_with_label_fragment,
    indented_list_node_count, kind_count, label_fragment_count, role_count, style_count,
    text_span_label, text_span_texts,
};

#[test]
fn preview_build_does_not_paint_hover_without_active_target()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = StorybookFixture {
        label: "direct/sample.md".to_string(),
        path: fixture_path("assets/fixtures/direct/sample.md"),
    };
    let viewport = ViewerViewport {
        width: 800.0,
        height: 600.0,
    };
    let disabled = PreviewBuilder::default().build_without_preview_surface(
        &fixture,
        viewport,
        true,
        ViewerInteractionConfig {
            hover_highlight_enabled: false,
            ..ViewerInteractionConfig::default()
        },
    )?;
    let enabled = PreviewBuilder::default().build_without_preview_surface(
        &fixture,
        viewport,
        true,
        ViewerInteractionConfig::default(),
    )?;

    assert_eq!(0, style_count(disabled.tree.root(), "kdv-hover-highlight"));
    assert_eq!(0, style_count(enabled.tree.root(), "kdv-hover-highlight"));
    Ok(())
}

#[test]
fn preview_typography_build_does_not_attach_export_surface()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewBuilder::default().build_with_typography(
        &StorybookFixture {
            label: "katana/sample.md".to_string(),
            path: fixture_path("assets/fixtures/katana/sample.md"),
        },
        ViewerViewport {
            width: 800.0,
            height: 600.0,
        },
        false,
        ViewerTypographyConfig::default(),
    )?;

    assert!(scene.surface.is_none());
    Ok(())
}

#[test]
fn preview_build_keeps_kuc_diagram_controls() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = StorybookFixture {
        label: "direct/sample.md".to_string(),
        path: fixture_path("assets/fixtures/direct/sample.md"),
    };
    let scene = PreviewBuilder::default().build_without_preview_surface(
        &fixture,
        ViewerViewport {
            width: 800.0,
            height: 600.0,
        },
        true,
        ViewerInteractionConfig::default(),
    )?;

    assert!(action_count(scene.tree.root(), "pan-up") > 0);
    assert!(action_count(scene.tree.root(), "reset-view") > 0);
    assert!(action_count(scene.tree.root(), "fullscreen") > 0);
    Ok(())
}

fn build_scene(path: &str) -> Result<super::PreviewScene, Box<dyn std::error::Error>> {
    PreviewBuilder::default().build_without_preview_surface(
        &StorybookFixture {
            label: path.to_string(),
            path: fixture_path(&format!("assets/fixtures/{path}")),
        },
        ViewerViewport {
            width: 800.0,
            height: 600.0,
        },
        true,
        ViewerInteractionConfig::default(),
    )
}

#[test]
fn sample_top_description_target_uses_rendered_line_height()
-> Result<(), Box<dyn std::error::Error>> {
    const NATIVE_VIEWPORT_WIDTH: f32 = 1187.0;
    const NATIVE_VIEWPORT_HEIGHT: f32 = 2225.0;
    // 固定 KatanA の描画結果では游ゴシックと Noto Sans CJK で本文が1行に収まる。
    let (description_top, description_height): (f32, f32) = if cfg!(target_os = "linux") {
        (71.5, 20.5)
    } else if cfg!(target_os = "windows") {
        (78.5, 22.5)
    } else {
        (73.5, 42.0)
    };
    let fixture = StorybookFixture {
        label: "katana/sample.md".to_string(),
        path: fixture_path("assets/fixtures/katana/sample.md"),
    };
    let scene = PreviewBuilder::default().build_with_typography(
        &fixture,
        ViewerViewport {
            width: NATIVE_VIEWPORT_WIDTH,
            height: NATIVE_VIEWPORT_HEIGHT,
        },
        false,
        ViewerTypographyConfig {
            preview_font_size: 14,
        },
    )?;
    let target = scene
        .targets
        .iter()
        .find(|target| {
            target
                .source
                .raw
                .text
                .starts_with("This document is a comprehensive sample")
        })
        .ok_or("sample top description target missing")?;
    let rendered = node_with_id(scene.tree.root(), target.node_id.0.as_str())
        .ok_or("sample top description rendered node missing")?;

    let expected_bottom = (description_top + description_height.ceil()).ceil();
    let expected_top = description_top.floor();
    assert!(target.source.line_column_range.end.line > target.source.line_column_range.start.line);
    assert_eq!(
        UiDimension::Px(description_height.ceil() as u16),
        rendered.props().common.height,
        "KDV must pass the native planned height into the KUC Text node: target={target:?}, kind={:?}, semantic_node_id={}",
        rendered.kind(),
        rendered.props().common.semantic_node_id,
    );
    assert_eq!(expected_top, target.rect.y);
    assert_eq!(expected_bottom - expected_top, target.rect.height);
    Ok(())
}

fn fixture_path(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../{path}"))
}

fn node_with_id<'a>(node: &'a UiNode, node_id: &str) -> Option<&'a UiNode> {
    if node.id().as_str() == node_id {
        return Some(node);
    }
    node.children()
        .iter()
        .find_map(|child| node_with_id(child, node_id))
}
