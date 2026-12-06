//! AMap (高德地图) building-footprint enrichment for generation runs.
//!
//! The generator's base geometry is OpenStreetMap, optionally enriched by Overture. AMap
//! carries much fresher building footprints for China than either source, and its web map
//! serves them as vector tiles through the same keyless endpoint the public site uses. This
//! module fetches the z14 building tiles covering the requested bbox, decodes their custom
//! protobuf payload, converts GCJ-02 to WGS-84, and turns each footprint into a
//! ProcessedWay tagged building=yes (plus source=amap, a height when AMap has one, and the
//! name when the tile carries it).
//!
//! AMap is an enrichment layer, not a replacement: OSM and Overture keep priority, and
//! anything that already exists there is skipped by the same centroid rule used for
//! Overture. Without a network, with the feature disabled (the default) or with a tile
//! budget overrun, the run simply continues with OSM data.
//!
//! See docs/amap-data.md for the protocol, coordinate handling, licensing and caveats.

mod cache;
mod client;
mod decode;
mod gcj;
mod protobuf;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use crate::args::AmapMode;
use crate::coordinate_system::geographic::{LLBBox, LLPoint};
use crate::osm_parser::{ProcessedElement, ProcessedNode, ProcessedWay};
use crate::projection::ProjectionSpec;

/// Most z14 AMap tiles one run may download; a larger area goes without AMap data.
pub const DEFAULT_MAX_TILES: u32 = 64;

/// Marks synthetic AMap footprints; distinct from the Overture id high bit so passes that
/// recognise Overture ids do not mistake these for Overture buildings.
pub const AMAP_ID_HIGH_BIT: u64 = 0x4000_0000_0000_0000;

/// How wide a bbox is padded before AMap tiles are selected, in degrees. AMap coordinates
/// are GCJ-02 while the bbox is WGS-84, and the offset is up to about 0.007 degrees east and
/// 0.002 degrees north, so one z14 tile of margin keeps the whole bbox covered.
const GCJ_PADDING_DEGREES: f64 = 0.01;

/// Everything the AMap enrichment needs from the CLI.
#[derive(Debug, Clone)]
pub struct AmapOptions {
    pub mode: AmapMode,
    /// A user-supplied web-map key; the embedded public key is used when this is None.
    pub web_key: Option<String>,
    pub cache_dir: Option<PathBuf>,
    pub max_tiles: u32,
    pub debug: bool,
}

impl AmapOptions {
    pub fn from_args(args: &crate::args::Args) -> Self {
        Self {
            mode: args.amap_data,
            web_key: args.amap_key.clone(),
            cache_dir: args.amap_cache_dir.clone(),
            max_tiles: args.amap_max_tiles,
            debug: args.debug,
        }
    }

    pub fn enabled(&self) -> bool {
        self.mode != AmapMode::Off
    }

    fn web_key(&self) -> &str {
        self.web_key
            .as_deref()
            .map(str::trim)
            .filter(|key| !key.is_empty())
            .unwrap_or(client::DEFAULT_WEB_KEY)
    }

    fn cache_root(&self) -> PathBuf {
        self.cache_dir
            .clone()
            .unwrap_or_else(|| crate::elevation::cache::get_cache_dir("amap"))
    }
}

/// What an AMap fetch produced, including enough statistics to explain it.
#[derive(Debug, Default)]
pub struct AmapData {
    pub elements: Vec<ProcessedElement>,
    pub buildings_decoded: usize,
    pub tiles_fetched: usize,
    pub tiles_cached: usize,
    pub tiles_failed: usize,
    pub version: String,
}

/// How many AMap footprints the merge added and skipped.
#[derive(Debug, Default, Clone, Copy)]
pub struct MergeStats {
    pub added: usize,
    pub overlapping: usize,
}

