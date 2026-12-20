use super::CacheKey;
use std::fs::File;
use std::io;
use std::num::NonZeroU32;
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[cfg(test)]
#[path = "persistent_cache_worker_digest_tests.rs"]
mod tests;

#[derive(Clone, Debug, Default)]
pub(in crate::multi_format::persistent_cache) struct WorkerDigest(Arc<Mutex<Option<Entry>>>);

#[derive(Debug)]
struct Entry {
    // inode の再割り当てによる別ファイルとの取り違えを防ぐ。
    _file: File,
    version: Version,
    digest: String,
}

#[derive(Debug, PartialEq, Eq)]
struct Version {
    device: u64,
    inode: u64,
    size: u64,
    changed: (i64, i64),
    generation: NonZeroU32,
}

impl WorkerDigest {
    pub(super) fn read(&self, path: &Path) -> io::Result<String> {
        // 差し替えやアクセス権の変更を検出するため、毎回パスから開く。
        let mut file = File::open(path)?;
        let Some(version) = Version::read(&file)? else {
            return CacheKey::file_digest(&mut file);
        };
        if let Some(entry) = self.slot()?.as_ref()
            && entry.version == version
        {
            return Ok(entry.digest.clone());
        }

        // 別文書の照合を止めないよう、全体の読取中はロックを保持しない。
        let digest = CacheKey::file_digest(&mut file)?;
        if Version::read(&file)?.as_ref() == Some(&version) {
            *self.slot()? = Some(Entry {
                _file: file,
                version,
                digest: digest.clone(),
            });
        }
        Ok(digest)
    }

    fn slot(&self) -> io::Result<std::sync::MutexGuard<'_, Option<Entry>>> {
        self.0
            .lock()
            .map_err(|_| io::Error::other("worker digest lock poisoned"))
    }
}

impl Version {
    fn read(file: &File) -> io::Result<Option<Self>> {
        let meta = file.metadata()?;
        Ok(generation(file).map(|generation| Self {
            device: meta.dev(),
            inode: meta.ino(),
            size: meta.len(),
            changed: (meta.ctime(), meta.ctime_nsec()),
            generation,
        }))
    }
}

fn generation(file: &File) -> Option<NonZeroU32> {
    let mut attributes = libc::attrlist {
        bitmapcount: libc::ATTR_BIT_MAP_COUNT,
        reserved: 0,
        commonattr: libc::ATTR_CMN_RETURNED_ATTRS | libc::ATTR_CMN_GEN_COUNT,
        volattr: 0,
        dirattr: 0,
        fileattr: 0,
        forkattr: 0,
    };
    // 応答はバイト長、返却属性のビットマップ5個、書き込み世代の順で各32bit。
    let mut result = [0_u32; 7];
    let size = std::mem::size_of_val(&result);
    // 両バッファと対象ファイルは呼出し中有効で、書き込み範囲を実サイズに限定する。
    let status = unsafe {
        libc::fgetattrlist(
            file.as_raw_fd(),
            std::ptr::from_mut(&mut attributes).cast(),
            result.as_mut_ptr().cast(),
            size,
            libc::FSOPT_ATTR_CMN_EXTENDED,
        )
    };
    parse_generation(status, result)
}

fn parse_generation(status: i32, result: [u32; 7]) -> Option<NonZeroU32> {
    // mmap中の0や未対応ファイルシステムでは、従来どおり毎回全体を読む。
    if status != 0
        || result[0] as usize != std::mem::size_of_val(&result)
        || result[1] & libc::ATTR_CMN_GEN_COUNT == 0
    {
        return None;
    }
    NonZeroU32::new(result[6])
}
