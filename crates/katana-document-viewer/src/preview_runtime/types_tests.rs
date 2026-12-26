use super::PreviewOutputFactory;
use super::types::{
    MarkdownSource, PreviewConfig, PreviewError, PreviewOutput, PreviewSurfaceImage, PreviewTheme,
};
use crate::{ViewerMode, ViewerViewport};
use katana_markdown_model::{CodeBlockRole, DiagramKind, KmmNode, KmmNodeKind};

const CONTENT_HEIGHT: f32 = 120.0;
const SURFACE_WIDTH: u32 = 100;
const SURFACE_HEIGHT: u32 = 200;
const VIEWPORT_WIDTH: f32 = 50.0;
const VIEWPORT_HEIGHT: f32 = 25.0;
const EXPECTED_RECONFIGURED_HEIGHT: f32 = 125.0;

#[path = "types_tests_cases.rs"]
mod cases;
#[path = "types_tests_support.rs"]
mod support;
use support::{output_for, raw_spans};
