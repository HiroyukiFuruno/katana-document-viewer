use super::reference_parity::ReferenceRequirement;

pub(crate) const REFERENCE_REQUIREMENTS: &[ReferenceRequirement] = &[
    ReferenceRequirement::new("assets/reference/katana/html", "html"),
    ReferenceRequirement::new("assets/reference/katana/html", "png"),
    ReferenceRequirement::new("assets/reference/katana/pdf", "pdf"),
    ReferenceRequirement::new("assets/reference/katana/pdf", "png"),
    ReferenceRequirement::new("assets/reference/katana/export_png", "png"),
    ReferenceRequirement::new("assets/reference/katana/preview_crops", "png"),
    ReferenceRequirement::new("assets/reference/katana/screenshots", "png"),
];

pub(crate) const VISUAL_PARITY_REFERENCE_FILES: &[&str] = &[
    "assets/reference/katana/preview_crops/sample-top.png",
    "assets/reference/katana/preview_crops/sample-top-linux-x86_64.png",
    "assets/reference/katana/preview_crops/sample-top-yugothic.png",
    "assets/reference/katana/preview_crops/sample-diagrams-top.png",
    "assets/reference/katana/preview_crops/sample-diagrams-top-linux.png",
    "assets/reference/katana/preview_crops/sample-diagrams-tall.png",
    "assets/reference/katana/preview_crops/sample-diagrams-tall-linux.png",
    "assets/reference/katana/preview_crops/table-positions-linux-scale1.png",
    "assets/reference/katana/preview_crops/table-positions-yugothic.png",
    "assets/reference/katana/screenshots/direct-kdv-icon-svg.png",
    "assets/reference/katana/screenshots/drawio-basic-flow.png",
    "assets/reference/katana/screenshots/sample.png",
    "assets/reference/katana/screenshots/sample_html.png",
];

pub(crate) const VIEWER_EXPORT_PARITY_REFERENCE_FILES: &[&str] = &[
    "assets/reference/katana/html/sample.html",
    "assets/reference/katana/html/sample.png",
    "assets/reference/katana/html/sample_html.html",
    "assets/reference/katana/html/sample_html.png",
    "assets/reference/katana/pdf/sample.pdf",
    "assets/reference/katana/pdf/sample.png",
    "assets/reference/katana/pdf/sample_html.pdf",
    "assets/reference/katana/pdf/sample_html.png",
    "assets/reference/katana/export_png/sample.png",
    "assets/reference/katana/export_png/sample-linux-x86_64.png",
    "assets/reference/katana/preview_crops/sample-top.png",
    "assets/reference/katana/preview_crops/sample-top-linux-x86_64.png",
    "assets/reference/katana/preview_crops/sample-diagrams-top.png",
];
