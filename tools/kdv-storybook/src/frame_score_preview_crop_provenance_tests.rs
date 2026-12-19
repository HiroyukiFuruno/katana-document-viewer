use super::{
    KATANA_PREVIEW_CROP_REFERENCE, KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE, VISUAL_SCORE_THRESHOLD,
    assert_current_preview_crop_score, assert_preview_crop_score, current_png_fixture,
    current_png_fixture_for, reject_corrupt_current_png, verify_current_crop_provenance,
};

#[test]
#[ignore = "requires explicit immutable KatanA crop/full/geometry/manifest inputs"]
fn storybook_current_katana_diagrams_crop_visual_score() -> Result<(), Box<dyn std::error::Error>> {
    assert_current_preview_crop_score("katana/sample_diagrams.md", true)
}
#[test]
#[ignore = "requires explicit immutable KatanA crop/full/geometry/manifest inputs"]
fn storybook_current_katana_sample_crop_visual_score() -> Result<(), Box<dyn std::error::Error>> {
    assert_current_preview_crop_score("katana/sample.md", false)
}
#[test]
fn current_typography_crop_provenance_accepts_decodable_pngs()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = current_png_fixture_for("katana/sample.md", "full", "none")?;
    let before = fixture
        .paths
        .iter()
        .map(std::fs::read)
        .collect::<Result<Vec<_>, _>>()?;
    verify_current_crop_provenance(&fixture.paths, "katana/sample.md")?;
    let after = fixture
        .paths
        .iter()
        .map(std::fs::read)
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(before, after);
    Ok(())
}
#[test]
fn current_crop_provenance_rejects_fixture_mismatch() -> Result<(), Box<dyn std::error::Error>> {
    for (declared, expected) in [
        ("katana/sample.md", "katana/sample_diagrams.md"),
        ("katana/sample_diagrams.md", "katana/sample.md"),
    ] {
        let fixture = current_png_fixture_for(declared, "full", "none")?;
        let before = fixture
            .paths
            .iter()
            .map(std::fs::read)
            .collect::<Result<Vec<_>, _>>()?;
        let result = verify_current_crop_provenance(&fixture.paths, expected);
        let error = result.err().ok_or("fixture mismatch must be rejected")?;
        assert!(
            error
                .to_string()
                .contains("does not match the scorer fixture"),
            "expected explicit fixture rejection: {error}"
        );
        let after = fixture
            .paths
            .iter()
            .map(std::fs::read)
            .collect::<Result<Vec<_>, _>>()?;
        assert_eq!(before, after, "evaluation must preserve explicit inputs");
    }
    Ok(())
}
#[test]
fn current_crop_provenance_accepts_decodable_pngs() -> Result<(), Box<dyn std::error::Error>> {
    let fixture = current_png_fixture("full", "none")?;
    let paths = &fixture.paths;
    let before = paths
        .iter()
        .map(std::fs::read)
        .collect::<Result<Vec<_>, _>>()?;
    verify_current_crop_provenance(paths, "katana/sample_diagrams.md")?;
    let after = paths
        .iter()
        .map(std::fs::read)
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(before, after);
    Ok(())
}
#[test]
fn current_crop_provenance_rejects_header_only_pngs() -> Result<(), Box<dyn std::error::Error>> {
    reject_corrupt_current_png("header-only")
}
#[test]
fn current_crop_provenance_rejects_idat_crc_corruption() -> Result<(), Box<dyn std::error::Error>> {
    reject_corrupt_current_png("crc")
}
#[test]
fn current_crop_provenance_rejects_rehashed_zlib_corruption()
-> Result<(), Box<dyn std::error::Error>> {
    reject_corrupt_current_png("zlib")
}
#[test]
fn storybook_score_visual_uses_katana_preview_crop_reference()
-> Result<(), Box<dyn std::error::Error>> {
    assert_preview_crop_score(
        KATANA_PREVIEW_CROP_REFERENCE,
        "katana/sample.md",
        "katana/sample.md-preview-crop",
        false,
        VISUAL_SCORE_THRESHOLD,
    )
}
#[test]
fn storybook_score_visual_uses_katana_sample_diagrams_crop_reference()
-> Result<(), Box<dyn std::error::Error>> {
    assert_preview_crop_score(
        KATANA_SAMPLE_DIAGRAMS_CROP_REFERENCE,
        "katana/sample_diagrams.md",
        "katana/sample_diagrams.md-preview-crop",
        true,
        VISUAL_SCORE_THRESHOLD,
    )
}
