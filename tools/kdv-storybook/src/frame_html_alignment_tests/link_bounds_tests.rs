use super::*;

pub(super) fn count_link_blue_pixels(canvas: &Canvas, band: TextBand) -> usize {
    link_blue_bounds(canvas, band)
        .map(|bounds| bounds.count)
        .unwrap_or(0)
}

pub(super) fn link_blue_bounds(canvas: &Canvas, band: TextBand) -> Option<LinkBlueBounds> {
    let mut bounds: Option<LinkBlueBounds> = None;
    let mut count = 0usize;
    for y in band.min_y()..=band.max_y {
        for x in band.min_x()..=band.max_x {
            let pixel = canvas.pixels()[y * canvas.width() + x];
            if is_link_blue_pixel(pixel) {
                count += 1;
                bounds = Some(updated_link_blue_bounds(bounds, x, count));
            }
        }
    }
    bounds
}

fn updated_link_blue_bounds(
    bounds: Option<LinkBlueBounds>,
    x: usize,
    count: usize,
) -> LinkBlueBounds {
    match bounds {
        Some(current) => LinkBlueBounds {
            min_x: current.min_x.min(x),
            max_x: current.max_x.max(x),
            count,
        },
        None => LinkBlueBounds {
            min_x: x,
            max_x: x,
            count,
        },
    }
}

pub(super) fn is_link_blue_pixel(pixel: u32) -> bool {
    let red = ((pixel >> 16) & 0xff) as i32;
    let green = ((pixel >> 8) & 0xff) as i32;
    let blue = (pixel & 0xff) as i32;
    blue > 90 && blue > red + 20 && blue > green + 5
}
impl LinkBlueBounds {
    pub(super) fn width(self) -> usize {
        self.max_x - self.min_x + 1
    }
}
