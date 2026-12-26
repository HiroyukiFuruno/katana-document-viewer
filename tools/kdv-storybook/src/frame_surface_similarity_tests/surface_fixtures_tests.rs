pub(super) fn edge_points(width: usize, height: usize) -> Vec<(usize, usize)> {
    vec![
        (1, 1),
        (width - 2, 1),
        (1, height - 2),
        (width - 2, height - 2),
    ]
}

pub(super) fn block_points(x: usize, y: usize, width: usize, height: usize) -> Vec<(usize, usize)> {
    let mut points = Vec::new();
    for yy in y..y + height {
        for xx in x..x + width {
            points.push((xx, yy));
        }
    }
    points
}

pub(super) fn surface_with_points(
    points: &[(usize, usize)],
    width: usize,
    height: usize,
) -> Vec<u8> {
    let mut rgba = white_surface(width, height);
    for (x, y) in points {
        let offset = (y * width + x) * 4;
        rgba[offset] = 0;
        rgba[offset + 1] = 0;
        rgba[offset + 2] = 0;
        rgba[offset + 3] = 255;
    }
    rgba
}

pub(super) fn transparent_surface_with_points(
    points: &[(usize, usize)],
    width: usize,
    height: usize,
) -> Vec<u8> {
    let mut rgba = vec![0; width * height * 4];
    for (x, y) in points {
        let offset = (y * width + x) * 4;
        rgba[offset] = 0;
        rgba[offset + 1] = 0;
        rgba[offset + 2] = 0;
        rgba[offset + 3] = 255;
    }
    rgba
}

pub(super) fn white_surface(width: usize, height: usize) -> Vec<u8> {
    vec![255; width * height * 4]
}
