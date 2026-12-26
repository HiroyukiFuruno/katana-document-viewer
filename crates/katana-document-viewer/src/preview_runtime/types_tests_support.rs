use super::*;

pub(super) fn output_for(content: &str) -> Result<PreviewOutput, PreviewError> {
    PreviewOutputFactory::from_source(
        &MarkdownSource {
            content: content.to_string(),
            document_id: Some("document.md".to_string()),
        },
        &PreviewConfig::default(),
        CONTENT_HEIGHT,
    )
}

pub(super) fn raw_spans(output: &PreviewOutput) -> Vec<&str> {
    let mut raws = Vec::new();
    for node in &output.input.snapshot.document.nodes {
        collect_raw_spans(node, &mut raws);
    }
    raws
}

fn collect_raw_spans<'a>(node: &'a KmmNode, raws: &mut Vec<&'a str>) {
    raws.push(&node.source.raw.text);
    for child in &node.children {
        collect_raw_spans(child, raws);
    }
}
