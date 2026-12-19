use super::{BlueBounds, Canvas, ContentBand, PreviewCrop, UiNode};

pub(super) fn image_surface_foreground_bbox(node: &UiNode) -> Option<(u32, u32, u32, u32, usize)> {
    let image = &node.props().image_surface;
    let mut left = image.width;
    let mut top = image.height;
    let mut right = 0;
    let mut bottom = 0;
    let mut count = 0;
    for y in 0..image.height {
        for x in 0..image.width {
            let index = ((y * image.width + x) * 4) as usize;
            let red = image.rgba[index];
            let green = image.rgba[index + 1];
            let blue = image.rgba[index + 2];
            let alpha = image.rgba[index + 3];
            if alpha > 16 && u16::from(red) + u16::from(green) + u16::from(blue) > 130 {
                left = left.min(x);
                top = top.min(y);
                right = right.max(x);
                bottom = bottom.max(y);
                count += 1;
            }
        }
    }
    (count > 0).then_some((left, top, right, bottom, count))
}
pub(super) fn canvas_to_logical_rgba(canvas: &Canvas, width: usize, height: usize) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(canvas.width() * canvas.height() * 4);
    for color in canvas.pixels() {
        rgba.push(((color >> 16) & 0xff) as u8);
        rgba.push(((color >> 8) & 0xff) as u8);
        rgba.push((color & 0xff) as u8);
        rgba.push(0xff);
    }
    let Some(image) =
        image::RgbaImage::from_raw(canvas.width() as u32, canvas.height() as u32, rgba)
    else {
        return vec![0xff; width * height * 4];
    };
    box_resize_rgba(&image, width as u32, height as u32)
}
pub(super) fn box_resize_rgba(image: &image::RgbaImage, width: u32, height: u32) -> Vec<u8> {
    // WHY: KatanA canonical crop と同じ Box 縮小を、外部ツールなしで全OSに再現する。
    let source_width = u64::from(image.width());
    let source_height = u64::from(image.height());
    let target_width = u64::from(width);
    let target_height = u64::from(height);
    let target_pixel_weight = source_width * source_height;
    let mut output = Vec::with_capacity(width as usize * height as usize * 4);

    for target_y in 0..target_height {
        let target_top = target_y * source_height;
        let target_bottom = (target_y + 1) * source_height;
        let source_y_start = target_top / target_height;
        let source_y_end = target_bottom.div_ceil(target_height);

        for target_x in 0..target_width {
            let target_left = target_x * source_width;
            let target_right = (target_x + 1) * source_width;
            let source_x_start = target_left / target_width;
            let source_x_end = target_right.div_ceil(target_width);
            let mut channels = [0_u64; 4];

            for source_y in source_y_start..source_y_end {
                let source_top = source_y * target_height;
                let source_bottom = (source_y + 1) * target_height;
                let vertical_weight = source_bottom.min(target_bottom) - source_top.max(target_top);
                for source_x in source_x_start..source_x_end {
                    let source_left = source_x * target_width;
                    let source_right = (source_x + 1) * target_width;
                    let horizontal_weight =
                        source_right.min(target_right) - source_left.max(target_left);
                    let weight = horizontal_weight * vertical_weight;
                    let pixel = image.get_pixel(source_x as u32, source_y as u32);
                    for (sum, channel) in channels.iter_mut().zip(pixel.0) {
                        *sum += u64::from(channel) * weight;
                    }
                }
            }

            output.extend(
                channels.map(|sum| ((sum + target_pixel_weight / 2) / target_pixel_weight) as u8),
            );
        }
    }
    output
}
pub(super) fn content_bands(crop: &PreviewCrop) -> Vec<ContentBand> {
    content_bands_by(crop, is_text_like_pixel)
}
pub(super) fn dark_content_bands(crop: &PreviewCrop) -> Vec<ContentBand> {
    content_bands_by(crop, is_dark_foreground_pixel)
}
pub(super) fn content_bands_by(
    crop: &PreviewCrop,
    pixel_filter: fn(&PreviewCrop, usize, usize) -> bool,
) -> Vec<ContentBand> {
    let mut bands = Vec::new();
    let mut current: Option<ContentBand> = None;
    for y in 0..crop.height {
        let mut row = ContentBand::new(y);
        for x in 0..crop.width {
            if pixel_filter(crop, x, y) {
                row.observe(x);
            }
        }
        let Some(row) = row.valid() else {
            continue;
        };
        match &mut current {
            Some(band) if row.min_y <= band.max_y + 2 => band.merge(row),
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
    bands
}
pub(super) fn link_blue_bounds(crop: &PreviewCrop) -> Option<BlueBounds> {
    let mut bounds: Option<BlueBounds> = None;
    let mut count = 0usize;
    for y in 0..(crop.height / 3) {
        for x in 0..crop.width {
            if !is_link_blue_pixel(crop, x, y) {
                continue;
            }
            count += 1;
            bounds = Some(match bounds {
                Some(current) => BlueBounds {
                    min_x: current.min_x.min(x),
                    max_x: current.max_x.max(x),
                    count,
                },
                None => BlueBounds {
                    min_x: x,
                    max_x: x,
                    count,
                },
            });
        }
    }
    bounds
}
pub(super) fn is_text_like_pixel(crop: &PreviewCrop, x: usize, y: usize) -> bool {
    let [red, green, blue, _alpha] = crop.pixel(x, y);
    let min_channel = red.min(green).min(blue);
    let max_channel = red.max(green).max(blue);
    min_channel < 235 && !(max_channel - min_channel <= 4 && min_channel > 210)
}
pub(super) fn is_badge_foreground_pixel(crop: &PreviewCrop, x: usize, y: usize) -> bool {
    let [red, green, blue, _alpha] = crop.pixel(x, y);
    let distance_from_white =
        255usize - red as usize + 255usize - green as usize + 255usize - blue as usize;
    distance_from_white > 24
}
pub(super) fn is_non_background_pixel(crop: &PreviewCrop, x: usize, y: usize) -> bool {
    let [red, green, blue, _alpha] = crop.pixel(x, y);
    let distance_from_white =
        255usize - red as usize + 255usize - green as usize + 255usize - blue as usize;
    distance_from_white > 18
}
pub(super) fn is_link_blue_pixel(crop: &PreviewCrop, x: usize, y: usize) -> bool {
    let [red, green, blue, _alpha] = crop.pixel(x, y);
    let red = red as i16;
    let green = green as i16;
    let blue = blue as i16;
    blue > 90 && blue > red + 20 && blue > green + 5
}
pub(super) fn is_dark_foreground_pixel(crop: &PreviewCrop, x: usize, y: usize) -> bool {
    crop.brightness(x, y) > 54
}
