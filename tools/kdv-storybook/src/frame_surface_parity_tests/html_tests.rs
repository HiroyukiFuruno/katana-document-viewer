use super::*;

#[test]
fn katana_sample_export_surface_tree_preserves_explicit_diagram_wrapper_geometry()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = SurfaceParitySupport::build_export_tree_scene("katana/sample.md", false)?;
    let target = SurfaceParitySupport::target_for_raw(&scene, "```mermaid\ngraph LR")
        .ok_or("graph diagram target must be present")?;
    let (diagram, _) = SurfaceParitySupport::direct_child_with_y_for_semantic_id(
        scene.tree.root(),
        target.node_id.0.as_str(),
    )
    .ok_or("graph diagram child must be present in export surface tree")?;
    let image = diagram
        .children()
        .first()
        .ok_or("graph diagram export wrapper must contain the image")?;
    let image_top_margin = SurfaceParitySupport::dimension_px(&image.props().common.margin.top);
    let image_height = SurfaceParitySupport::node_height_px(image);
    let wrapper_height = SurfaceParitySupport::node_height_px(diagram);
    let display_height = i32::try_from(
        image
            .props()
            .image_surface
            .display_height_milli
            .div_ceil(1000),
    )?;

    assert_eq!(UiVisualRole::ExportMediaFrame, image.props().visual_role);
    assert_eq!(
        0, image_top_margin,
        "KUC applies the export image top margin"
    );
    assert_eq!(
        wrapper_height, image_height,
        "the image clip uses the full wrapper"
    );
    assert_eq!(
        wrapper_height,
        display_height + EXPORT_MEDIA_VERTICAL_MARGIN_PX * 2,
        "the export wrapper reserves both diagram margins without clipping the image"
    );
    Ok(())
}

#[test]
fn katana_sample_long_inline_code_uses_export_surface_text_width()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = SurfaceParitySupport::build_export_tree_scene("katana/sample.md", false)?;
    let node = SurfaceParitySupport::direct_child_for_label(
        scene.tree.root(),
        "This is a very long line to verify horizontal scrolling",
    )
    .ok_or("long inline code child must be present in export surface tree")?;

    assert_eq!(
        UiDimension::Px(1168),
        node.props().common.width,
        "long inline code must use KatanA/export surface text width, not full surface width"
    );
    Ok(())
}

#[test]
fn katana_html_export_surface_reserves_rich_paragraph_wrapped_height()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = SurfaceParitySupport::build_export_tree_scene("katana/sample_html.md", false)?;
    let node = SurfaceParitySupport::direct_child_for_label(
        scene.tree.root(),
        "Three badges should appear",
    )
    .ok_or("rich badge note must be present in export surface tree")?;

    assert_eq!(UiDimension::Px(46), node.props().common.height);
    Ok(())
}

#[test]
fn direct_html_export_surface_tree_preserves_right_link_span()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = SurfaceParitySupport::build_export_tree_scene("direct/html-alignment.htm", false)?;
    let node =
        SurfaceParitySupport::direct_child_for_label(scene.tree.root(), "Right aligned link")
            .ok_or("right aligned link child must be present in export surface tree")?;

    assert_eq!("html-right", node.props().text.role);
    assert_eq!(UiDimension::Px(1168), node.props().common.width);
    assert_eq!(
        "https://example.com/kdv",
        node.props().text.spans[0].link_target
    );
    Ok(())
}

#[test]
fn direct_html_surface_parity_scene_preserves_right_link_span()
-> Result<(), Box<dyn std::error::Error>> {
    let rendered = SurfaceParitySupport::render_fixture("direct/html-alignment.htm", false)?;
    let node = SurfaceParitySupport::direct_child_for_label(
        rendered.scene.tree.root(),
        "Right aligned link",
    )
    .ok_or("right aligned link child must be present in surface parity scene")?;

    assert_eq!("html-right", node.props().text.role);
    assert_eq!(
        "https://example.com/kdv",
        node.props().text.spans[0].link_target
    );
    Ok(())
}