/// Fetch and convert AMap footprints for the bbox. Network failures are warnings: the
/// returned data is empty and the run continues with OSM/Overture data.
pub fn fetch_amap_buildings(
    bbox: &LLBBox,
    projection: &ProjectionSpec,
    options: &AmapOptions,
) -> AmapData {
    let mut data = AmapData::default();
    if !options.enabled() {
        return data;
    }
    // Auto only touches mainland China; the tiles do not cover anything else.
    if options.mode == AmapMode::Auto && !bbox_in_mainland_china(bbox) {
        if options.debug {
            println!("  AMap data skipped: the bbox is outside mainland China");
        }
        return data;
    }
    if crate::net::offline() {
        println!(
            "Warning: AMap data is unavailable in offline mode; continuing with OpenStreetMap data."
        );
        return data;
    }

    let tile_bbox = padded_for_gcj_offset(bbox);
    let tiles = match tiles_for_bbox(&tile_bbox, options.max_tiles) {
        Ok(tiles) => tiles,
        Err(error) => {
            println!("Warning: {error}; continuing without AMap data.");
            return data;
        }
    };
    if tiles.is_empty() {
        return data;
    }

    let client = match client::AmapClient::new(options.web_key()) {
        Ok(client) => client,
        Err(error) => {
            println!("Warning: {error}; continuing without AMap data.");
            return data;
        }
    };
    let mut version = match client.version() {
        Ok(version) => version,
        Err(error) => {
            println!("Warning: {error}; continuing without AMap data.");
            return data;
        }
    };
    let cache = cache::TileCache::new(options.cache_root());

    let mut buildings: Vec<decode::AmapBuilding> = Vec::new();
    for chunk in tiles.chunks(client::TILES_PER_REQUEST) {
        let urls = match client.tile_urls(&version, chunk) {
            Ok(urls) => urls,
            Err(client::TileUrlsError::StaleVersion(info)) => {
                if options.debug {
                    println!("  AMap tile version changed ({info}); refreshing it");
                }
                version = match client.version() {
                    Ok(version) => version,
                    Err(error) => {
                        println!("Warning: {error}; continuing without AMap data.");
                        return data;
                    }
                };
                match client.tile_urls(&version, chunk) {
                    Ok(urls) => urls,
                    Err(error) => {
                        data.tiles_failed += chunk.len();
                        if options.debug {
                            println!("Warning: AMap tile request failed: {}", error.message());
                        }
                        continue;
                    }
                }
            }
            Err(error) => {
                data.tiles_failed += chunk.len();
                if options.debug {
                    println!("Warning: AMap tile request failed: {}", error.message());
                }
                continue;
            }
        };
        data.version = version.clone();
        if urls.len() < chunk.len() {
            data.tiles_failed += chunk.len() - urls.len();
        }
        for (tile, url) in urls {
            let bytes = if let Some(bytes) = cache.read(&version, tile) {
                data.tiles_cached += 1;
                bytes
            } else {
                match client.download(&url) {
                    Ok(bytes) => {
                        data.tiles_fetched += 1;
                        if let Err(error) = cache.write(&version, tile, &bytes) {
                            if options.debug {
                                println!("Warning: {error}");
                            }
                        }
                        bytes
                    }
                    Err(error) => {
                        data.tiles_failed += 1;
                        if options.debug {
                            println!("Warning: {error}");
                        }
                        continue;
                    }
                }
            };
            match decode::decode_tile_response(&bytes) {
                Ok(mut decoded) => buildings.append(&mut decoded),
                Err(error) => {
                    data.tiles_failed += 1;
                    if options.debug {
                        println!("Warning: {error}");
                    }
                }
            }
        }
    }
    data.buildings_decoded = buildings.len();
    if buildings.is_empty() {
        if options.debug {
            println!("  AMap: no building footprints decoded for this area");
        }
        return data;
    }

    match buildings_to_elements(&buildings, bbox, projection, options.debug) {
        Ok(elements) => data.elements = elements,
        Err(error) => {
            println!("Warning: could not convert AMap footprints: {error}; continuing without AMap data.");
        }
    }
    if data.elements.is_empty() {
        println!(
            "Warning: none of the {} AMap footprints covered the requested area; continuing without AMap data.",
            data.buildings_decoded
        );
    }
    data
}

