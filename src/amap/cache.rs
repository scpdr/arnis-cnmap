//! On-disk cache for AMap vector tiles.
//!
//! AMap publishes a tile version string that changes whenever the tile data is
//! refreshed (usually daily). Tiles are immutable within a version, so the cache has
//! no TTL: a new version simply starts a new directory and the old one can be
//! deleted by the usual cache clearing.

use std::fs;
use std::path::PathBuf;

use crate::amap::decode::TileCoord;

pub struct TileCache {
    root: PathBuf,
}

impl TileCache {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    fn tile_path(&self, version: &str, tile: TileCoord) -> PathBuf {
        self.root
            .join(sanitize_version(version))
            .join(format!("{}.bin", tile.id()))
    }

    pub fn read(&self, version: &str, tile: TileCoord) -> Option<Vec<u8>> {
        fs::read(self.tile_path(version, tile)).ok()
    }

    pub fn write(&self, version: &str, tile: TileCoord, bytes: &[u8]) -> Result<(), String> {
        let path = self.tile_path(version, tile);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("could not create AMap cache directory: {e}"))?;
        }
        fs::write(&path, bytes).map_err(|e| format!("could not write AMap tile cache: {e}"))
    }
}

/// Versions come from the network, so keep only filesystem-safe characters and a
/// bounded length before using one as a directory name.
fn sanitize_version(version: &str) -> String {
    let mut out = String::with_capacity(version.len());
    for c in version.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
            out.push(c);
        } else {
            out.push('_');
        }
    }
    out.truncate(64);
    if out.is_empty() {
        out.push_str("unknown");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile() -> TileCoord {
        TileCoord {
            z: 14,
            x: 13489,
            y: 4559,
        }
    }

    #[test]
    fn caches_and_reads_a_tile() {
        let tmp = tempfile::tempdir().unwrap();
        let cache = TileCache::new(tmp.path().join("amap"));
        assert!(cache.read("26_10_26_00", tile()).is_none());
        cache.write("26_10_26_00", tile(), b"tile bytes").unwrap();
        assert_eq!(
            cache.read("26_10_26_00", tile()).unwrap(),
            b"tile bytes".to_vec()
        );
        // A different version is a different immutable snapshot.
        assert!(cache.read("26_10_27_00", tile()).is_none());
    }

    #[test]
    fn version_is_sanitized_for_the_filesystem() {
        let tmp = tempfile::tempdir().unwrap();
        let cache = TileCache::new(tmp.path().join("amap"));
        let path = cache.tile_path("../../evil/../version", tile());
        assert!(path.starts_with(cache.root.join(".._.._evil_.._version")));
        assert!(cache
            .tile_path("", tile())
            .to_string_lossy()
            .contains("unknown"));
        assert_eq!(sanitize_version(""), "unknown");
        assert_eq!(sanitize_version("26_10_26_00"), "26_10_26_00");
    }
}
