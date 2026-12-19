use super::PreviewCrop;

pub(super) fn right_edge_scrollbar_pixels(crop: &PreviewCrop) -> usize {
    let left = crop.width.saturating_sub(16);
    let mut count = 0;
    for y in 0..crop.height {
        for x in left..crop.width {
            let index = (y * crop.width + x) * 4;
            if crop.rgba[index] == 142 && crop.rgba[index + 1] == 142 && crop.rgba[index + 2] == 142
            {
                count += 1;
            }
        }
    }
    count
}
pub(super) fn logical_extent(physical_extent: u32, content_scale: u32) -> u32 {
    let scale = u64::from(content_scale.max(1));
    ((u64::from(physical_extent) * 100).div_ceil(scale) as u32).max(1)
}
