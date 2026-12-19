use super::{PreviewCrop, stable_table_header_fill_starts, workspace_root};
use sha2::{Digest, Sha256};

const TABLE: &str = "assets/reference/katana/preview_crops/table-positions-yugothic.png";

pub(super) fn reference_table_gap() -> Result<f32, Box<dyn std::error::Error>> {
    let reference = PreviewCrop::load(TABLE)?;
    let rows = reference.rgba.chunks(reference.width * 4).map(|row| {
        row.as_chunks::<4>()
            .0
            .iter()
            .filter(|pixel| pixel[..3] == [230, 242, 255])
            .count()
            > 180
    });
    let starts = stable_table_header_fill_starts(rows);
    if starts.len() < 3 {
        return Err(format!("Yu Gothic reference table headers missing: {starts:?}").into());
    }
    Ok((starts[2] - starts[0]) as f32 / 2.0)
}

#[test]
fn yugothic_typography_and_table_match_the_independent_capture()
-> Result<(), Box<dyn std::error::Error>> {
    let root = workspace_root()?;
    let receipt: serde_json::Value = serde_json::from_slice(&std::fs::read(
        root.join("assets/reference/katana/preview_crops/sample-top-yugothic-receipt.json"),
    )?)?;
    for (file, key) in [
        (
            "assets/fixtures/katana/sample.md",
            &receipt["fixture_sha256"],
        ),
        (
            "assets/reference/katana/preview_crops/sample-top-yugothic.png",
            &receipt["sha256"],
        ),
        (TABLE, &receipt["table"]["sha256"]),
    ] {
        let hash = Sha256::digest(std::fs::read(root.join(file))?);
        assert_eq!(
            hash.iter().map(|b| format!("{b:02x}")).collect::<String>(),
            key.as_str().ok_or("missing digest")?,
            "independent capture input mismatch: {file}"
        );
    }
    assert_eq!(receipt["viewport"], serde_json::json!([1187, 2225]));
    assert_eq!(receipt["pixels_per_point"], 2);
    assert_eq!(receipt["title_hit_height"], 33.625);
    assert_eq!(receipt["intro_top"], 78.5);
    assert_eq!(receipt["intro_row_height"], 22.5);
    assert_eq!(receipt["intro_rows"], 1);
    assert_eq!(receipt["table"]["basic_to_single_row"], 468);
    assert_eq!(reference_table_gap()?, 468.0);
    Ok(())
}
