//! Decoder for the protobuf payload of an AMap web-map vector tile.
//!
//! An AMap tile response is a sequence of frames: a 4-byte big-endian length followed
//! by one gzip member. Each frame decompresses to a list of tile messages. Only the
//! BUILDING layers are decoded here; they hold one or more "same style" groups of
//! shape features, each with a zigzag-delta polygon, a height and sometimes a name.
//!
//! The coordinate transform replicates AMaps own tile math (which is equirectangular,
//! not Web Mercator) and yields GCJ-02 lon/lat, which the caller converts to WGS-84.

use std::io::Read;

use flate2::read::GzDecoder;

use crate::amap::protobuf::{read_fields, zigzag_values, Value};

/// AMap web-map zoom whose parent tiles carry building footprints.
pub const BUILDING_ZOOM: u32 = 14;

const LAYER_TYPE_BUILDING: u64 = 3;
const DEFAULT_MAIN_KEY: u32 = 55001;
const DEFAULT_SUB_KEY: u32 = 1;
const DEFAULT_RESOLUTION: u32 = 12;
const DEFAULT_HEIGHT: f64 = 6.0;
const DEGREE_MAX_COORD: f64 = 180.0;
const NDS_MAX_COORD: f64 = 2147483648.0;

/// A tile address in AMaps equirectangular web-map grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TileCoord {
    pub z: u32,
    pub x: u32,
    pub y: u32,
}

impl TileCoord {
    /// AMap request id and cache file stem: x_y_z.
    pub fn id(&self) -> String {
        format!("{}_{}_{}", self.x, self.y, self.z)
    }
}

/// One building footprint decoded from an AMap tile, in GCJ-02.
#[derive(Debug, Clone, PartialEq)]
pub struct AmapBuilding {
    pub main_key: u32,
    pub sub_key: u32,
    pub resolution: u32,
    /// Height in metres; AMap uses a value of 6 when it has no measured height.
    pub height_m: f64,
    pub name: Option<String>,
    pub name_zh: Option<String>,
    /// Outer ring as (lng, lat) GCJ-02 points, without an explicit closing point.
    pub ring_gcj: Vec<(f64, f64)>,
}

/// Decode a whole tile response into building footprints.
pub fn decode_tile_response(raw: &[u8]) -> Result<Vec<AmapBuilding>, String> {
    let frames = decode_frames(raw)?;
    let mut buildings = Vec::new();
    for frame in &frames {
        buildings.extend(decode_frame(frame)?);
    }
    Ok(buildings)
}

fn decode_frames(raw: &[u8]) -> Result<Vec<Vec<u8>>, String> {
    if raw.is_empty() {
        return Err("AMap tile response was empty".to_string());
    }
    let mut frames = Vec::new();
    let mut off = 0;
    while off < raw.len() {
        if off + 4 > raw.len() {
            return Err(format!("truncated AMap tile frame header at byte {off}"));
        }
        let len = u32::from_be_bytes([raw[off], raw[off + 1], raw[off + 2], raw[off + 3]]) as usize;
        if len == 0 {
            return Err(format!("empty AMap tile frame at byte {off}"));
        }
        let start = off + 4;
        if start + len > raw.len() {
            return Err(format!(
                "AMap tile frame at byte {off} runs past the response"
            ));
        }
        let mut decoder = GzDecoder::new(&raw[start..start + len]);
        let mut payload = Vec::new();
        decoder
            .read_to_end(&mut payload)
            .map_err(|e| format!("could not decompress AMap tile frame at byte {off}: {e}"))?;
        frames.push(payload);
        off = start + len;
    }
    Ok(frames)
}

fn decode_frame(frame: &[u8]) -> Result<Vec<AmapBuilding>, String> {
    let mut buildings = Vec::new();
    for field in read_fields(frame)? {
        if field.number == 1 {
            if let Value::Bytes(tile_bytes) = field.value {
                buildings.extend(decode_tile(tile_bytes)?);
            }
        }
    }
    Ok(buildings)
}

fn decode_tile(tile_bytes: &[u8]) -> Result<Vec<AmapBuilding>, String> {
    let mut layers = Vec::new();
    for field in read_fields(tile_bytes)? {
        if field.number == 4 {
            if let Value::Bytes(layer_bytes) = field.value {
                layers.push(layer_bytes);
            }
        }
    }
    let mut buildings = Vec::new();
    for layer_bytes in layers {
        buildings.extend(decode_layer(layer_bytes)?);
    }
    Ok(buildings)
}

fn decode_layer(layer_bytes: &[u8]) -> Result<Vec<AmapBuilding>, String> {
    let mut tile = TileCoord { z: 0, x: 0, y: 0 };
    let mut layer_type = 0u64;
    let mut body: Option<&[u8]> = None;
    for field in read_fields(layer_bytes)? {
        match (field.number, field.value) {
            (1, Value::Varint(value)) => tile.z = value as u32,
            (2, Value::Varint(value)) => tile.x = value as u32,
            (3, Value::Varint(value)) => tile.y = value as u32,
            (4, Value::Varint(value)) => layer_type = value,
            (5, Value::Bytes(value)) => body = Some(value),
            _ => {}
        }
    }
    if layer_type != LAYER_TYPE_BUILDING {
        return Ok(Vec::new());
    }
    let Some(body) = body else {
        return Ok(Vec::new());
    };
    decode_building_body(body, tile)
}

