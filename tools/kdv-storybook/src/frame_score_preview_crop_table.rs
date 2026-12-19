use super::{ContentBand, PreviewCrop, is_non_background_pixel};

impl ContentBand {
    pub(super) fn new(y: usize) -> Self {
        Self {
            min_x: usize::MAX,
            max_x: 0,
            min_y: y,
            max_y: y,
            pixels: 0,
        }
    }

    pub(super) fn observe(&mut self, x: usize) {
        self.min_x = self.min_x.min(x);
        self.max_x = self.max_x.max(x);
        self.pixels += 1;
    }

    pub(super) fn valid(self) -> Option<Self> {
        (self.pixels >= 4 && self.pixels <= 900).then_some(self)
    }

    pub(super) fn merge(&mut self, other: Self) {
        self.min_x = self.min_x.min(other.min_x);
        self.max_x = self.max_x.max(other.max_x);
        self.min_y = self.min_y.min(other.min_y);
        self.max_y = self.max_y.max(other.max_y);
        self.pixels += other.pixels;
    }

    pub(super) fn height(self) -> usize {
        self.max_y - self.min_y + 1
    }

    pub(super) fn width(self) -> usize {
        self.max_x - self.min_x + 1
    }
}
pub(super) fn wide_horizontal_band(
    crop: &PreviewCrop,
    y_range: std::ops::Range<usize>,
    min_pixels: usize,
) -> Option<ContentBand> {
    let mut current: Option<ContentBand> = None;
    let mut bands = Vec::new();
    for y in y_range {
        let mut row = ContentBand::new(y);
        for x in 0..crop.width {
            if is_non_background_pixel(crop, x, y) {
                row.observe(x);
            }
        }
        if row.pixels < min_pixels {
            if let Some(band) = current.take() {
                bands.push(band);
            }
            continue;
        }
        match &mut current {
            Some(band) if row.min_y <= band.max_y + 1 => band.merge(row),
            Some(_) => {
                if let Some(band) = current.replace(row) {
                    bands.push(band);
                }
            }
            None => current = Some(row),
        }
    }
    if let Some(band) = current {
        bands.push(band);
    }
    bands.into_iter().max_by_key(|band| band.pixels)
}
#[derive(Clone, Copy, Debug)]
pub(super) struct BlueBounds {
    pub(super) min_x: usize,
    pub(super) max_x: usize,
    pub(super) count: usize,
}
impl BlueBounds {
    pub(super) fn width(self) -> usize {
        self.max_x - self.min_x + 1
    }
}
#[derive(Debug)]
pub(super) struct LocalDiagramMetrics {
    pub(super) foreground_pixels: usize,
    pub(super) edge_pixels: usize,
    pub(super) mid_tone_pixels: usize,
    pub(super) bbox_width: usize,
    pub(super) bbox_height: usize,
}
#[derive(Debug)]
pub(super) struct LocalDiagramBbox {
    pub(super) min_x: usize,
    pub(super) max_x: usize,
    pub(super) min_y: usize,
    pub(super) max_y: usize,
    pub(super) width: usize,
    pub(super) height: usize,
}
#[derive(Clone, Copy)]
pub(super) struct DiagramBboxWindow {
    pub(super) label: &'static str,
    pub(super) start_y: usize,
    pub(super) end_y: usize,
    pub(super) min_x_limit: usize,
}

impl DiagramBboxWindow {
    pub(super) fn new(
        label: &'static str,
        start_y: usize,
        end_y: usize,
        min_x_limit: usize,
    ) -> Self {
        Self {
            label,
            start_y,
            end_y,
            min_x_limit,
        }
    }
}
