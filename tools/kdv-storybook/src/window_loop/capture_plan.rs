pub(super) const CODE_COPY_FIXTURE_LABEL: &str = "katana/sample_basic.md";
pub(super) const CODE_COPY_ACTION_ID: &str = "copy-code";
pub(super) const DIAGRAM_FIXTURE_LABEL: &str = "katana/sample_diagrams.md";
pub(super) const DIAGRAM_SMOKE_DOCUMENT_HEIGHT: f32 = 20_000.0;
pub(super) const DIAGRAM_SMOKE_ACTIONS: &[DiagramSmokeAction] = &[
    DiagramSmokeAction {
        command: "zoom-in",
        stage: "zoom-in",
        requires_frame_diff: true,
    },
    DiagramSmokeAction {
        command: "pan-right",
        stage: "pan-right",
        requires_frame_diff: true,
    },
    DiagramSmokeAction {
        command: "pan-down",
        stage: "pan-down",
        requires_frame_diff: true,
    },
    DiagramSmokeAction {
        command: "reset-view",
        stage: "reset-view",
        requires_frame_diff: true,
    },
    DiagramSmokeAction {
        command: "pan-left",
        stage: "pan-left",
        requires_frame_diff: false,
    },
    DiagramSmokeAction {
        command: "pan-up",
        stage: "pan-up",
        requires_frame_diff: false,
    },
    DiagramSmokeAction {
        command: "zoom-out",
        stage: "zoom-out",
        requires_frame_diff: false,
    },
    DiagramSmokeAction {
        command: "trackpad-help",
        stage: "trackpad-help",
        requires_frame_diff: true,
    },
    DiagramSmokeAction {
        command: "fullscreen",
        stage: "fullscreen",
        requires_frame_diff: true,
    },
];

pub(super) struct DiagramSmokeAction {
    pub(super) command: &'static str,
    pub(super) stage: &'static str,
    pub(super) requires_frame_diff: bool,
}