/// Merge AMap footprints into the parsed elements, keeping what OSM/Overture already maps.
pub fn merge_into(
    parsed_elements: &mut Vec<ProcessedElement>,
    amap_elements: Vec<ProcessedElement>,
) -> MergeStats {
    if amap_elements.is_empty() {
        return MergeStats::default();
    }
    let total = amap_elements.len();
    let kept = crate::overture::deduplicate_against_osm(amap_elements, parsed_elements.as_slice());
    let stats = MergeStats {
        added: kept.len(),
        overlapping: total - kept.len(),
    };
    parsed_elements.extend(kept);
    stats
}

fn bbox_in_mainland_china(bbox: &LLBBox) -> bool {
    bbox.min().lng() >= 72.004
        && bbox.max().lng() <= 137.8347
        && bbox.min().lat() >= 0.8293
        && bbox.max().lat() <= 55.8271
}

fn padded_for_gcj_offset(bbox: &LLBBox) -> LLBBox {
    LLBBox::new(
        bbox.min().lat() - GCJ_PADDING_DEGREES,
        bbox.min().lng() - GCJ_PADDING_DEGREES,
        bbox.max().lat() + GCJ_PADDING_DEGREES,
        bbox.max().lng() + GCJ_PADDING_DEGREES,
    )
    .unwrap_or(*bbox)
}

/// All z14 tiles intersecting the bbox, or an error when that exceeds the tile budget.
fn tiles_for_bbox(bbox: &LLBBox, max_tiles: u32) -> Result<Vec<decode::TileCoord>, String> {
    let n = 1u32 << decode::BUILDING_ZOOM;
    let n_f = n as f64;
    let lng_to_x = |lng: f64| {
        (((lng + 180.0) / 360.0) * n_f)
            .floor()
            .clamp(0.0, (n - 1) as f64) as u32
    };
    let lat_to_y = |lat: f64| {
        (((90.0 - lat) / 180.0) * n_f)
            .floor()
            .clamp(0.0, (n - 1) as f64) as u32
    };
    let x_min = lng_to_x(bbox.min().lng());
    let x_max = lng_to_x(bbox.max().lng());
    let y_min = lat_to_y(bbox.max().lat());
    let y_max = lat_to_y(bbox.min().lat());
    let count = (x_max - x_min + 1).saturating_mul(y_max - y_min + 1);
    if count > max_tiles {
        return Err(format!(
            "the requested area covers {count} AMap z14 tiles, which exceeds the limit of {max_tiles} (raise --amap-max-tiles if you really want that many downloads)"
        ));
    }
    let mut tiles = Vec::with_capacity(count as usize);
    for y in y_min..=y_max {
        for x in x_min..=x_max {
            tiles.push(decode::TileCoord {
                z: decode::BUILDING_ZOOM,
                x,
                y,
            });
        }
    }
    Ok(tiles)
}

fn buildings_to_elements(
    buildings: &[decode::AmapBuilding],
    bbox: &LLBBox,
    projection: &ProjectionSpec,
    debug: bool,
) -> Result<Vec<ProcessedElement>, String> {
    let (transformer, xzbbox) = projection.transformer(bbox)?;
    let clip_bbox = projection.clip_bbox(&xzbbox);
    let mut seen: HashSet<Vec<(i32, i32)>> = HashSet::new();
    let mut elements = Vec::new();
    let mut skipped_small = 0usize;
    let mut skipped_duplicate = 0usize;

    for building in buildings {
        if building.ring_gcj.len() < 3 {
            skipped_small += 1;
            continue;
        }
        let mut ring = Vec::with_capacity(building.ring_gcj.len());
        let mut invalid = false;
        for &(lng, lat) in &building.ring_gcj {
            let (w_lat, w_lng) = gcj::gcj02_to_wgs84(lat, lng);
            match LLPoint::new(w_lat, w_lng) {
                Ok(point) => ring.push(point),
                Err(_) => {
                    invalid = true;
                    break;
                }
            }
        }
        if invalid {
            skipped_small += 1;
            continue;
        }

        let base_id = amap_building_id(building);
        let mut nodes: Vec<ProcessedNode> = ring
            .iter()
            .enumerate()
            .map(|(index, point)| {
                let xz = transformer.transform_point(*point);
                ProcessedNode {
                    id: base_id.wrapping_add(index as u64),
                    tags: HashMap::new(),
                    x: xz.x,
                    z: xz.z,
                }
            })
            .collect();
        let unique: HashSet<(i32, i32)> = nodes.iter().map(|node| (node.x, node.z)).collect();
        if unique.len() < 3 {
            skipped_small += 1;
            continue;
        }
        // The generator expects closed rings for buildings; AMap does not always close them.
        let (first_x, first_z) = (nodes[0].x, nodes[0].z);
        if let Some(last) = nodes.last() {
            if last.x != first_x || last.z != first_z {
                nodes.push(ProcessedNode {
                    id: base_id.wrapping_add(nodes.len() as u64),
                    tags: HashMap::new(),
                    x: first_x,
                    z: first_z,
                });
            }
        }

        let clipped = crate::clipping::clip_way_to_bbox_owned(nodes, &clip_bbox);
        if clipped.len() < 4 || ring_area2(&clipped).abs() <= 1 {
            skipped_small += 1;
            continue;
        }
        let key: Vec<(i32, i32)> = clipped.iter().map(|node| (node.x, node.z)).collect();
        if !seen.insert(key) {
            skipped_duplicate += 1;
            continue;
        }
        elements.push(ProcessedElement::Way(ProcessedWay {
            id: base_id,
            nodes: clipped,
            tags: building_tags(building),
        }));
    }

    if debug {
        println!(
            "  AMap: {} footprints into {} buildings ({} clipped away, {} duplicates)",
            buildings.len(),
            elements.len(),
            skipped_small,
            skipped_duplicate
        );
    }
    Ok(elements)
}

