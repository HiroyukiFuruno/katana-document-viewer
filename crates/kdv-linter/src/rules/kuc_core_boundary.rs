use crate::diagnostics::{KdvLintError, Violation};
use crate::span::SpanOps;
use crate::workspace::WorkspaceModel;
use std::path::Path;
use syn::spanned::Spanned;
use syn::visit::Visit;

pub struct KucCoreBoundaryRule;

impl KucCoreBoundaryRule {
    pub fn check(workspace: &WorkspaceModel) -> Result<Vec<Violation>, KdvLintError> {
        let mut violations = Vec::new();
        let viewer = workspace.root().join("crates/katana-document-viewer/src");
        let sources = workspace
            .rust_files()
            .iter()
            .filter(|file| file.is_under(&viewer));
        for file in sources.chain(workspace.storybook_files()) {
            SourceImportChecker {
                path: file.path(),
                violations: &mut violations,
            }
            .visit_file(file.syntax());
        }
        Ok(violations)
    }
}

struct SourceImportChecker<'a> {
    path: &'a Path,
    violations: &'a mut Vec<Violation>,
}

impl SourceImportChecker<'_> {
    fn check_path(&mut self, path: &str, span: proc_macro2::Span) {
        if !path.split(['/', '\\']).any(is_kuc_component) {
            return;
        }
        let location = SpanOps::start(span);
        self.violations.push(Violation::new(
            self.path.to_path_buf(),
            location.line,
            location.column,
            "kuc-source-boundary",
            "Use the public katana-ui-core API instead of including KUC sources.".to_owned(),
        ));
    }
}

fn is_kuc_component(component: &str) -> bool {
    matches!(
        component,
        "katana-ui-core" | "katana_ui_core" | "katana-ui-core-storybook"
    ) || component
        .strip_prefix("katana-ui-core-")
        .is_some_and(|suffix| suffix.starts_with(|c: char| c.is_ascii_digit()))
}

impl<'ast> Visit<'ast> for SourceImportChecker<'_> {
    fn visit_attribute(&mut self, attr: &'ast syn::Attribute) {
        if attr.path().is_ident("path")
            && let syn::Meta::NameValue(pair) = &attr.meta
            && let syn::Expr::Lit(expr) = &pair.value
            && let syn::Lit::Str(path) = &expr.lit
        {
            self.check_path(&path.value(), attr.span());
        }
        syn::visit::visit_attribute(self, attr);
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        if let Some(segment) = node.path.segments.last()
            && matches!(
                segment.ident.to_string().as_str(),
                "include" | "include_str" | "include_bytes"
            )
        {
            self.check_path(&literal_parts(node.tokens.clone()), node.span());
        }
        syn::visit::visit_macro(self, node);
    }
}

// concat! と env! で組み立てる複数行のパスも文字列部分をつないで検査する。
fn literal_parts(tokens: proc_macro2::TokenStream) -> String {
    let mut result = String::new();
    for token in tokens {
        match token {
            proc_macro2::TokenTree::Group(group) => result.push_str(&literal_parts(group.stream())),
            proc_macro2::TokenTree::Literal(lit) => {
                if let Ok(path) = syn::parse_str::<syn::LitStr>(&lit.to_string()) {
                    result.push_str(&path.value());
                }
            }
            _ => {}
        }
    }
    result
}

#[cfg(test)]
#[path = "kuc_core_boundary_tests.rs"]
mod tests;
