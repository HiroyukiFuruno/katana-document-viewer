use super::*;

#[test]
fn text_roles_cover_html_and_blockquote_cases() {
    assert_eq!(
        "html-accordion-preview",
        KucNodeLabels::text_role(&ViewerNodeKind::Html {
            role: ViewerHtmlRole::Accordion,
        })
    );
    assert_eq!("list", KucNodeLabels::text_role(&ViewerNodeKind::List));
    assert_eq!(
        "blockquote",
        KucNodeLabels::text_role(&ViewerNodeKind::BlockQuote)
    );
    assert_eq!(
        "paragraph",
        KucNodeLabels::text_role(&ViewerNodeKind::Paragraph),
        "interactive paragraphs must use KatanA's unadjusted compact wrap role"
    );
}

#[test]
fn heading_text_roles_keep_level_specific_metrics() {
    assert_eq!(
        "heading",
        KucNodeLabels::text_role(&ViewerNodeKind::Heading { level: 1 })
    );
    assert_eq!(
        "heading-2",
        KucNodeLabels::text_role(&ViewerNodeKind::Heading { level: 2 })
    );
    assert_eq!(
        "heading-3",
        KucNodeLabels::text_role(&ViewerNodeKind::Heading { level: 3 })
    );
    assert_eq!(
        "heading-4",
        KucNodeLabels::text_role(&ViewerNodeKind::Heading { level: 4 })
    );
    assert_eq!(
        "heading-5",
        KucNodeLabels::text_role(&ViewerNodeKind::Heading { level: 5 })
    );
    assert_eq!(
        "heading-6",
        KucNodeLabels::text_role(&ViewerNodeKind::Heading { level: 6 })
    );
}

#[test]
fn export_surface_html_centered_h1_uses_body_alignment_role() {
    assert_eq!(
        "html-centered",
        KucNodeLabels::export_surface_text_role(&ViewerNodeKind::Html {
            role: ViewerHtmlRole::Heading {
                level: 1,
                alignment: katana_document_viewer::ViewerHtmlAlignment::Center,
            },
        })
    );
}

#[test]
fn export_surface_body_uses_export_font_role() {
    assert_eq!(
        "document-export-body",
        KucNodeLabels::export_surface_font_role(&ViewerNodeKind::Paragraph)
    );
    assert_eq!(
        "body",
        KucNodeLabels::export_surface_text_role(&ViewerNodeKind::Paragraph),
        "the preview-only paragraph role must not alter the export contract"
    );
}

#[test]
fn export_surface_markdown_heading_uses_export_metric_role() {
    assert_eq!(
        "heading-3-export",
        KucNodeLabels::export_surface_text_role(&ViewerNodeKind::Heading { level: 3 })
    );
}

#[test]
fn table_uses_body_font_role_for_export_surface_parity() {
    assert_eq!(
        "document-body",
        KucNodeLabels::font_role(&ViewerNodeKind::Table)
    );
    assert_eq!(
        "document-code",
        KucNodeLabels::font_role(&ViewerNodeKind::Code {
            language: Some("rust".to_string()),
        })
    );
}
