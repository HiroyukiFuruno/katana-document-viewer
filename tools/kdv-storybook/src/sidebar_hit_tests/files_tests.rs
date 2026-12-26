use super::*;

#[test]
fn sidebar_hit_selects_kuc_file_tree_fixture() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let (x, y) = file_tree_item_canvas_point(&fixtures, &interaction, "direct/sample.md", 900);
    let hit = SidebarHit::hit(x, y, request(&fixtures, &interaction, 0, 900));

    assert_eq!(
        Some(SidebarHitResult::FileTree(FileTreeAction::SelectFile {
            file_id: "direct/sample.md".to_string()
        })),
        hit
    );
}

#[test]
fn sidebar_hit_returns_kuc_file_tree_directory_toggle() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let (x, y) = file_tree_item_canvas_point(&fixtures, &interaction, "direct", 900);
    let hit = SidebarHit::hit(x, y, request(&fixtures, &interaction, 0, 900));

    assert_eq!(
        Some(SidebarHitResult::FileTree(
            FileTreeAction::ToggleDirectory {
                directory_id: "direct".to_string()
            }
        )),
        hit
    );
}

#[test]
fn sidebar_hit_selects_rendered_kuc_file_row_center() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let (x, y) = rendered_file_row_canvas_point_at_scale(&fixtures, &interaction, 900, 2.0);
    let hit = SidebarHit::hit(x, y, request(&fixtures, &interaction, 0, 900));

    assert_eq!(
        Some(SidebarHitResult::FileTree(FileTreeAction::SelectFile {
            file_id: "direct/sample.md".to_string()
        })),
        hit
    );
}

#[test]
fn sidebar_hit_selects_rendered_kuc_file_row_host_action_rect() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let (x, y) = rendered_host_action_canvas_point(&fixtures, &interaction, 900, |plan| {
        matches!(
            FileTree::action_from_host_plan(plan),
            Some(FileTreeAction::SelectFile { file_id }) if file_id == "direct/sample.md"
        )
    });
    let hit = SidebarHit::hit(x, y, request(&fixtures, &interaction, 0, 900));

    assert_eq!(
        Some(SidebarHitResult::FileTree(FileTreeAction::SelectFile {
            file_id: "direct/sample.md".to_string()
        })),
        hit
    );
}

#[test]
fn sidebar_hit_selects_retina_presented_file_row_without_click_offset() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let (logical_x, logical_y) =
        rendered_file_row_canvas_point_at_scale(&fixtures, &interaction, 900, 2.0);
    let physical_x = logical_x * 2.0;
    let physical_y = logical_y * 2.0;
    let canvas_point = crate::window_coordinates::window_point_to_canvas_point(
        crate::window_coordinates::WindowPoint::new(physical_x, physical_y),
        crate::window_coordinates::SurfaceSize::new(SIDEBAR_WIDTH * 2, 900 * 2),
        crate::window_coordinates::SurfaceSize::new(SIDEBAR_WIDTH, 900),
    );
    assert!(
        canvas_point.is_some(),
        "Retina sidebar physical point must normalize into logical canvas point"
    );
    let Some(canvas_point) = canvas_point else {
        return;
    };
    let hit = SidebarHit::hit(
        canvas_point.x as f32,
        canvas_point.y as f32,
        request(&fixtures, &interaction, 0, 900),
    );

    assert_eq!(
        Some(SidebarHitResult::FileTree(FileTreeAction::SelectFile {
            file_id: "direct/sample.md".to_string()
        })),
        hit
    );
}

#[test]
fn sidebar_hit_selects_large_window_file_and_setting_without_click_offset() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let height = 1496;
    let (file_x, file_y) =
        rendered_host_action_canvas_point(&fixtures, &interaction, height, |plan| {
            matches!(
                FileTree::action_from_host_plan(plan),
                Some(FileTreeAction::SelectFile { file_id }) if file_id == "direct/sample.md"
            )
        });
    let file_hit = SidebarHit::hit(file_x, file_y, request(&fixtures, &interaction, 0, height));

    assert_eq!(
        Some(SidebarHitResult::FileTree(FileTreeAction::SelectFile {
            file_id: "direct/sample.md".to_string()
        })),
        file_hit
    );

    let (setting_x, setting_y) =
        rendered_settings_host_action_canvas_point(&fixtures, &interaction, height, "hover");
    let setting_hit = SidebarHit::hit(
        setting_x,
        setting_y,
        request(&fixtures, &interaction, 0, height),
    );

    assert!(
        matches!(
            setting_hit,
            Some(SidebarHitResult::SettingsAction(SettingsListAction::UpdateField {
                ref field_id,
                ..
            })) if field_id == "hover"
        ),
        "large window settings click did not resolve KUC SettingsList action: {setting_hit:?}"
    );
}
