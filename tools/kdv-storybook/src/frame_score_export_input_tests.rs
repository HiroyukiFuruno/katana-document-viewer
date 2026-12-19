use super::ExportScoreInputNormalizer;

#[test]
fn normalize_converts_tilde_fence_to_backtick_fence() {
    let source = "before\n~~~mermaid\ngraph TD; A-->B\n~~~\nafter\n";
    assert_eq!(
        ExportScoreInputNormalizer::normalize(source),
        "before\n```mermaid\ngraph TD; A-->B\n```\nafter\n"
    );
}

#[test]
fn normalize_keeps_nested_tilde_fence_inside_backtick_fence() {
    let source = "```markdown\n~~~mermaid\ngraph TD; A-->B\n~~~\n```\n";
    assert_eq!(ExportScoreInputNormalizer::normalize(source), source);
}

#[test]
fn normalize_keeps_tilde_content_inside_outer_tilde_fence() {
    let source = "~~~~markdown\n~~~mermaid\ngraph TD; A-->B\n~~~\n~~~~\n";
    assert_eq!(
        ExportScoreInputNormalizer::normalize(source),
        "```markdown\n~~~mermaid\ngraph TD; A-->B\n~~~\n```\n"
    );
}

#[test]
fn normalize_expands_backtick_fence_when_content_needs_it() {
    let source = "~~~markdown\n```mermaid\ngraph TD; A-->B\n```\n~~~\n";
    assert_eq!(
        ExportScoreInputNormalizer::normalize(source),
        "````markdown\n```mermaid\ngraph TD; A-->B\n```\n````\n"
    );
}

#[test]
fn normalize_keeps_unclosed_fence_unchanged() {
    let source = "~~~markdown\n~~~mermaid\ngraph TD; A-->B\n";
    assert_eq!(ExportScoreInputNormalizer::normalize(source), source);
}

#[test]
fn export_input_keeps_backtick_code_and_next_list_item_nested() {
    let source =
        "- outer\n  - inner\n\n    ```rust\n    let x = 42;\n    ```\n\n  - continuation\n";
    assert_eq!(ExportScoreInputNormalizer::normalize(source), source);
}

#[test]
fn export_input_converts_nested_tilde_fences_without_dedenting() {
    let source = "1. first\n\n   ~~~rust\n   let x = 42;\n   ~~~\n\n2. next\n";
    let expected = "1. first\n\n   ```rust\n   let x = 42;\n   ```\n\n2. next\n";
    assert_eq!(ExportScoreInputNormalizer::normalize(source), expected);
}

#[test]
fn export_input_normalizes_crlf_like_katana_lines() {
    let source = "~~~mermaid\r\ngraph TD; A-->B\r\n~~~\r\n";
    let expected = "```mermaid\ngraph TD; A-->B\n```\n";
    assert_eq!(ExportScoreInputNormalizer::normalize(source), expected);
}

#[test]
fn export_input_keeps_bare_cr_as_unparsed_input() {
    let source = "~~~mermaid\rgraph TD; A-->B\r~~~\r";
    assert_eq!(ExportScoreInputNormalizer::normalize(source), source);
}

#[test]
fn export_input_keeps_empty_mermaid_fence_as_mermaid() {
    let source = "~~~mermaid\n\n~~~\n";
    let expected = "```mermaid\n\n```\n";
    assert_eq!(ExportScoreInputNormalizer::normalize(source), expected);
}

#[test]
fn export_input_normalizes_unclosed_crlf_fence_to_lf() {
    let source = "~~~markdown\r\n~~~mermaid\r\ngraph TD; A-->B\r\n";
    let expected = "~~~markdown\n~~~mermaid\ngraph TD; A-->B\n";
    assert_eq!(ExportScoreInputNormalizer::normalize(source), expected);
}

#[test]
fn export_input_does_not_treat_symbol_suffix_as_close() {
    let source = "~~~mermaid\ngraph TD; A-->B\n~~~ # not a close\n";
    assert_eq!(ExportScoreInputNormalizer::normalize(source), source);
}

#[test]
fn export_input_keeps_mixed_marker_suffix_as_content() {
    let source = "~~~markdown\n~~~mermaid\ngraph TD; A-->B\n````\n~~~\n";
    let expected = "`````markdown\n~~~mermaid\ngraph TD; A-->B\n````\n`````\n";
    assert_eq!(ExportScoreInputNormalizer::normalize(source), expected);
}
