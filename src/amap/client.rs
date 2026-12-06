//! HTTP client for the keyless AMap web-map vector-tile endpoints.
//!
//! The AMap web map (https://ditu.amap.com) renders from vector tiles fetched through
//! an embedded web-map key. The flow is:
//!   1. GET web/init to learn the current tile version,
//!   2. POST web_map/get_tile with the required z14 tiles to obtain short-lived signed
//!      URLs,
//!   3. GET those signed URLs to obtain the protobuf tile payload.
//!
//! No official developer key is involved; this is the same unauthenticated endpoint the
//! public web map uses, so it may change or be rate limited at any time. See
//! docs/amap-data.md.

use std::time::Duration;

use crate::amap::decode::TileCoord;

const WEB_INIT_URL: &str = "https://jsapi.amap.com/web/init";
const GET_TILE_URL: &str = "https://jsapi.amap.com/web_map/get_tile";
const REFERER: &str = "https://ditu.amap.com/";
/// A current desktop browser user agent; the endpoint rejects non-browser clients.
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36 Edg/158.0.0.0";
/// The public web-map key embedded in the AMap web map page. A user-provided key wins.
pub const DEFAULT_WEB_KEY: &str = "6649bab946bdc247a7fb9c8380b5e6f4";
/// The endpoint accepts several tiles per request; four is what the web map sends.
pub const TILES_PER_REQUEST: usize = 4;

/// Why a tile URL request failed.
#[derive(Debug)]
pub enum TileUrlsError {
    /// The tile version the caller holds is no longer current; fetch a fresh one and retry.
    StaleVersion(String),
    /// Anything else (HTTP error, malformed response, no usable URLs).
    Failed(String),
}

impl TileUrlsError {
    /// The human-readable reason, used for the debug log line.
    pub(crate) fn message(&self) -> &str {
        match self {
            Self::StaleVersion(message) | Self::Failed(message) => message,
        }
    }
}

pub struct AmapClient {
    http: reqwest::blocking::Client,
    key: String,
}