fn building_tags(building: &decode::AmapBuilding) -> HashMap<String, String> {
    let mut tags = HashMap::new();
    tags.insert("building".to_string(), "yes".to_string());
    tags.insert("source".to_string(), "amap".to_string());
    if building.height_m >= 10.0 {
        tags.insert("height".to_string(), format!("{:.1}", building.height_m));
    }
    if let Some(name) = building
        .name_zh
        .as_deref()
        .or(building.name.as_deref())
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        tags.insert("name".to_string(), name.to_string());
        tags.insert("name:zh".to_string(), name.to_string());
    }
    tags
}

/// Stable synthetic id: FNV-1a over the style group and the first few vertices, with the
/// AMap high bit set.
fn amap_building_id(building: &decode::AmapBuilding) -> u64 {
    const FNV_OFFSET: u64 = 0xcbf29ce484222325;
    const FNV_PRIME: u64 = 0x100000001b3;
    let mut hash = FNV_OFFSET;
    for value in [
        building.main_key as u64,
        building.sub_key as u64,
        building.resolution as u64,
    ] {
        hash ^= value;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    for &(lng, lat) in building.ring_gcj.iter().take(4) {
        hash ^= (lng * 10_000_000.0).round() as i64 as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
        hash ^= (lat * 10_000_000.0).round() as i64 as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    AMAP_ID_HIGH_BIT | hash
}

/// Twice the signed area of a closed ring of block coordinates.
fn ring_area2(nodes: &[ProcessedNode]) -> i64 {
    let mut sum = 0i64;
    for pair in nodes.windows(2) {
        sum += pair[0].x as i64 * pair[1].z as i64 - pair[1].x as i64 * pair[0].z as i64;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &[u8] = include_bytes!("testdata/tile_z14_13489_4559.bin");

    fn test_projection() -> ProjectionSpec {
        ProjectionSpec::local(1.0)
    }

    fn building_way(id: u64, corners: &[(i32, i32)]) -> ProcessedElement {
        let nodes = corners
            .iter()
            .map(|&(x, z)| ProcessedNode {
                id,
                tags: HashMap::new(),
                x,
                z,
            })
            .collect();
        ProcessedElement::Way(ProcessedWay {
            id,
            nodes,
            tags: HashMap::from([("building".to_string(), "yes".to_string())]),
        })
    }

    #[test]
    fn beijing_bbox_maps_to_the_expected_tile() {
        let bbox = LLBBox::new(39.9025, 116.3893, 39.9130, 116.4108).unwrap();
        let tiles = tiles_for_bbox(&bbox, 16).unwrap();
        assert_eq!(
            tiles,
            vec![decode::TileCoord {
                z: 14,
                x: 13489,
                y: 4559
            }]
        );
    }

    #[test]
    fn oversized_bbox_is_refused() {
        let bbox = LLBBox::new(39.0, 116.0, 40.0, 117.0).unwrap();
        let error = tiles_for_bbox(&bbox, 64).unwrap_err();
        assert!(error.contains("exceeds the limit of 64"), "{error}");
    }

    #[test]
    fn mode_off_and_outside_china_fetch_nothing() {
        let projection = test_projection();
        let beijing = LLBBox::new(39.90, 116.38, 39.92, 116.42).unwrap();
        let off = AmapOptions {
            mode: AmapMode::Off,
            web_key: None,
            cache_dir: None,
            max_tiles: 8,
            debug: false,
        };
        assert!(fetch_amap_buildings(&beijing, &projection, &off)
            .elements
            .is_empty());

        let london = LLBBox::new(51.4, -0.2, 51.6, -0.1).unwrap();
        let auto = AmapOptions {
            mode: AmapMode::Auto,
            web_key: None,
            cache_dir: None,
            max_tiles: 8,
            debug: false,
        };
        let data = fetch_amap_buildings(&london, &projection, &auto);
        assert!(data.elements.is_empty());
        assert_eq!(data.buildings_decoded, 0);
    }

    #[test]
    fn fixture_footprints_become_closed_building_ways() {
        let buildings = decode::decode_tile_response(FIXTURE).unwrap();
        let bbox = LLBBox::new(39.898, 116.380, 39.914, 116.408).unwrap();
        let elements = buildings_to_elements(&buildings, &bbox, &test_projection(), false).unwrap();
        assert!(
            elements.len() >= 740,
            "only {} of 746 footprints survived conversion",
            elements.len()
        );
        for element in &elements {
            let ProcessedElement::Way(way) = element else {
                panic!("AMap footprints must become ways");
            };
            assert!(way.id & AMAP_ID_HIGH_BIT != 0);
            assert_eq!(way.tags.get("building").map(String::as_str), Some("yes"));
            assert_eq!(way.tags.get("source").map(String::as_str), Some("amap"));
            assert!(way.nodes.len() > 3);
            let first = way.nodes.first().unwrap();
            let last = way.nodes.last().unwrap();
            assert_eq!((first.x, first.z), (last.x, last.z), "ring not closed");
            if let Some(height) = way.tags.get("height") {
                assert!(height.parse::<f64>().unwrap() >= 10.0);
            }
            assert!(!way.tags.contains_key("name"), "this tile has no names");
        }
    }

    #[test]
    fn merge_keeps_only_unmapped_amap_footprints() {
        let mut parsed = vec![building_way(1, &[(0, 0), (10, 0), (10, 10), (0, 0)])];
        let overlapping = building_way(AMAP_ID_HIGH_BIT | 2, &[(2, 2), (4, 2), (4, 4), (2, 2)]);
        let disjoint = building_way(
            AMAP_ID_HIGH_BIT | 3,
            &[(20, 20), (24, 20), (24, 24), (20, 20)],
        );
        let stats = merge_into(&mut parsed, vec![overlapping, disjoint]);
        assert_eq!(stats.added, 1);
        assert_eq!(stats.overlapping, 1);
        assert_eq!(parsed.len(), 2);

        let stats = merge_into(&mut parsed, Vec::new());
        assert_eq!(stats.added, 0);
        assert_eq!(parsed.len(), 2);
    }

    #[test]
    fn gcj_padding_covers_the_offset() {
        let bbox = LLBBox::new(39.90, 116.38, 39.92, 116.42).unwrap();
        let padded = padded_for_gcj_offset(&bbox);
        assert!(padded.min().lat() < bbox.min().lat());
        assert!(padded.max().lng() > bbox.max().lng());
    }

    #[test]
    fn ring_area_is_signed_and_matches_squares() {
        let square = [(0, 0), (10, 0), (10, 10), (0, 10), (0, 0)]
            .iter()
            .map(|&(x, z)| ProcessedNode {
                id: 1,
                tags: HashMap::new(),
                x,
                z,
            })
            .collect::<Vec<_>>();
        assert_eq!(ring_area2(&square), 200);
    }
}
