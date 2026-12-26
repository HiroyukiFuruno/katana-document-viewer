use katana_document_viewer::{DiagramRenderEngine, DiagramRenderRequest, RenderedDiagram};
use katana_markdown_model::DiagramKind;

pub(super) struct StaticDiagramEngine;

impl DiagramRenderEngine for StaticDiagramEngine {
    fn render(&self, request: DiagramRenderRequest<'_>) -> Result<RenderedDiagram, String> {
        let kind = match request.kind {
            DiagramKind::Mermaid => "mermaid",
            DiagramKind::DrawIo => "drawio",
            DiagramKind::PlantUml => return Err("PlantUML is external-backend-required".into()),
        };
        Ok(RenderedDiagram {
            node_id: request.node_id.to_string(),
            kind: kind.to_string(),
            svg: format!(
                "<svg data-test=\"{}\"><text>Rendered diagram</text></svg>",
                request.node_id
            ),
        })
    }
}

pub(super) fn contract_markdown() -> String {
    [
        "# 契約",
        "",
        "**太字**",
        "",
        "[リンク](https://example.com)",
        "",
        "~~削除~~",
        "",
        "> [!WARNING]",
        "> 危険です。",
        "",
        "> 通常引用",
        "> 本文です。",
        "",
        "---",
        "",
        "用語",
        ": 説明",
        "",
        r#"<div align="left">左寄せHTML</div>"#,
        "",
        "<div>通常HTML</div>",
        "",
        "- [/] 進行中",
        "",
        "脚注参照[^note]",
        "",
        "[^note]: 脚注本文",
        "",
        "inline math: $a^2 + b^2 = c^2$",
        "",
        "```math",
        "a^2 + b^2 = c^2",
        "```",
        "",
        "```mermaid",
        "graph TD",
        "  A --> B",
        "```",
    ]
    .join("\n")
}
