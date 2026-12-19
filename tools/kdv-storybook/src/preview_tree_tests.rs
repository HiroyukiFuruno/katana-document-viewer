use super::*;

#[test]
fn preview_build_katana_sample_keeps_markdown_roles() -> Result<(), Box<dyn std::error::Error>> {
    let scene = build_scene("katana/sample_basic.md")?;

    for role in [
        "heading",
        "code",
        "table",
        "alert",
        "blockquote",
        "footnote",
        "list-marker",
        "list-item",
    ] {
        assert!(
            role_count(scene.tree.root(), role) > 0,
            "missing KUC text role: {role}",
        );
    }
    assert!(indented_list_node_count(scene.tree.root()) > 0);
    Ok(())
}

#[test]
fn preview_build_katana_sample_keeps_heading_inline_code_spans_without_raw_backticks()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = build_scene("katana/sample.md")?;
    let heading = first_node_with_label_fragment(scene.tree.root(), "Centered Heading")
        .ok_or("heading node missing")?;

    assert!(
        heading
            .props()
            .text
            .spans
            .iter()
            .any(|span| span.text == r#"<h1 align="center">"# && span.style.inline_code)
    );
    assert!(!heading.props().label.contains('`'));
    assert!(!heading.props().label.starts_with('#'));
    assert!(
        !heading
            .props()
            .text
            .spans
            .iter()
            .any(|span| span.text.contains('`'))
    );
    assert!(
        !heading
            .props()
            .text
            .spans
            .iter()
            .any(|span| span.text.contains('#'))
    );
    Ok(())
}

#[test]
fn preview_build_katana_sample_preserves_heading_spaces_in_kuc_tree()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = build_scene("katana/sample.md")?;
    let h1 = first_node_with_label_fragment(scene.tree.root(), "H1 Heading")
        .ok_or("H1 heading node missing")?;
    let numbered = first_node_with_label_fragment(scene.tree.root(), "2.1 Heading Levels")
        .ok_or("numbered heading node missing")?;

    assert_eq!("H1 Heading", h1.props().label);
    assert_eq!("H1 Heading", text_span_label(h1));
    assert_eq!(vec!["H1 Heading"], text_span_texts(h1));
    assert_eq!("2.1 Heading Levels", numbered.props().label);
    assert_eq!("2.1 Heading Levels", text_span_label(numbered));
    assert_eq!(vec!["2.1 Heading Levels"], text_span_texts(numbered));
    Ok(())
}

#[test]
fn preview_build_katana_sample_renders_normalizable_svg_without_raw_uri()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = build_scene("katana/sample.md")?;

    assert_eq!(
        0,
        label_fragment_count(scene.tree.root(), "data:image/svg+xml"),
        "README header SVG data URI must not leak into the semantic text label"
    );
    for fragment in ["width=%22128", "dominant-baseline", "text-anchor=%22middle"] {
        assert_eq!(
            0,
            label_fragment_count(scene.tree.root(), fragment),
            "normalized SVG data URI fragment must not remain visible raw text: {fragment}"
        );
    }
    assert!(
        kind_count(scene.tree.root(), UiNodeKind::ImageSurface) > 0,
        "other valid fixture SVG sources must still produce KUC image surfaces"
    );
    Ok(())
}

#[test]
fn preview_build_direct_html_keeps_alignment_roles() -> Result<(), Box<dyn std::error::Error>> {
    let scene = build_scene("direct/html-alignment.html")?;

    assert!(role_count(scene.tree.root(), "html-centered-preview") > 0);
    assert!(role_count(scene.tree.root(), "html-right-preview") > 0);
    assert!(role_count(scene.tree.root(), "html-left-preview") > 0);
    let right = first_node_for_role(scene.tree.root(), "html-right-preview")
        .ok_or("html-right-preview node missing")?;
    let expected_content_width = 800;
    assert_eq!(
        UiDimension::Px(expected_content_width),
        right.props().common.width,
        "html-right node must use the full native document content viewport"
    );
    assert!(role_count(scene.tree.root(), "table") > 0);
    assert!(
        kind_count(scene.tree.root(), UiNodeKind::Accordion) > 0,
        "accordion kind missing; html-accordion role count={} label={}",
        role_count(scene.tree.root(), "html-accordion"),
        first_label_for_role(scene.tree.root(), "html-accordion")
    );
    Ok(())
}
