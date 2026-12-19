use super::{PreviewCrop, content_bands};

#[test]
fn content_bands_join_disconnected_glyph_parts_but_keep_separate_lines() {
    const WIDTH: usize = 4;
    const HEIGHT: usize = 8;
    const RGBA_CHANNELS: usize = 4;
    let mut crop = PreviewCrop {
        width: WIDTH,
        height: HEIGHT,
        rgba: vec![255; WIDTH * HEIGHT * RGBA_CHANNELS],
    };
    for y in [0, 2, 5] {
        for x in 0..WIDTH {
            let offset = (y * WIDTH + x) * RGBA_CHANNELS;
            crop.rgba[offset..offset + 3].fill(0);
        }
    }

    let bands = content_bands(&crop);
    assert_eq!(2, bands.len());
    assert_eq!((0, 2, 8), (bands[0].min_y, bands[0].max_y, bands[0].pixels));
    assert_eq!((5, 5, 4), (bands[1].min_y, bands[1].max_y, bands[1].pixels));
}
