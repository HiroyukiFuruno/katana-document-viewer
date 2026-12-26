use super::*;

impl MatrixSupport {
    pub(super) fn build_scene(
        case: &MatrixCase,
    ) -> Result<PreviewScene, Box<dyn std::error::Error>> {
        PreviewBuilder::default().build(
            &StorybookFixture {
                label: case.fixture.to_string(),
                path: Self::fixture_path(case.fixture),
            },
            ViewerViewport {
                width: 960.0,
                height: VIEWPORT_HEIGHT,
            },
            true,
            ViewerInteractionConfig::default(),
        )
    }

    pub(super) fn assert_scene(case: &MatrixCase, scene: &PreviewScene) {
        assert_eq!(0, scene.failed_asset_count, "{}", case.fixture);
        assert!(scene.node_count > 0, "{}", case.fixture);
        assert!(scene.surface.is_some(), "{}", case.fixture);
        Self::assert_asset_counts(case, scene);
        Self::assert_tree(case, scene);
    }

    pub(super) fn assert_asset_counts(case: &MatrixCase, scene: &PreviewScene) {
        assert!(
            scene.image_surface_count >= case.minimum_image_surfaces,
            "{} images {} < {}",
            case.fixture,
            scene.image_surface_count,
            case.minimum_image_surfaces
        );
    }

    pub(super) fn assert_tree(case: &MatrixCase, scene: &PreviewScene) {
        let node = scene.tree.root();
        for role in case.roles {
            assert!(Self::count_role(node, role) > 0, "{} {role}", case.fixture);
        }
        for style in case.styles {
            assert!(
                Self::count_style(node, style) > 0,
                "{} {style}",
                case.fixture
            );
        }
        for kind in case.kinds {
            assert!(
                Self::count_kind(node, *kind) > 0,
                "{} {kind:?}",
                case.fixture
            );
        }
        for action in case.host_actions {
            assert!(
                Self::count_action(node, action) > 0,
                "{} {action}",
                case.fixture
            );
        }
        for action in case.internal_diagram_actions {
            assert!(
                Self::count_internal_diagram_action(scene, action) > 0,
                "{} {action}",
                case.fixture
            );
        }
    }
}
