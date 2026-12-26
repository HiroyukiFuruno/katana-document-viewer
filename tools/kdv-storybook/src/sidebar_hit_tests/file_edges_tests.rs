use super::*;

#[test]
fn sidebar_hit_rejects_clicks_outside_rendered_sidebar_content_inset() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();

    assert_eq!(
        None,
        SidebarHit::hit(
            SIDEBAR_CONTENT_INSET.saturating_sub(1) as f32,
            33.0,
            request(&fixtures, &interaction, 0, 120)
        )
    );
    assert_eq!(
        None,
        SidebarHit::hit(
            SIDEBAR_WIDTH.saturating_sub(SIDEBAR_CONTENT_INSET / 2) as f32,
            33.0,
            request(&fixtures, &interaction, 0, 120)
        )
    );
    assert_eq!(
        None,
        SidebarHit::hit(24.0, 2.0, request(&fixtures, &interaction, 0, 120))
    );
    assert_eq!(
        None,
        SidebarHit::hit(24.0, 118.0, request(&fixtures, &interaction, 0, 120))
    );
}

#[test]
fn sidebar_hit_selects_each_file_under_categories() {
    let fixtures = fixtures();
    let interaction = ViewerInteractionConfig::default();
    let selected = ["direct/sample.md", "katana/html-alignment.htm"]
        .into_iter()
        .filter_map(|item_id| {
            let (x, y) = file_tree_item_canvas_point(&fixtures, &interaction, item_id, 900);
            match SidebarHit::hit(x, y, request(&fixtures, &interaction, 0, 900)) {
                Some(SidebarHitResult::FileTree(FileTreeAction::SelectFile { file_id })) => {
                    fixtures.iter().position(|fixture| fixture.label == file_id)
                }
                _ => None,
            }
        })
        .collect::<HashSet<_>>();

    assert!(selected.contains(&0));
    assert!(selected.contains(&1));
}
