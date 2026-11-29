use super::{node_spans_from_centered_html, node_spans_from_html};

#[test]
fn centered_html_plain_text_does_not_insert_viewport_independent_line_breaks() {
    let spans = node_spans_from_centered_html(
        "<p align=\"center\">A fast, lightweight Markdown workspace for macOS — built with Rust and egui.</p>",
    );
    assert_eq!(1, spans.len());
    assert_eq!(
        "A fast, lightweight Markdown workspace for macOS — built with Rust and egui.",
        spans[0].text
    );
}

#[test]
fn centered_html_source_indentation_does_not_create_visible_lines() {
    let spans = node_spans_from_centered_html(
        "<p align=\"center\">\n  Hello <a href=\"#\">world</a>\n</p>",
    );
    let text = spans
        .iter()
        .map(|span| span.text.as_str())
        .collect::<String>();
    assert_eq!(
        "Hello world",
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    );
    assert!(!text.contains('\n'));
}

#[test]
fn html_explicit_break_and_preformatted_newline_remain_visible() {
    let spans = node_spans_from_html("<p>one<br>two</p>");
    assert_eq!(
        "one\ntwo",
        spans
            .iter()
            .map(|span| span.text.as_str())
            .collect::<String>()
    );
    let spans = node_spans_from_html("<pre>one\ntwo</pre>");
    assert_eq!(
        "one\ntwo",
        spans
            .iter()
            .map(|span| span.text.as_str())
            .collect::<String>()
    );
}
