use super::*;

#[test]
fn fast_surface_parity_fixtures_do_not_include_diagram_sources() {
    for fixture in KATANA_VIEWER_SURFACE_PARITY_FAST_FIXTURES {
        assert!(
            !is_diagram_heavy_fixture(fixture),
            "fast surface parity fixture must not include diagram-heavy source: {fixture}"
        );
    }
}

#[test]
fn surface_parity_frame_hosts_full_export_surface_width() {
    assert!(
        preview_content_width(FRAME_WIDTH) >= SURFACE_WIDTH,
        "surface parity frame must host the full export surface width: expected at least {SURFACE_WIDTH}, got {}",
        preview_content_width(FRAME_WIDTH)
    );
}

#[test]
fn katana_sample_export_surface_tree_places_table_at_target_plus_padding()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = SurfaceParitySupport::build_export_tree_scene("katana/sample.md", false)?;
    let badge_note_y = SurfaceParitySupport::direct_child_y_for_label(
        scene.tree.root(),
        "Three badges should appear",
    )
    .ok_or("badge note child must be present in export surface tree")?;
    let badge_note_target_y =
        SurfaceParitySupport::target_y_for_raw(&scene, "Three badges should appear")
            .ok_or("badge note target must be present")?;
    let long_inline_code_y = SurfaceParitySupport::direct_child_y_for_label(
        scene.tree.root(),
        "This is a very long line to verify horizontal scrolling",
    )
    .ok_or("long inline code child must be present in export surface tree")?;
    let long_inline_code_target_y = SurfaceParitySupport::target_y_for_raw(
        &scene,
        "This is a very long line to verify horizontal scrolling",
    )
    .ok_or("long inline code target must be present")?;
    let table_y = SurfaceParitySupport::direct_child_y_for_role_and_label(
        scene.tree.root(),
        "table",
        "Table after list",
    )
    .ok_or("table child must be present in export surface tree")?;
    let target_y = SurfaceParitySupport::target_y_for_raw(&scene, "Table after list")
        .ok_or("table target must be present")?;

    assert_eq!(badge_note_target_y, badge_note_y);
    assert_eq!(long_inline_code_target_y, long_inline_code_y);
    assert_eq!(target_y, table_y);
    Ok(())
}

#[test]
fn katana_sample_export_surface_tree_places_blockquote_at_target_plus_padding()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = SurfaceParitySupport::build_export_tree_scene("katana/sample.md", false)?;
    let blockquote_y = SurfaceParitySupport::tree_y_for_label(scene.tree.root(), "Bold quote")
        .ok_or_else(|| {
            format!(
                "decorated blockquote child must be present in export surface tree: {:?}",
                SurfaceParitySupport::ui_nodes_by_role(&scene, "blockquote")
            )
        })?;
    let target_y = SurfaceParitySupport::target_y_for_raw(&scene, "> **Bold quote**")
        .ok_or("decorated blockquote target must be present")?;

    assert_eq!(target_y, blockquote_y);
    Ok(())
}

#[test]
fn katana_sample_export_surface_tree_places_note_block_at_target_plus_padding()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = SurfaceParitySupport::build_export_tree_scene("katana/sample.md", false)?;
    let note_y = SurfaceParitySupport::tree_y_for_label(
        scene.tree.root(),
        "Note GitHub",
    )
    .ok_or_else(|| {
        format!(
            "legacy note block child must be present in export surface tree: blockquotes={:?} alerts={:?}",
            SurfaceParitySupport::ui_nodes_by_role(&scene, "blockquote"),
            SurfaceParitySupport::ui_nodes_by_role(&scene, "alert")
        )
    })?;
    let target_y = SurfaceParitySupport::target_y_for_raw(&scene, "> **Note**")
        .ok_or("legacy note target must be present")?;

    assert_eq!(target_y, note_y);
    Ok(())
}