fn decode_building_body(body: &[u8], tile: TileCoord) -> Result<Vec<AmapBuilding>, String> {
    let mut buildings = Vec::new();
    for group_field in read_fields(body)? {
        if group_field.number != 1 {
            continue;
        }
        let Value::Bytes(group_bytes) = group_field.value else {
            continue;
        };
        let mut main_key = DEFAULT_MAIN_KEY;
        let mut sub_key = DEFAULT_SUB_KEY;
        let mut resolution = DEFAULT_RESOLUTION;
        let mut style: Option<&[u8]> = None;
        for field in read_fields(group_bytes)? {
            match (field.number, field.value) {
                (1, Value::Varint(value)) => main_key = value as u32,
                (2, Value::Varint(value)) => sub_key = value as u32,
                (3, Value::Varint(value)) => resolution = value as u32,
                (4, Value::Bytes(value)) => style = Some(value),
                _ => {}
            }
        }
        let Some(style) = style else {
            continue;
        };
        for feature_field in read_fields(style)? {
            if feature_field.number != 4 {
                continue;
            }
            let Value::Bytes(feature_bytes) = feature_field.value else {
                continue;
            };
            if let Some(building) =
                decode_shape_feature(feature_bytes, tile, main_key, sub_key, resolution)?
            {
                buildings.push(building);
            }
        }
    }
    Ok(buildings)
}

fn decode_shape_feature(
    feature_bytes: &[u8],
    tile: TileCoord,
    main_key: u32,
    sub_key: u32,
    resolution: u32,
) -> Result<Option<AmapBuilding>, String> {
    let mut polygon: Option<&[u8]> = None;
    let mut height_m = DEFAULT_HEIGHT;
    let mut name = None;
    let mut name_zh = None;
    for field in read_fields(feature_bytes)? {
        match (field.number, field.value) {
            (1, Value::Bytes(value)) => name = lang_name(value),
            (3, Value::Bytes(value)) => polygon = Some(value),
            (5, Value::Varint(value)) => height_m = value as f64,
            (9, Value::Bytes(value)) => name_zh = lang_name(value),
            _ => {}
        }
    }
    let Some(polygon) = polygon else {
        return Ok(None);
    };
    let values = zigzag_values(polygon)?;
    if values.len() < 6 {
        return Ok(None);
    }
    let mut ring_gcj = Vec::with_capacity(values.len() / 2);
    let mut inner_x = values[0];
    let mut inner_y = values[1];
    ring_gcj.push(tile_inner_to_lng_lat(tile, resolution, inner_x, inner_y));
    let mut index = 2;
    while index + 1 < values.len() {
        inner_x = inner_x.wrapping_add(values[index]);
        inner_y = inner_y.wrapping_add(values[index + 1]);
        ring_gcj.push(tile_inner_to_lng_lat(tile, resolution, inner_x, inner_y));
        index += 2;
    }
    Ok(Some(AmapBuilding {
        main_key,
        sub_key,
        resolution,
        height_m,
        name,
        name_zh,
        ring_gcj,
    }))
}

fn lang_name(lang_bytes: &[u8]) -> Option<String> {
    for field in read_fields(lang_bytes).ok()? {
        if field.number == 1 {
            if let Value::Bytes(name) = field.value {
                return std::str::from_utf8(name).ok().map(str::to_string);
            }
        }
    }
    None
}

fn world_size(level: u32) -> (f64, f64) {
    let r = 33i32 - level as i32;
    let ex = 2f64.powi(31) / 2f64.powi(r);
    let ey = 2f64.powi(30) / 2f64.powi(r);
    (2.0 * ex, 2.0 * ey)
}

fn tile_sw_coord(tile: TileCoord, resolution: u32) -> (f64, f64) {
    let (ex, ey) = world_size(tile.z + resolution);
    let n = 2f64.powi(tile.z as i32);
    (
        -ex / 2.0 + tile.x as f64 * ex / n,
        ey / 2.0 - (tile.y as f64 + 1.0) * ey / n,
    )
}

/// JavaScript ToInt32: truncate towards zero, then wrap modulo 2^32.
fn js_to_int32(value: f64) -> i32 {
    let wrapped = value.trunc().rem_euclid(4_294_967_296.0) as u32;
    if wrapped >= 2_147_483_648 {
        (wrapped as i64 - 4_294_967_296) as i32
    } else {
        wrapped as i32
    }
}

/// JavaScript signed left shift on a 32-bit integer; the shift count wraps modulo 32.
fn js_shl(value: f64, shift: i32) -> i64 {
    let count = shift.rem_euclid(32) as u32;
    (js_to_int32(value) << count) as i64
}

