use super::{
    content_bands, content_bands_by, dark_content_bands, is_badge_foreground_pixel,
    link_blue_bounds, wide_horizontal_band,
};

pub(super) fn stable_table_header_fill_starts(rows: impl Iterator<Item = bool>) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut run_start = None;
    let mut last_end = None;
    for (y, occupied) in rows.chain(std::iter::once(false)).enumerate() {
        if occupied {
            run_start.get_or_insert(y);
            continue;
        }
        let Some(start) = run_start.take().filter(|start| y - start >= 3) else {
            continue;
        };
        if last_end.is_none_or(|end| start - end > 4) {
            starts.push(start);
        }
        last_end = Some(y - 1);
    }
    starts
}
pub(super) fn linux_reference_table_gap() -> Result<f32, Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(
        "assets/reference/katana/preview_crops/table-positions-linux-scale1.png",
    )?;
    let rows = reference.rgba.chunks(reference.width * 4).map(|row| {
        row.as_chunks::<4>()
            .0
            .iter()
            .filter(|pixel| pixel[..3] == [32, 45, 57])
            .count()
            > 100
    });
    let starts = stable_table_header_fill_starts(rows);
    if starts.len() < 3 {
        return Err(format!("Linux reference table headers missing: {starts:?}").into());
    }
    Ok((starts[2] - starts[0]) as f32)
}
pub(super) struct PreviewCrop {
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) rgba: Vec<u8>,
}
pub(super) struct PreviewCropRender {
    pub(super) crop: PreviewCrop,
    pub(super) rendered_logical_width: usize,
    pub(super) rendered_logical_height: usize,
    pub(super) rendered_physical_width: usize,
    pub(super) rendered_physical_height: usize,
    pub(super) crop_physical_width: usize,
    pub(super) crop_physical_height: usize,
}
#[derive(Debug)]
pub(super) struct LocalTextMetrics {
    pub(super) title_width: usize,
    pub(super) title_height: usize,
    pub(super) title_min_y: usize,
    pub(super) body_first_width: usize,
    pub(super) body_first_height: usize,
    pub(super) body_first_min_y: usize,
    pub(super) body_second_min_y: usize,
    pub(super) body_second_max_y: usize,
    pub(super) link_blue_count: usize,
    pub(super) link_blue_width: usize,
}
impl LocalTextMetrics {
    pub(super) fn title_to_body_gap(&self) -> usize {
        self.body_first_min_y.saturating_sub(self.title_min_y)
    }
}
#[derive(Debug)]
pub(super) struct LocalBadgeMetrics {
    pub(super) rows: Vec<ContentBand>,
}
#[derive(Debug)]
pub(super) struct LocalRuleHeadingMetrics {
    pub(super) rule: ContentBand,
    pub(super) heading: ContentBand,
}
pub(super) fn within_percent(
    candidate: usize,
    reference: usize,
    min_percent: usize,
    max_percent: usize,
) -> bool {
    let lower = reference.saturating_mul(min_percent) / 100;
    let upper = reference.saturating_mul(max_percent).div_ceil(100);
    candidate >= lower && candidate <= upper
}
impl LocalBadgeMetrics {
    pub(super) fn collect(crop: &PreviewCrop) -> Result<Self, Box<dyn std::error::Error>> {
        // WHY: 塗りつぶされた badge と、同じ幅の見出し文字を区別する。
        let rows = content_bands_by(crop, is_badge_foreground_pixel)
            .into_iter()
            .filter(|band| {
                band.min_y >= 700
                    && band.max_y <= 1_450
                    && band.height() >= 18
                    && band.width() >= band.height()
                    && band.width() <= 360
                    && band.min_x >= 400
                    && band.max_x <= 860
                    && band.pixels * 4 >= band.width() * band.height() * 3
            })
            .collect::<Vec<_>>();
        if rows.len() < 2 {
            return Err(format!("expected at least two badge rows: {rows:?}").into());
        }
        Ok(Self { rows })
    }
}
impl LocalRuleHeadingMetrics {
    pub(super) fn collect(crop: &PreviewCrop) -> Result<Self, Box<dyn std::error::Error>> {
        let rule = wide_horizontal_band(crop, 170..220, crop.width * 3 / 4)
            .ok_or("expected top horizontal rule band")?;
        let heading = content_bands(crop)
            .into_iter()
            .find(|band| band.min_y > rule.max_y)
            .filter(|band| {
                band.min_y - rule.max_y <= 95 && band.width() >= 600 && band.height() >= 12
            })
            .ok_or("expected heading after top horizontal rule")?;
        Ok(Self { rule, heading })
    }
}
pub(super) fn sample_badge_targets(
    scene: &crate::preview::PreviewScene,
) -> Vec<&katana_document_viewer::ViewerTarget> {
    scene
        .targets
        .iter()
        .filter(|target| target.source.raw.text.contains("img.shields.io/badge"))
        .collect()
}
impl LocalTextMetrics {
    pub(super) fn collect(crop: &PreviewCrop) -> Result<Self, Box<dyn std::error::Error>> {
        let bands = content_bands(crop);
        Self::from_bands(crop, bands)
    }

    pub(super) fn collect_dark(crop: &PreviewCrop) -> Result<Self, Box<dyn std::error::Error>> {
        let bands = dark_content_bands(crop);
        Self::from_bands(crop, bands)
    }

    pub(super) fn from_bands(
        crop: &PreviewCrop,
        bands: Vec<ContentBand>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let [title, body_first, body_second, ..] = bands.as_slice() else {
            return Err(format!("expected title and wrapped body bands: {bands:?}").into());
        };
        if !(title.max_y < body_first.min_y && body_first.max_y < body_second.min_y) {
            return Err(format!(
                "expected title and wrapped body bands in vertical order: {bands:?}"
            )
            .into());
        }
        let link_blue = link_blue_bounds(crop)
            .ok_or_else(|| format!("expected language link blue pixels: {bands:?}"))?;
        Ok(Self {
            title_width: title.width(),
            title_height: title.height(),
            title_min_y: title.min_y,
            body_first_width: body_first.width(),
            body_first_height: body_first.height(),
            body_first_min_y: body_first.min_y,
            body_second_min_y: body_second.min_y,
            body_second_max_y: body_second.max_y,
            link_blue_count: link_blue.count,
            link_blue_width: link_blue.width(),
        })
    }
}
#[derive(Clone, Copy, Debug)]
pub(super) struct ContentBand {
    pub(super) min_x: usize,
    pub(super) max_x: usize,
    pub(super) min_y: usize,
    pub(super) max_y: usize,
    pub(super) pixels: usize,
}
