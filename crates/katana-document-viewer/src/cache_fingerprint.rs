pub(crate) struct CacheFingerprint;

impl CacheFingerprint {
    const OFFSET_BASIS: u64 = 0xcbf29ce484222325;
    const PRIME: u64 = 0x100000001b3;

    pub(crate) fn for_bytes(bytes: &[u8]) -> String {
        let value = bytes.iter().fold(Self::OFFSET_BASIS, |hash, &byte| {
            (hash ^ u64::from(byte)).wrapping_mul(Self::PRIME)
        });
        format!("{value:x}")
    }
}

#[cfg(test)]
mod tests {
    use super::CacheFingerprint;

    #[test]
    fn cache_identity_keeps_unpadded_hex_and_raw_bytes() {
        assert_eq!(CacheFingerprint::for_bytes(b""), "cbf29ce484222325");
        assert_eq!(CacheFingerprint::for_bytes(b"hello"), "a430d84680aabd0b");
        assert_eq!(CacheFingerprint::for_bytes(b"ab"), "89c4407b545986a");
        assert_eq!(CacheFingerprint::for_bytes(&[0xff]), "af64724c8602eb6e");
    }
}