fn coord_to_degree(coord: i64) -> f64 {
    coord as f64 * DEGREE_MAX_COORD / NDS_MAX_COORD
}

fn tile_inner_to_lng_lat(
    tile: TileCoord,
    resolution: u32,
    inner_x: i64,
    inner_y: i64,
) -> (f64, f64) {
    let (sw_x, sw_y) = tile_sw_coord(tile, resolution);
    let shift = 33 - resolution as i32 - tile.z as i32;
    let lng = coord_to_degree(js_shl(inner_x as f64 + sw_x, shift));
    let lat = coord_to_degree(js_shl(inner_y as f64 + sw_y, shift));
    (lng, lat)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One real z14 building tile from 2026-10-26, covering Tiananmen Square.
    const FIXTURE: &[u8] = include_bytes!("testdata/tile_z14_13489_4559.bin");

    fn fixture_buildings() -> Vec<AmapBuilding> {
        decode_tile_response(FIXTURE).unwrap()
    }

    #[test]
    fn decompresses_the_fixture_frame() {
        let frames = decode_frames(FIXTURE).unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].len(), 43310);
    }

    #[test]
    fn fixture_has_the_expected_footprints() {
        let buildings = fixture_buildings();
        assert_eq!(buildings.len(), 746);
        assert!(
            buildings.iter().all(|b| b.main_key == 55001),
            "main keys: {:?}",
            buildings
                .iter()
                .map(|b| b.main_key)
                .collect::<std::collections::BTreeSet<_>>()
        );
        assert!(buildings.iter().all(|b| b.resolution == 18));
        let heights: Vec<f64> = buildings.iter().map(|b| b.height_m).collect();
        let min = heights.iter().copied().fold(f64::INFINITY, f64::min);
        let max = heights.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert_eq!(min, 4.0);
        assert_eq!(max, 80.0);
        let (min_lng, max_lng, min_lat, max_lat) = buildings.iter().fold(
            (
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
            ),
            |(min_lng, max_lng, min_lat, max_lat), b| {
                b.ring_gcj.iter().fold(
                    (min_lng, max_lng, min_lat, max_lat),
                    |(min_lng, max_lng, min_lat, max_lat), &(lng, lat)| {
                        (
                            min_lng.min(lng),
                            max_lng.max(lng),
                            min_lat.min(lat),
                            max_lat.max(lat),
                        )
                    },
                )
            },
        );
        assert!((min_lng - 116.38916).abs() < 0.001, "{min_lng}");
        assert!((max_lng - 116.41113).abs() < 0.001, "{max_lng}");
        assert!((min_lat - 39.90234).abs() < 0.001, "{min_lat}");
        assert!((max_lat - 39.91333).abs() < 0.001, "{max_lat}");
        // This tile carries no names at all.
        assert!(buildings
            .iter()
            .all(|b| b.name.is_none() && b.name_zh.is_none()));
        // First feature of the first layer, checked against the JavaScript decoder.
        let first = &buildings[0];
        assert_eq!(first.sub_key, 9);
        assert_eq!(first.height_m, 20.0);
        assert_eq!(first.ring_gcj.len(), 5);
        let (lng, lat) = first.ring_gcj[0];
        assert!((lng - 116.39422592706978).abs() < 1e-6, "{lng}");
        assert!((lat - 39.90234375).abs() < 1e-6, "{lat}");
    }

    #[test]
    fn polygon_points_are_cumulative_deltas() {
        // One feature with a 3-point ring: absolute (10, 20), then deltas (3, 4) and (5, -2),
        // zigzag-encoded: 20, 40, 6, 8, 10, 3.
        let feature = [
            0x1a, 0x06, 0x14, 0x28, 0x06, 0x08, 0x0a, 0x03, // field 3: polygon bytes
            0x28, 0x14, // field 5: height 20
        ];
        let tile = TileCoord {
            z: 15,
            x: 26978,
            y: 9118,
        };
        let building = decode_shape_feature(&feature, tile, 55001, 6, 18)
            .unwrap()
            .unwrap();
        assert_eq!(building.height_m, 20.0);
        assert_eq!(building.ring_gcj.len(), 3);
        let expected = [
            tile_inner_to_lng_lat(tile, 18, 10, 20),
            tile_inner_to_lng_lat(tile, 18, 13, 24),
            tile_inner_to_lng_lat(tile, 18, 18, 22),
        ];
        assert_eq!(building.ring_gcj, expected.to_vec());
    }

    #[test]
    fn rejects_malformed_tile_responses() {
        assert_eq!(
            decode_tile_response(&[]).unwrap_err(),
            "AMap tile response was empty"
        );
        assert!(decode_tile_response(&[0, 0, 0]).is_err()); // truncated header
        assert!(decode_tile_response(&[0, 0, 0, 1]).is_err()); // frame past response
        assert!(decode_tile_response(&[0, 0, 0, 1, 0]).is_err()); // corrupt gzip
        assert!(decode_tile_response(&[0, 0, 0, 0]).is_err()); // empty frame
    }
}
