use super::{CacheKey, Version, WorkerDigest, parse_generation};
use std::fs::{self, File, FileTimes};
use std::io::{Seek, Write};

#[path = "persistent_cache_worker_fixture.rs"]
mod worker_fixture;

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

#[test]
fn replacement_after_open_invalidates_both_a_hit_and_a_full_read() -> TestResult {
    let root = tempfile::tempdir()?;
    let path = root.path().join("worker");
    let replacement = root.path().join("next");
    for prime in [true, false] {
        let cache = WorkerDigest::default();
        fs::write(&path, b"first")?;
        if prime {
            assert_eq!(cache.read(&path)?, CacheKey::digest(b"first"));
        }
        let file = File::open(&path)?;
        let version = Version::read(&file)?;
        fs::write(&replacement, b"other")?;
        fs::rename(&replacement, &path)?;
        assert!(cache.read_version(&path, file, version).is_err());
        assert_eq!(cache.read(&path)?, CacheKey::digest(b"other"));
    }
    Ok(())
}

#[test]
fn changed_worker_metadata_during_a_check_is_rejected() -> TestResult {
    let root = tempfile::tempdir()?;
    let path = root.path().join("worker");
    fs::write(&path, b"unchanged")?;
    let file = File::open(&path)?;
    let mut before = Version::read(&file)?;
    before.changed.0 = before.changed.0.wrapping_sub(1);
    assert!(
        WorkerDigest::default()
            .read_version(&path, file, before)
            .is_err()
    );
    Ok(())
}

#[test]
fn isolated_worker_is_unaffected_by_an_unrelated_hard_link() -> TestResult {
    let executable = std::env::current_exe()?;
    let root = tempfile::tempdir()?;
    let worker = worker_fixture::create(root.path())?;
    let file = File::open(&worker)?;
    let version = Version::read(&file)?;
    let executable_version = Version::read(&File::open(executable)?)?;
    assert_ne!(
        (version.device, version.inode),
        (executable_version.device, executable_version.inode)
    );
    let other = root.path().join("other-worker");
    fs::write(&other, b"other")?;
    fs::hard_link(&other, root.path().join("other-link"))?;
    assert_eq!(
        WorkerDigest::default().read_version(&worker, file, version)?,
        CacheKey::digest(b"isolated-cache-test-worker")
    );
    Ok(())
}

#[test]
fn unknown_generation_does_not_allow_a_cached_digest() -> TestResult {
    let root = tempfile::tempdir()?;
    let path = root.path().join("worker");
    fs::write(&path, b"first")?;
    let cache = WorkerDigest::default();
    assert_eq!(cache.read(&path)?, CacheKey::digest(b"first"));
    let mut version = Version::read(&File::open(&path)?)?;
    version.generation = None;
    assert_eq!(cache.cached(&version)?, None);
    Ok(())
}

#[test]
fn a_failed_writer_prevents_reusing_a_digest() {
    let cache = WorkerDigest::default();
    let writer = cache.clone();
    let failed = std::thread::spawn(move || {
        let _guard = writer.0.lock();
        std::panic::resume_unwind(Box::new(()));
    });
    assert!(failed.join().is_err());
    assert!(matches!(cache.slot(), Err(e) if e.kind() == std::io::ErrorKind::Other));
}

#[test]
fn reading_without_a_file_generation_never_populates_the_cache() -> TestResult {
    // devfs はファイルの書き込み世代を提供しない。
    let path = std::path::Path::new("/dev/null");
    let cache = WorkerDigest::default();
    assert_eq!(Version::read(&File::open(path)?)?.generation, None);
    assert_eq!(cache.read(path)?, CacheKey::digest(b""));
    assert!(cache.slot()?.is_none());
    Ok(())
}
