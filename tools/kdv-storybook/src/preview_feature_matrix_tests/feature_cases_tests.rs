use super::*;

pub(super) fn feature_cases() -> Vec<FeatureCase> {
    vec![
        FeatureCase {
            fixture: "katana/sample_basic.md",
            roles: &[
                "heading",
                "code",
                "table",
                "alert",
                "blockquote",
                "footnote",
                "list-marker",
                "list-item",
            ],
            styles: &[],
            kinds: &[],
            host_actions: &[],
            internal_diagram_actions: &[],
            minimum_indented_list_nodes: 1,
            minimum_loaded_assets: 0,
            minimum_image_surfaces: 0,
        },
        FeatureCase {
            fixture: "katana/sample_diagrams.md",
            roles: &[],
            styles: &[],
            kinds: &[UiNodeKind::ImageSurface],
            host_actions: &["fullscreen"],
            internal_diagram_actions: &["pan-up", "reset-view"],
            minimum_indented_list_nodes: 0,
            minimum_loaded_assets: 3,
            minimum_image_surfaces: 3,
        },
        FeatureCase {
            fixture: "direct/html-alignment.html",
            roles: &[
                "html-centered-preview",
                "html-right-preview",
                "html-left-preview",
                "table",
            ],
            styles: &[],
            kinds: &[UiNodeKind::Accordion],
            host_actions: &[],
            internal_diagram_actions: &[],
            minimum_indented_list_nodes: 0,
            minimum_loaded_assets: 0,
            minimum_image_surfaces: 0,
        },
        FeatureCase {
            fixture: "direct/sample.md",
            roles: &["heading", "list-marker", "list-item"],
            styles: &[],
            kinds: &[UiNodeKind::ImageSurface],
            host_actions: &["fullscreen"],
            internal_diagram_actions: &["pan-up", "reset-view"],
            minimum_indented_list_nodes: 0,
            minimum_loaded_assets: 1,
            minimum_image_surfaces: 1,
        },
        direct_image_case("direct/kdv-icon.bmp"),
        direct_image_case("direct/kdv-icon.gif"),
        direct_image_case("direct/kdv-icon.jpeg"),
        direct_image_case("direct/kdv-icon.jpg"),
        direct_image_case("direct/kdv-icon.png"),
        direct_image_case("direct/kdv-icon.svg"),
        direct_image_case("direct/kdv-icon.webp"),
    ]
}

pub(super) fn direct_image_case(fixture: &'static str) -> FeatureCase {
    FeatureCase {
        fixture,
        roles: &[],
        styles: &[],
        kinds: &[UiNodeKind::ImageSurface],
        host_actions: &[],
        internal_diagram_actions: &[],
        minimum_indented_list_nodes: 0,
        minimum_loaded_assets: 1,
        minimum_image_surfaces: 1,
    }
}
