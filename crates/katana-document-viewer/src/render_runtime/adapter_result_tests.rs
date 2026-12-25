use super::*;

#[test]
fn render_math_tex_result_converts_renderer_error_to_raw_diagnostic() {
    let error = RenderError::Runtime("runtime failed".to_string());
    let expected = format!("runtime-failed: {error}");
    let output = render_math_tex_result("source", "{source}", Err(error));

    assert_eq!(output.raw_payload(), "source");
    assert_eq!(output.diagnostic_message(), expected);
}
