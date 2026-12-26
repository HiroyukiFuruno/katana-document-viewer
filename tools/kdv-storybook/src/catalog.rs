use std::path::{Path, PathBuf};

const CURATED_FIXTURES: &[&str] = &[
    "katana/sample.md",
    "katana/sample_basic.md",
    "katana/sample_html.md",
    "katana/sample_diagrams.md",
    "katana/sample_mermaid.md",
    "katana/sample.ja.md",
    "katana/drawio/basic/03-basic-flow.drawio",
    "katana/drawio/basic/05-edge-variants.drawio",
    "katana/drawio/basic/06-multi-page.drawio",
    "katana/drawio/basic/07-html-labels-and-entities.drawio",
    "katana/drawio/basic/11-japanese-labels.drawio",
    "direct/html-alignment.html",
    "direct/html-margin-left.html",
    "direct/sample.drawio",
    "direct/sample.mmd",
    "direct/sample.puml",
    "direct/kdv-icon.png",
];

#[derive(Debug)]
pub(crate) struct FixtureIoError {
    operation: &'static str,
    path: PathBuf,
    source: std::io::Error,
}

impl FixtureIoError {
    pub(crate) fn new(operation: &'static str, path: &Path, source: std::io::Error) -> Self {
        Self {
            operation,
            path: path.to_owned(),
            source,
        }
    }
}

impl std::fmt::Display for FixtureIoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "fixture {} {}: {}",
            self.operation,
            self.path.display(),
            self.source
        )
    }
}

impl std::error::Error for FixtureIoError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorybookFixture {
    pub label: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureCatalog {
    pub fixtures: Vec<StorybookFixture>,
}

impl FixtureCatalog {
    pub fn load(root: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let mut fixtures = Vec::new();
        collect_curated_fixture_paths(root, &mut fixtures)?;
        if fixtures.is_empty() {
            return Err(format!("storybook fixture is empty: {}", root.display()).into());
        }
        Ok(Self { fixtures })
    }
}

fn collect_curated_fixture_paths(
    root: &Path,
    fixtures: &mut Vec<StorybookFixture>,
) -> Result<(), Box<dyn std::error::Error>> {
    for label in CURATED_FIXTURES {
        let path = root.join(label);
        if !path.exists() {
            return Err(format!("missing storybook curated fixture: {}", path.display()).into());
        }
        if !is_supported_fixture(&path) {
            return Err(
                format!("unsupported storybook curated fixture: {}", path.display()).into(),
            );
        }
        fixtures.push(StorybookFixture {
            label: (*label).to_string(),
            path,
        });
    }
    Ok(())
}

fn is_supported_fixture(path: &Path) -> bool {
    let Some(extension) = path.extension().and_then(std::ffi::OsStr::to_str) else {
        return false;
    };
    matches!(
        extension.to_ascii_lowercase().as_str(),
        "bmp"
            | "drawio"
            | "drowio"
            | "gif"
            | "htm"
            | "html"
            | "jpeg"
            | "jpg"
            | "markdown"
            | "md"
            | "mermaid"
            | "mmd"
            | "plantuml"
            | "png"
            | "puml"
            | "svg"
            | "txt"
            | "webp"
    )
}

#[cfg(test)]
#[path = "catalog_tests.rs"]
mod tests;
