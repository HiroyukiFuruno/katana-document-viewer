use super::{LocalDiagramBbox, LocalDiagramMetrics, PreviewCrop};

impl LocalDiagramBbox {
    pub(super) fn collect(
        crop: &PreviewCrop,
        y_range: std::ops::Range<usize>,
        min_x_limit: usize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::collect_impl(crop, y_range, min_x_limit, 1)
    }

    pub(super) fn collect_with_min_row_pixels(
        crop: &PreviewCrop,
        y_range: std::ops::Range<usize>,
        min_x_limit: usize,
        min_row_pixels: usize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        Self::collect_impl(crop, y_range, min_x_limit, min_row_pixels)
    }

    pub(super) fn collect_impl(
        crop: &PreviewCrop,
        y_range: std::ops::Range<usize>,
        min_x_limit: usize,
        min_row_pixels: usize,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut min_x = usize::MAX;
        let mut min_y = usize::MAX;
        let mut max_x = 0usize;
        let mut max_y = 0usize;
        let mut pixels = 0usize;
        for y in y_range {
            let mut row_pixels = 0usize;
            let mut row_min_x = usize::MAX;
            let mut row_max_x = 0usize;
            for x in min_x_limit..crop.width {
                // WHY: 暗色の図形塗りは輝度45前後で、背景30から分離できる。
                if crop.brightness(x, y) <= 40 {
                    continue;
                }
                row_pixels += 1;
                row_min_x = row_min_x.min(x);
                row_max_x = row_max_x.max(x);
            }
            if row_pixels < min_row_pixels {
                continue;
            }
            pixels += row_pixels;
            min_x = min_x.min(row_min_x);
            min_y = min_y.min(y);
            max_x = max_x.max(row_max_x);
            max_y = max_y.max(y);
        }
        if pixels == 0 {
            return Err("expected diagram pixels in bbox window".into());
        }
        Ok(Self {
            min_x,
            max_x,
            min_y,
            max_y,
            width: max_x - min_x + 1,
            height: max_y - min_y + 1,
        })
    }

    pub(super) fn center_x_twice(&self) -> usize {
        self.min_x + self.max_x
    }
}
impl LocalDiagramMetrics {
    pub(super) fn collect(crop: &PreviewCrop) -> Result<Self, Box<dyn std::error::Error>> {
        let scan_top = crop.height / 3;
        let mut foreground_pixels = 0usize;
        let mut edge_pixels = 0usize;
        let mut mid_tone_pixels = 0usize;
        let mut min_x = usize::MAX;
        let mut min_y = usize::MAX;
        let mut max_x = 0usize;
        let mut max_y = 0usize;

        for y in scan_top..crop.height {
            for x in 0..crop.width {
                let brightness = crop.brightness(x, y);
                if brightness <= 70 {
                    continue;
                }
                foreground_pixels += 1;
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
                if (85..=190).contains(&brightness) {
                    mid_tone_pixels += 1;
                }
                let horizontal_edge =
                    x + 1 < crop.width && brightness.abs_diff(crop.brightness(x + 1, y)) >= 24;
                let vertical_edge =
                    y + 1 < crop.height && brightness.abs_diff(crop.brightness(x, y + 1)) >= 24;
                if horizontal_edge || vertical_edge {
                    edge_pixels += 1;
                }
            }
        }

        if foreground_pixels == 0 {
            return Err("expected diagram foreground pixels in sample diagrams crop".into());
        }
        Ok(Self {
            foreground_pixels,
            edge_pixels,
            mid_tone_pixels,
            bbox_width: max_x - min_x + 1,
            bbox_height: max_y - min_y + 1,
        })
    }
}
