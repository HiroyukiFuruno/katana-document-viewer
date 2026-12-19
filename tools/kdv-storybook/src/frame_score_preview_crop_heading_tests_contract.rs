use super::{
    KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT, KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
    KATANA_PREVIEW_CROP_LINUX_X64_REFERENCE, KATANA_PREVIEW_CROP_MACOS_REFERENCE,
    KATANA_PREVIEW_CROP_REFERENCE, KucThemeBridge, LocalRuleHeadingMetrics, PreviewCrop,
    find_text_node, within_percent,
};

#[test]
fn sample_heading_uses_regular_preview_spans() -> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewCrop::render_score_scene("katana/sample.md", true)?;
    let heading = find_text_node(scene.tree.root(), "KatanA Rendering")
        .ok_or("sample heading text node must be present")?;
    assert_eq!("heading", heading.props().text.role);
    assert!(
        heading
            .props()
            .text
            .spans
            .iter()
            .all(|span| !span.style.bold),
        "ordinary Markdown heading must not acquire bold inline spans: {:?}",
        heading.props().text.spans
    );
    Ok(())
}
#[test]
fn storybook_heading_targets_and_hits_share_document_host_geometry()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewCrop::render_score_scene_for_viewport(
        "katana/sample.md",
        KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
        KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
        false,
    )?;
    let hits = KucThemeBridge::document_host_with_typography(
        scene.theme.clone(),
        scene.document_typography,
    )
    .document_node_hits(
        scene.tree.root(),
        katana_ui_core_storybook::UiTreeRenderArea {
            x: 0,
            y: 0,
            width: KATANA_PREVIEW_CONTENT_LOGICAL_WIDTH,
            height: KATANA_PREVIEW_CONTENT_LOGICAL_HEIGHT,
            scroll_y: 0.0,
        },
    );
    for text in ["H1 Heading", "H2 Heading", "H3 Heading"] {
        let target = scene
            .targets
            .iter()
            .find(|target| target.source.raw.text.contains(text))
            .ok_or_else(|| format!("missing target for {text}"))?;
        let hit = hits
            .iter()
            .find(|hit| {
                hit.semantic_node_id
                    .as_ref()
                    .is_some_and(|node_id| node_id.as_str() == target.node_id.0)
            })
            .ok_or_else(|| format!("missing host hit for {text}"))?;
        assert_eq!(target.rect.x as usize, hit.rect.x, "{text} hit x");
        assert_eq!(target.rect.y as usize, hit.rect.y, "{text} hit y");
        assert_eq!(
            target.rect.width as usize, hit.rect.width,
            "{text} hit width"
        );
        assert_eq!(
            target.rect.height as usize, hit.rect.height,
            "{text} hit height"
        );
    }
    Ok(())
}
#[test]
fn storybook_sample_rule_and_following_heading_bands_match_katana_reference()
-> Result<(), Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(KATANA_PREVIEW_CROP_REFERENCE)?;
    let candidate = PreviewCrop::render_storybook_top_score_crop("katana/sample.md", false)?;
    let reference_metrics = LocalRuleHeadingMetrics::collect(&reference)?;
    let candidate_metrics = LocalRuleHeadingMetrics::collect(&candidate)?;

    assert!(
        candidate_metrics
            .rule
            .min_y
            .abs_diff(reference_metrics.rule.min_y)
            <= 2
            && candidate_metrics
                .rule
                .max_y
                .abs_diff(reference_metrics.rule.max_y)
                <= 2
            && within_percent(
                candidate_metrics.rule.width(),
                reference_metrics.rule.width(),
                99,
                101
            ),
        "storybook horizontal rule band diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    assert!(
        candidate_metrics
            .heading
            .min_y
            .abs_diff(reference_metrics.heading.min_y)
            <= 2
            && candidate_metrics
                .heading
                .max_y
                .abs_diff(reference_metrics.heading.max_y)
                <= 2,
        "storybook heading after horizontal rule diverges from KatanA reference: reference={reference_metrics:?} candidate={candidate_metrics:?}"
    );
    Ok(())
}

#[test]
fn storybook_sample_rule_heading_locator_handles_both_reference_wraps()
-> Result<(), Box<dyn std::error::Error>> {
    let macos =
        LocalRuleHeadingMetrics::collect(&PreviewCrop::load(KATANA_PREVIEW_CROP_MACOS_REFERENCE)?)?;
    let linux_x64 = LocalRuleHeadingMetrics::collect(&PreviewCrop::load(
        KATANA_PREVIEW_CROP_LINUX_X64_REFERENCE,
    )?)?;
    assert_eq!((205, 241), (macos.rule.max_y, macos.heading.min_y));
    assert_eq!((178, 215), (linux_x64.rule.max_y, linux_x64.heading.min_y));
    Ok(())
}
#[test]
fn storybook_sample_diagrams_heading_preserves_emoji_span_contract()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = PreviewCrop::render_score_scene("katana/sample_diagrams.md", true)?;
    let heading = find_text_node(scene.tree.root(), "KatanA Rendering")
        .ok_or("sample diagrams heading text node must be present")?;

    assert!(
        heading
            .props()
            .text
            .spans
            .iter()
            .any(|span| span.text == "🧪" && span.style.emoji),
        "sample diagrams heading must preserve the leading emoji as an OS emoji span: label={:?} spans={:?}",
        heading.props().label,
        heading.props().text.spans
    );
    Ok(())
}
