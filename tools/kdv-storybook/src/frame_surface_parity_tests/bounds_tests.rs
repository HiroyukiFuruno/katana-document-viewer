use super::*;

impl SurfaceParitySupport {
    pub(super) fn content_bounds(
        rgba: &[u8],
        width: usize,
        height: usize,
    ) -> Option<ContentBounds> {
        let background = rgba.first_chunk::<RGBA_CHANNELS>().copied()?;
        let mut bounds = ContentBounds::empty();
        for y in 0..height {
            for x in 0..width {
                let offset = (y * width + x) * RGBA_CHANNELS;
                if Self::is_content(&rgba[offset..offset + RGBA_CHANNELS], &background) {
                    bounds.include(x, y);
                }
            }
        }
        bounds.into_option()
    }

    pub(super) fn is_content(pixel: &[u8], background: &[u8; RGBA_CHANNELS]) -> bool {
        pixel
            .iter()
            .zip(background.iter())
            .take(3)
            .map(|(left, right)| left.abs_diff(*right) as u16)
            .sum::<u16>()
            >= 30
    }

    pub(super) fn first_content_sample(
        rgba: &[u8],
        width: usize,
        height: usize,
    ) -> Option<ContentSample> {
        let background = rgba.first_chunk::<RGBA_CHANNELS>().copied()?;
        for y in 0..height {
            for x in 0..width {
                let offset = (y * width + x) * RGBA_CHANNELS;
                let pixel = &rgba[offset..offset + RGBA_CHANNELS];
                if Self::is_content(pixel, &background) {
                    return Some(ContentSample {
                        x,
                        y,
                        rgb: [pixel[0], pixel[1], pixel[2]],
                    });
                }
            }
        }
        None
    }

    pub(super) fn first_content_on_right_edge(
        rgba: &[u8],
        width: usize,
        height: usize,
    ) -> Option<ContentSample> {
        let background = rgba.first_chunk::<RGBA_CHANNELS>().copied()?;
        let x = width.checked_sub(1)?;
        for y in 0..height {
            let offset = (y * width + x) * RGBA_CHANNELS;
            let pixel = &rgba[offset..offset + RGBA_CHANNELS];
            if Self::is_content(pixel, &background) {
                return Some(ContentSample {
                    x,
                    y,
                    rgb: [pixel[0], pixel[1], pixel[2]],
                });
            }
        }
        None
    }

    pub(super) fn first_content_on_bottom_edge(
        rgba: &[u8],
        width: usize,
        height: usize,
    ) -> Option<ContentSample> {
        let background = rgba.first_chunk::<RGBA_CHANNELS>().copied()?;
        let y = height.checked_sub(1)?;
        for x in 0..width {
            let offset = (y * width + x) * RGBA_CHANNELS;
            let pixel = &rgba[offset..offset + RGBA_CHANNELS];
            if Self::is_content(pixel, &background) {
                return Some(ContentSample {
                    x,
                    y,
                    rgb: [pixel[0], pixel[1], pixel[2]],
                });
            }
        }
        None
    }

    pub(super) fn first_content_after_y(
        rgba: &[u8],
        width: usize,
        height: usize,
        start_y: usize,
    ) -> Option<ContentSample> {
        let background = rgba.first_chunk::<RGBA_CHANNELS>().copied()?;
        for y in start_y..height {
            for x in 0..width {
                let offset = (y * width + x) * RGBA_CHANNELS;
                let pixel = &rgba[offset..offset + RGBA_CHANNELS];
                if Self::is_content(pixel, &background) {
                    return Some(ContentSample {
                        x,
                        y,
                        rgb: [pixel[0], pixel[1], pixel[2]],
                    });
                }
            }
        }
        None
    }
}
