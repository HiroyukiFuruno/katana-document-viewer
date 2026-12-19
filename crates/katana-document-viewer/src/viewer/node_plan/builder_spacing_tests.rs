pub(super) use super::ViewerNodePlanner;
pub(super) use super::test_support;
use super::test_support::node;

pub(super) fn heading_node() -> katana_markdown_model::KmmNode {
    node(
        katana_markdown_model::KmmNodeKind::Heading(katana_markdown_model::HeadingNode {
            level: 1,
            text: "Title".to_string(),
        }),
        "# Title",
        Vec::new(),
    )
}

pub(super) fn diagram_node() -> katana_markdown_model::KmmNode {
    node(
        katana_markdown_model::KmmNodeKind::CodeBlock(
            katana_markdown_model::CodeBlockRole::Diagram {
                kind: katana_markdown_model::DiagramKind::Mermaid,
            },
        ),
        "```mermaid\ngraph TD\nA-->B\n```",
        Vec::new(),
    )
}

#[path = "builder_spacing_tests_basic.rs"]
mod basic;
#[path = "builder_spacing_tests_html.rs"]
mod html;
#[path = "builder_spacing_tests_surface.rs"]
mod surface;
