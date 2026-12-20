use super::{CacheKey, WorkerDigest, parse_generation};
use std::fs::{self, File, FileTimes};
use std::io::{Seek, Write};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn only_a_complete_nonzero_generation_can_validate_content() {
    let valid = [
        28,
        libc::ATTR_CMN_RETURNED_ATTRS | libc::ATTR_CMN_GEN_COUNT,
        0,
        0,
        0,
        0,
        12,
    ];
    assert_eq!(parse_generation(0, valid).map(|n| n.get()), Some(12));
    assert_eq!(parse_generation(-1, valid), None);
    for index in [0, 1, 6] {
        let mut missing = valid;
        missing[index] = 0;
        assert_eq!(parse_generation(0, missing), None);
    }
}

#[test]
fn replacements_and_writes_with_the_same_size_and_mtime_are_rehashed() -> TestResult {
    let root = tempfile::tempdir()?;
    let path = root.path().join("worker");
    let cache = WorkerDigest::default();
    let mut file = File::create(&path)?;
    file.write_all(b"first")?;
    let original_time = FileTimes::new().set_modified(file.metadata()?.modified()?);
    let initial = cache.read(&path)?;
    assert_eq!(initial, CacheKey::digest(b"first"));
    assert_eq!(initial, cache.clone().read(&path)?);
    file.rewind()?;
    file.write_all(b"other")?;
    file.set_times(original_time)?;
    assert_eq!(CacheKey::digest(b"other"), cache.read(&path)?);

    let replacement = root.path().join("new");
    fs::write(&replacement, b"third")?;
    File::options()
        .write(true)
        .open(&replacement)?
        .set_times(original_time)?;
    fs::rename(replacement, &path)?;
    assert_eq!(CacheKey::digest(b"third"), cache.read(&path)?);
    fs::remove_file(&path)?;
    assert!(matches!(cache.read(&path), Err(e) if e.kind() == std::io::ErrorKind::NotFound));
    Ok(())
}
