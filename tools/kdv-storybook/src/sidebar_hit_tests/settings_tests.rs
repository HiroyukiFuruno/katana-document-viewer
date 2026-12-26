use super::*;

#[test]
fn sidebar_hit_selects_kuc_settings_select_from_control_lane() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let target = settings_update_target(&fixtures, &interaction, "theme", 900);
    let hit = match SidebarHit::hit(
        target_canvas_x(&target),
        target_canvas_y(&target),
        request(&fixtures, &interaction, 0, 900),
    ) {
        Some(SidebarHitResult::SettingsAction(SettingsListAction::UpdateField {
            field_id,
            ..
        })) => Some(field_id),
        _ => None,
    };

    assert_eq!(Some("theme".to_string()), hit);
}

#[test]
fn sidebar_hit_selects_kuc_settings_select_from_label_lane() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let target = settings_update_target(&fixtures, &interaction, "theme", 900);
    let hit = match SidebarHit::hit(
        sidebar_content_x() as f32 + target.left + 1.0,
        target_canvas_y(&target),
        request(&fixtures, &interaction, 0, 900),
    ) {
        Some(SidebarHitResult::SettingsAction(SettingsListAction::UpdateField {
            field_id,
            ..
        })) => Some(field_id),
        _ => None,
    };

    assert_eq!(Some("theme".to_string()), hit);
}

#[test]
fn sidebar_hit_ignores_rendered_settings_search_box_row() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let target = settings_section_target(&fixtures, &interaction, "display", 900);
    let hit = SidebarHit::hit(
        target_canvas_x(&target),
        SIDEBAR_CONTENT_INSET as f32 + target.top - 1.0,
        request(&fixtures, &interaction, 0, 900),
    );

    assert_eq!(None, hit);
}

#[test]
fn sidebar_hit_returns_kuc_settings_section_toggle() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let target = settings_section_target(&fixtures, &interaction, "display", 900);
    let hit = match SidebarHit::hit(
        target_canvas_x(&target),
        target_canvas_y(&target),
        request(&fixtures, &interaction, 0, 900),
    ) {
        Some(SidebarHitResult::SettingsAction(SettingsListAction::ToggleSection {
            section_id,
        })) => Some(section_id),
        _ => None,
    };

    assert_eq!(Some("display".to_string()), hit);
}

#[test]
fn sidebar_hit_selects_kuc_settings_select_fields() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let fields = ["theme", "mode"]
        .into_iter()
        .filter_map(|field_id| {
            let target = settings_update_target(&fixtures, &interaction, field_id, 900);
            settings_update_field_at(&fixtures, &interaction, target, 900)
        })
        .collect::<HashSet<_>>();

    assert!(fields.contains("theme"));
    assert!(fields.contains("mode"));
}

#[test]
fn sidebar_hit_does_not_synthesize_readonly_settings_field_action() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let target = settings_field_target_option(&fixtures, &interaction, "viewport", 900);

    assert!(
        target.is_none(),
        "readonly state fields must not become synthesized KDV SettingsAction values"
    );
}

#[test]
fn sidebar_hit_selects_scrolled_file_tree_item() {
    let fixtures = (0..40)
        .map(|index| fixture(&format!("katana/group/file-{index}.md")))
        .collect::<Vec<_>>();
    let interaction = ViewerInteractionConfig::default();
    let scroll = StorybookSidebarScroll {
        tree_y: 560,
        settings_y: 0,
    };
    let (x, y) = file_tree_item_canvas_point_with_scroll(
        &fixtures,
        &interaction,
        "katana/group/file-25.md",
        scroll,
        900,
    );
    let selected = match SidebarHit::hit(
        x,
        y,
        request_with_scroll(&fixtures, &interaction, 0, scroll, 900),
    ) {
        Some(SidebarHitResult::FileTree(FileTreeAction::SelectFile { file_id })) => {
            fixtures.iter().position(|fixture| fixture.label == file_id)
        }
        _ => None,
    };

    assert!(
        matches!(selected, Some(index) if index >= 20),
        "scrolled FileTree did not expose lower fixture items: {selected:?}"
    );
}

#[test]
fn sidebar_hit_uses_rendered_kuc_host_actions_for_file_tree() {
    let source = concat!(
        include_str!("../sidebar_hit.rs"),
        include_str!("../sidebar_hit/interaction.rs")
    );

    assert!(source.contains("StorybookSidebar::render"));
    assert!(source.contains("UiTreeSurfaceHost"));
    assert!(source.contains("host_action_hits"));
    assert!(source.contains("FileTree::action_from_host_plan"));
    assert!(!source.contains("FileTreeHitTestInput"));
    assert!(!source.contains("hit_target_with_state"));
}
