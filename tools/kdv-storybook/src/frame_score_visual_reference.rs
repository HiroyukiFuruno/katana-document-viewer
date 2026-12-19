use super::support::workspace_root;

const CONTRAST_SAMPLE_HEIGHT: u32 = 900;
const MIN_REFERENCE_LUMA_STDDEV: f64 = 0.08;

pub(crate) struct ReferenceSurface {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) rgba: Vec<u8>,
}

impl ReferenceSurface {
    pub(super) fn load(relative_path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let path = workspace_root()?.join(relative_path);
        let image = image::open(path)?.to_rgba8();
        Ok(Self {
            width: image.width(),
            height: image.height(),
            rgba: image.into_raw(),
        })
    }

    pub(super) fn assert_readable_foreground(&self) {
        let sample_height = self.height.min(CONTRAST_SAMPLE_HEIGHT);
        let stats = LumaStats::from_top_rows(&self.rgba, self.width, sample_height);
        assert!(
            stats.stddev >= MIN_REFERENCE_LUMA_STDDEV,
            "KatanA reference screenshot foreground contrast is too low: luma_stddev={:.4} min={MIN_REFERENCE_LUMA_STDDEV}; reference={}x{}",
            stats.stddev,
            self.width,
            self.height
        );
    }
}

struct LumaStats {
    stddev: f64,
}

impl LumaStats {
    fn from_top_rows(rgba: &[u8], width: u32, height: u32) -> Self {
        let pixel_count = width as usize * height as usize;
        let mut values = Vec::with_capacity(pixel_count);
        for pixel in rgba.as_chunks::<4>().0.iter().take(pixel_count) {
            values.push(Self::luma(pixel));
        }
        let mean = values.iter().sum::<f64>() / values.len().max(1) as f64;
        let variance = values
            .iter()
            .map(|value| {
                let delta = value - mean;
                delta * delta
            })
            .sum::<f64>()
            / values.len().max(1) as f64;
        Self {
            stddev: variance.sqrt(),
        }
    }

    fn luma(pixel: &[u8]) -> f64 {
        let red = pixel[0] as f64 / 255.0;
        let green = pixel[1] as f64 / 255.0;
        let blue = pixel[2] as f64 / 255.0;
        red * 0.2126 + green * 0.7152 + blue * 0.0722
    }
}
