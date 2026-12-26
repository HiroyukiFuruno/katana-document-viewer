use std::path::PathBuf;

const DEFAULT_WIDTH: usize = 1280;
const DEFAULT_HEIGHT: usize = 900;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorybookArgs {
    pub fixture_root: PathBuf,
    pub width: usize,
    pub height: usize,
    pub frames: usize,
    pub interactive: bool,
    pub clipboard_smoke: bool,
    pub clipboard_keyboard_smoke: bool,
    pub clipboard_drag_smoke: bool,
    pub selection_screenshot_smoke: bool,
    pub window_selection_screenshot_smoke: bool,
    pub window_hover_screenshot_smoke: bool,
    pub window_footnote_screenshot_smoke: bool,
    pub window_table_screenshot_smoke: bool,
    pub window_code_copy_screenshot_smoke: bool,
    pub slideshow_screenshot_smoke: bool,
    pub window_slideshow_screenshot_smoke: bool,
    pub window_sidebar_screenshot_smoke: bool,
    pub window_diagram_screenshot_smoke: bool,
    pub print_live_dark_toggle_point: bool,
    pub live_acceptance_artifact: bool,
    pub window_smoke_fixture: String,
    pub diagram_smoke_fixture: String,
    pub screenshot_output: PathBuf,
    pub light_screenshot_output: PathBuf,
}

impl StorybookArgs {
    pub fn parse<I>(args: I) -> Result<Self, String>
    where
        I: IntoIterator<Item = String>,
    {
        let mut parsed = Self::default();
        let mut iter = args.into_iter();
        while let Some(arg) = iter.next() {
            parsed.apply_arg(arg, &mut iter)?;
        }
        Ok(parsed)
    }

    fn apply_arg<I>(&mut self, arg: String, iter: &mut I) -> Result<(), String>
    where
        I: Iterator<Item = String>,
    {
        match arg.as_str() {
            "--interactive" => {
                self.interactive = true;
                self.frames = 0;
            }
            "--clipboard-smoke" => self.clipboard_smoke = true,
            "--clipboard-keyboard-smoke" => self.clipboard_keyboard_smoke = true,
            "--clipboard-drag-smoke" => self.clipboard_drag_smoke = true,
            "--selection-screenshot-smoke" => self.selection_screenshot_smoke = true,
            "--window-selection-screenshot-smoke" => self.window_selection_screenshot_smoke = true,
            "--window-hover-screenshot-smoke" => self.window_hover_screenshot_smoke = true,
            "--window-footnote-screenshot-smoke" => self.window_footnote_screenshot_smoke = true,
            "--window-table-screenshot-smoke" => self.window_table_screenshot_smoke = true,
            "--window-code-copy-screenshot-smoke" => self.window_code_copy_screenshot_smoke = true,
            "--slideshow-screenshot-smoke" => self.slideshow_screenshot_smoke = true,
            "--window-slideshow-screenshot-smoke" => self.window_slideshow_screenshot_smoke = true,
            "--window-sidebar-screenshot-smoke" => self.window_sidebar_screenshot_smoke = true,
            "--window-diagram-screenshot-smoke" => self.window_diagram_screenshot_smoke = true,
            "--print-live-dark-toggle-point" => self.print_live_dark_toggle_point = true,
            "--live-acceptance-artifact" => self.live_acceptance_artifact = true,
            "--window-smoke-fixture" => {
                self.window_smoke_fixture = next_value(iter, "--window-smoke-fixture")?
            }
            "--diagram-smoke-fixture" => {
                self.diagram_smoke_fixture = next_value(iter, "--diagram-smoke-fixture")?
            }
            "--screenshot-output" => {
                self.screenshot_output = PathBuf::from(next_value(iter, "--screenshot-output")?)
            }
            "--light-screenshot-output" => {
                self.light_screenshot_output =
                    PathBuf::from(next_value(iter, "--light-screenshot-output")?)
            }
            "--smoke" => self.interactive = false,
            "--frames" => self.frames = parse_usize(next_value(iter, "--frames")?, "--frames")?,
            "--width" => self.width = parse_usize(next_value(iter, "--width")?, "--width")?,
            "--height" => self.height = parse_usize(next_value(iter, "--height")?, "--height")?,
            "--fixture-root" => {
                self.fixture_root = PathBuf::from(next_value(iter, "--fixture-root")?)
            }
            value => return Err(format!("unknown storybook argument: {value}")),
        }
        Ok(())
    }
}

impl Default for StorybookArgs {
    fn default() -> Self {
        Self {
            fixture_root: PathBuf::from("assets/fixtures"),
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            frames: 1,
            interactive: false,
            clipboard_smoke: false,
            clipboard_keyboard_smoke: false,
            clipboard_drag_smoke: false,
            selection_screenshot_smoke: false,
            window_selection_screenshot_smoke: false,
            window_hover_screenshot_smoke: false,
            window_footnote_screenshot_smoke: false,
            window_table_screenshot_smoke: false,
            window_code_copy_screenshot_smoke: false,
            slideshow_screenshot_smoke: false,
            window_slideshow_screenshot_smoke: false,
            window_sidebar_screenshot_smoke: false,
            window_diagram_screenshot_smoke: false,
            print_live_dark_toggle_point: false,
            live_acceptance_artifact: false,
            window_smoke_fixture: "katana/sample.md".to_string(),
            diagram_smoke_fixture: "katana/sample_diagrams.md".to_string(),
            screenshot_output: PathBuf::from("target/kdv-storybook-selection-smoke.png"),
            light_screenshot_output: PathBuf::from("target/kdv-storybook-live-light-toggle.png"),
        }
    }
}

fn next_value<I>(iter: &mut I, name: &str) -> Result<String, String>
where
    I: Iterator<Item = String>,
{
    iter.next()
        .ok_or_else(|| format!("missing value for storybook argument: {name}"))
}

fn parse_usize(value: String, name: &str) -> Result<usize, String> {
    value
        .parse::<usize>()
        .map_err(|error| format!("invalid {name} value `{value}`: {error}"))
}

#[cfg(test)]
#[path = "args_tests.rs"]
mod tests;