impl AmapClient {
    pub fn new(key: impl Into<String>) -> Result<Self, String> {
        let http = reqwest::blocking::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| format!("could not build the AMap HTTP client: {e}"))?;
        Ok(Self {
            http,
            key: key.into(),
        })
    }

    /// The current tile version, e.g. 26_10_26_00 (year, month, day, hour in UTC+8).
    pub fn version(&self) -> Result<String, String> {
        let response = self
            .http
            .get(WEB_INIT_URL)
            .query(&[("key", self.key.as_str())])
            .header("Referer", REFERER)
            .send()
            .map_err(|e| format!("AMap web/init request failed: {e}"))?;
        if !response.status().is_success() {
            return Err(format!("AMap web/init returned HTTP {}", response.status()));
        }
        let text = response
            .text()
            .map_err(|e| format!("could not read AMap web/init response: {e}"))?;
        let json: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| format!("AMap web/init did not return JSON: {e}"))?;
        let tile = json
            .get("tile")
            .and_then(|value| value.as_str())
            .ok_or_else(|| "AMap web/init response has no tile version".to_string())?;
        let tile: serde_json::Value = serde_json::from_str(tile)
            .map_err(|e| format!("AMap tile version is not JSON: {e}"))?;
        let version = tile
            .get("v")
            .and_then(|value| value.as_str())
            .filter(|value| !value.is_empty())
            .ok_or_else(|| "AMap tile version has no v field".to_string())?;
        Ok(version.to_string())
    }

    /// Signed download URLs for the given tiles, mapped back to their coordinates.
    pub fn tile_urls(
        &self,
        version: &str,
        tiles: &[TileCoord],
    ) -> Result<Vec<(TileCoord, String)>, TileUrlsError> {
        let request: Vec<serde_json::Value> = tiles
            .iter()
            .map(|tile| {
                serde_json::json!({
                    "id": tile.id(),
                    "type": 1,
                    "contain_range": 2,
                })
            })
            .collect();
        let tiles_json = serde_json::to_string(&request)
            .map_err(|e| TileUrlsError::Failed(format!("could not encode tile request: {e}")))?;
        // reqwest's form feature is not enabled in this build, so encode the one form body
        // we need by hand. Only the tile JSON needs escaping.
        let body = format!(
            "version={}&pbf_version=v2&access_oversea=0&data_source=1&multi_lang=0&tiles={}",
            percent_encode(version),
            percent_encode(&tiles_json)
        );
        let response = self
            .http
            .post(GET_TILE_URL)
            .query(&[("key", self.key.as_str())])
            .header("Referer", REFERER)
            .header("content-type", "application/x-www-form-urlencoded")
            .body(body)
            .send()
            .map_err(|e| TileUrlsError::Failed(format!("AMap get_tile request failed: {e}")))?;
        if !response.status().is_success() {
            return Err(TileUrlsError::Failed(format!(
                "AMap get_tile returned HTTP {}",
                response.status()
            )));
        }
        let text = response.text().map_err(|e| {
            TileUrlsError::Failed(format!("could not read AMap get_tile response: {e}"))
        })?;
        let json: serde_json::Value = serde_json::from_str(&text).map_err(|e| {
            TileUrlsError::Failed(format!("AMap get_tile did not return JSON: {e}"))
        })?;
        if json.get("infocode").and_then(|value| value.as_str()) == Some("20000") {
            let info = json
                .get("info")
                .and_then(|value| value.as_str())
                .unwrap_or("param version not valid");
            return Err(TileUrlsError::StaleVersion(info.to_string()));
        }
        if json.get("status").and_then(|value| value.as_str()) != Some("1") {
            let info = json
                .get("info")
                .and_then(|value| value.as_str())
                .unwrap_or("unknown error");
            let infocode = json
                .get("infocode")
                .and_then(|value| value.as_str())
                .unwrap_or("-");
            return Err(TileUrlsError::Failed(format!(
                "AMap get_tile failed: {info} (infocode {infocode})"
            )));
        }
        let urls: Vec<String> = json
            .get("tile_urls")
            .and_then(|value| value.as_array())
            .map(|values| {
                values
                    .iter()
                    .filter_map(|value| value.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        if urls.is_empty() {
            return Err(TileUrlsError::Failed(
                "AMap get_tile returned no tile URLs".to_string(),
            ));
        }

        let mut found: Vec<Option<(TileCoord, String)>> = vec![None; tiles.len()];
        for url in &urls {
            if let Some(coord) = coord_from_signed_url(url) {
                if let Some(index) = tiles.iter().position(|tile| *tile == coord) {
                    found[index] = Some((coord, url.clone()));
                }
            }
        }
        // If the URL path could not be parsed, fall back to the documented positional order.
        if found.iter().any(Option::is_none) && urls.len() == tiles.len() {
            for (index, url) in urls.iter().enumerate() {
                if found[index].is_none() {
                    found[index] = Some((tiles[index], url.clone()));
                }
            }
        }
        Ok(found.into_iter().flatten().collect())
    }

    /// Download one signed tile URL. The auth key is short-lived, so this must follow
    /// the get_tile request promptly.
    pub fn download(&self, url: &str) -> Result<Vec<u8>, String> {
        let response = self
            .http
            .get(url)
            .header("Referer", REFERER)
            .send()
            .map_err(|e| format!("AMap tile download failed: {e}"))?;
        if !response.status().is_success() {
            return Err(format!(
                "AMap tile download returned HTTP {}",
                response.status()
            ));
        }
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .unwrap_or("")
            .to_string();
        let bytes = response
            .bytes()
            .map_err(|e| format!("could not read AMap tile response: {e}"))?
            .to_vec();
        if bytes.is_empty() {
            return Err("AMap tile response was empty".to_string());
        }
        if content_type.contains("html") || content_type.contains("application/json") {
            return Err(format!(
                "AMap tile request was rejected (content type {content_type}); the auth key may have expired"
            ));
        }
        Ok(bytes)
    }
}

/// Percent-encode a form value (application/x-www-form-urlencoded). The tile JSON is the
/// only value that needs it, and the unreserved set keeps the payload compact.
fn percent_encode(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char)
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

/// Recover the tile coordinates from a signed URL such as
/// https://jsapi-data3.amap.com/tile/26_10_26_00/v2/building_region_road_transit/pbf/2/13489_4559_14?auth_key=...
pub(crate) fn coord_from_signed_url(url: &str) -> Option<TileCoord> {
    let path = url.split('?').next()?;
    for segment in path.split('/') {
        let mut parts = segment.split('_');
        let x = match parts.next().and_then(|part| part.parse::<u32>().ok()) {
            Some(x) => x,
            None => continue,
        };
        let y = match parts.next().and_then(|part| part.parse::<u32>().ok()) {
            Some(y) => y,
            None => continue,
        };
        let z = match parts.next().and_then(|part| part.parse::<u32>().ok()) {
            Some(z) => z,
            None => continue,
        };
        if parts.next().is_some() {
            continue;
        }
        return Some(TileCoord { z, x, y });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_tile_coordinates_from_signed_urls() {
        assert_eq!(
            coord_from_signed_url(
                "https://jsapi-data3.amap.com/tile/26_10_26_00/v2/building_region_road_transit/pbf/2/13489_4559_14?auth_key=abc"
            ),
            Some(TileCoord {
                z: 14,
                x: 13489,
                y: 4559
            })
        );
        assert_eq!(
            coord_from_signed_url("https://jsapi-data1.amap.com/tile/26_10_26_00/v2/poi_region_road_transit/pbf/0/26978_9118_15"),
            Some(TileCoord {
                z: 15,
                x: 26978,
                y: 9118
            })
        );
    }

    #[test]
    fn form_values_are_percent_encoded() {
        assert_eq!(percent_encode("26_10_26_00"), "26_10_26_00");
        assert_eq!(
            percent_encode("{\"id\":\"1_2_14\"}"),
            "%7B%22id%22%3A%221_2_14%22%7D"
        );
    }

    #[test]
    fn ignores_urls_without_tile_coordinates() {
        assert_eq!(
            coord_from_signed_url("https://example.com/not-a-tile"),
            None
        );
        assert_eq!(coord_from_signed_url(""), None);
    }
}
