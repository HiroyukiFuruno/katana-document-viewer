use super::PreviewBuilder;
use crate::KucDiagramControlResolver;
use crate::catalog::StorybookFixture;
use katana_document_viewer::{ViewerInteractionConfig, ViewerViewport};
use katana_ui_core::render_model::{UiDimension, UiNode, UiNodeKind};
use katana_ui_core_storybook::{UiTreeRenderArea, UiTreeSurfaceHost};
use std::path::PathBuf;

#[test]
fn katana_preview_feature_matrix_by_fixture() -> Result<(), Box<dyn std::error::Error>> {
    for case in feature_cases() {
        let scene = build_scene(case.fixture)?;

        for role in case.roles {
            assert!(
                count_role(scene.tree.root(), role) > 0,
                "{} {role}",
                case.fixture
            );
        }
        for style in case.styles {
            assert!(
                count_style(scene.tree.root(), style) > 0,
                "{} {style}",
                case.fixture
            );
        }
        for kind in case.kinds {
            assert!(
                count_kind(scene.tree.root(), *kind) > 0,
                "{} {kind:?}",
                case.fixture
            );
        }
        for action in case.host_actions {
            assert!(
                count_action(scene.tree.root(), action) > 0,
                "{} {action}",
                case.fixture
            );
        }
        for action in case.internal_diagram_actions {
            assert!(
                count_internal_diagram_action(&scene, action) > 0,
                "{} {action}",
                case.fixture
            );
        }
        assert!(
            count_indented_list_nodes(scene.tree.root()) >= case.minimum_indented_list_nodes,
            "{} indented list nodes",
            case.fixture
        );
        assert!(
            scene.loaded_asset_count >= case.minimum_loaded_assets,
            "{} loaded assets {} < {}",
            case.fixture,
            scene.loaded_asset_count,
            case.minimum_loaded_assets
        );
        assert!(
            scene.image_surface_count >= case.minimum_image_surfaces,
            "{} image surfaces {} < {}",
            case.fixture,
            scene.image_surface_count,
            case.minimum_image_surfaces
        );
    }
    Ok(())
}

struct FeatureCase {
    fixture: &'static str,
    roles: &'static [&'static str],
    styles: &'static [&'static str],
    kinds: &'static [UiNodeKind],
    host_actions: &'static [&'static str],
    internal_diagram_actions: &'static [&'static str],
    minimum_indented_list_nodes: usize,
    minimum_loaded_assets: usize,
    minimum_image_surfaces: usize,
}

fn build_scene(path: &str) -> Result<super::PreviewScene, Box<dyn std::error::Error>> {
    PreviewBuilder::default().build_without_preview_surface(
        &StorybookFixture {
            label: path.to_string(),
            path: fixture_path(&format!("assets/fixtures/{path}")),
        },
        ViewerViewport {
            width: 800.0,
            height: 12000.0,
        },
        true,
        ViewerInteractionConfig::default(),
    )
}

fn fixture_path(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../{path}"))
}

#[path = "preview_feature_matrix_tests/feature_cases_tests.rs"]
mod feature_cases;

use feature_cases::feature_cases;

#[path = "preview_feature_matrix_tests/tree_queries_tests.rs"]
mod tree_queries;

use tree_queries::{
    count_action, count_indented_list_nodes, count_internal_diagram_action, count_kind, count_role,
    count_style,
};
