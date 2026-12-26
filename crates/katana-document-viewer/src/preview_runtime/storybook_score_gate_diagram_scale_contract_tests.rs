use std::path::Path;
type TestResult = Result<(), Box<dyn std::error::Error>>;
use super::{
    assert_contains_all, diagram_source_bundle_helpers::assert_diagram_media_source_bundle,
    dod_source_tests::read_dod_source_bundle, rust_source_bundle::RustSourceBundle, workspace_root,
};

#[test]
fn storybook_score_gate_keeps_diagram_scale_and_scroll_flake_contract_sources()
-> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let document_viewer_root = root.join("tools/kdv-storybook/src/document_viewer");
    assert_dod_diagram_sources(&root)?;
    assert_registry_dependency(&root)?;
    assert_registry_lock(&root)?;
    assert_image_scale(&root)?;
    assert_retina_raster(&root)?;
    assert_media_height(&root)?;
    assert_asset_height(&root)?;
    assert_diagram_media_source_bundle(&root, &document_viewer_root)?;
    Ok(())
}

fn assert_dod_diagram_sources(root: &Path) -> TestResult {
    let release_dod_script = read_dod_source_bundle(root)?;
    assert_contains_all(
        "release DoD diagram scale source integrity",
        &release_dod_script,
        &[
            "tools/kdv-storybook/src/window/scroll_lazy_scene_tests.rs",
            "node_factory_media_impl.rs",
            "node_factory_media_impl_tests.rs",
            "node_factory_media_fixture.rs",
            "builder_media_height.rs",
            "builder_media_asset_height.rs",
            "KUC_REGISTRY_SOURCE",
            "KUC_REGISTRY_VERSION",
            "def kuc_cargo_dependency_errors",
        ],
    );
    Ok(())
}

fn assert_registry_dependency(root: &Path) -> TestResult {
    let cargo_toml = std::fs::read_to_string(root.join("Cargo.toml"))?;
    let manifest: toml::Value = toml::from_str(&cargo_toml)?;
    let kuc = &manifest["workspace"]["dependencies"]["katana-ui-core"];
    assert!(
        kuc["version"]
            .as_str()
            .is_some_and(|version| version.starts_with('=')),
        "KUC Cargo dependency must use an exact version"
    );
    assert!(
        kuc["features"].as_array().is_some_and(|features| features
            .iter()
            .any(|feature| feature.as_str() == Some("raster-host"))),
        "KUC Cargo dependency must enable raster-host"
    );
    assert!(
        kuc.get("path").is_none() && kuc.get("git").is_none() && kuc.get("registry").is_none(),
        "KUC must come from the default registry"
    );
    assert!(
        !cargo_toml.contains("katana-ui-core-storybook"),
        "KDV Storybook must share the one registry-resolved KUC dependency"
    );
    Ok(())
}

fn assert_registry_lock(root: &Path) -> TestResult {
    let cargo_lock = std::fs::read_to_string(root.join("Cargo.lock"))?;
    assert_contains_all(
        "KUC Cargo dependency is pinned through Cargo.lock",
        &cargo_lock,
        &[
            "name = \"katana-ui-core\"",
            "source = \"registry+https://github.com/rust-lang/crates.io-index\"",
        ],
    );
    Ok(())
}

fn assert_image_scale(root: &Path) -> TestResult {
    let image_surface = std::fs::read_to_string(
        root.join("crates/katana-document-viewer/src/viewer/image_surface.rs"),
    )?;
    assert_contains_all(
        "KDV diagram keeps fixed KatanA display scale",
        &image_surface,
        &[
            "pub const VIEWER_DIAGRAM_DISPLAY_SCALE: f32 = 1.0",
            "pub const VIEWER_DIAGRAM_DISPLAY_MAX_WIDTH: u32 = 1264",
        ],
    );
    Ok(())
}

fn assert_retina_raster(root: &Path) -> TestResult {
    let image_surface_factory = RustSourceBundle::resolve(
        &root.join("crates/katana-document-viewer/src/viewer/image_surface_factory.rs"),
        root,
    )?
    .source;
    assert_contains_all(
        "KDV diagram fixed display scale keeps retina raster",
        &image_surface_factory,
        &[
            ".unwrap_or(Self::SVG_CONTENT_SCALE)",
            "fn fit_diagram_display_size",
            "fn diagram_display_scale",
            "fn diagram_display_max_width",
            "let preview_width = display_width * diagram_display_scale(display_width, max_width)",
            "let max_width = diagram_display_max_width(max_width) as f32",
            "crate::viewer::VIEWER_DIAGRAM_DISPLAY_SCALE",
        ],
    );
    Ok(())
}

fn assert_media_height(root: &Path) -> TestResult {
    let media_height = RustSourceBundle::resolve(
        &root.join("crates/katana-document-viewer/src/viewer/node_plan/builder_media_height.rs"),
        root,
    )?
    .source;
    assert_contains_all(
        "KDV diagram interactive layout uses viewer width",
        &media_height,
        &[
            "fn diagram_layout_width",
            "ViewerHeightMode::InteractivePreview",
            "context.content_width.max(1)",
            "interactive_diagram_height_uses_viewer_row_width_without_upscaling",
        ],
    );
    Ok(())
}

fn assert_asset_height(root: &Path) -> TestResult {
    let media_asset_height = RustSourceBundle::resolve(
        &root.join(
            "crates/katana-document-viewer/src/viewer/node_plan/builder_media_asset_height.rs",
        ),
        root,
    )?
    .source;
    assert_contains_all(
        "KDV diagram asset height uses viewer width",
        &media_asset_height,
        &[
            "fn diagram_max_width",
            "ViewerHeightMode::InteractivePreview => {",
            "content_width.min(VIEWER_DIAGRAM_DISPLAY_MAX_WIDTH)",
            "fn diagram_content_height",
            "ViewerImageSurfaceFactory::from_diagram_artifact",
            "interactive_diagram_height_uses_katana_reference_width_cap_for_large_viewports",
            "interactive_diagram_height_uses_viewer_width_for_wide_diagram",
        ],
    );
    Ok(())
}
