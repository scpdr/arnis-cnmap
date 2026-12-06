//! Civil infrastructure: dams, weirs, levees, cooling towers and control towers.
//!
//! These are the large engineering works that OSM maps as areas or lines but
//! that are not building footprints: waterway=dam|weir,
//! man_made=dam|embankment|dyke|levee|cooling_tower and aeroway=control_tower.
//! The generic handlers either skipped them (dams and weirs fell through the
//! channel filter) or drew a single generic shape. This module builds
//! recognizable, material-correct geometry instead:
//!
//! * a concrete gravity dam: vertical upstream face, wide crest road with
//!   parapets and lamps, stepped downstream face, a central spillway notch with
//!   piers, gates and a deck bridge, upstream outlet towers and (for very long
//!   dams) a pair of powerhouse halls at the downstream toe;
//! * an earth/rock-fill dam: a wider trapezoid with a grass top and gravel
//!   crest path;
//! * a weir: low concrete wall with sluice piers and a downstream apron;
//! * an embankment/levee: a grass-capped trapezoid along the mapped line, stone
//!   revetted on the water side;
//! * a cooling tower: a hollow hyperboloid shell of concrete;
//! * an airport control tower: concrete shaft, glazed cab and antenna.
//!
//! Routing happens at the existing call sites in waterways, man_made and
//! highways. Every generator is deterministic and clips its work to the editor
//! bounds, so tiled generation produces the same structure from every tile it
//! touches.

use std::collections::HashMap;

use crate::block_definitions::*;
use crate::mapillary::geometry::parse_length_m;
use crate::osm_parser::{ProcessedElement, ProcessedNode, ProcessedWay};
use crate::world_editor::{world_max_y, WorldEditor};

/// Shortest mapped crest (blocks) that is built as a large structure.
const CIVIL_MIN_CREST_BLOCKS: f64 = 24.0;
/// Spillway half-width as a fraction of the crest length.
const SPILL_FRACTION: f64 = 0.105;
const SPILL_HALF_MIN: f64 = 6.0;
const SPILL_HALF_MAX: f64 = 160.0;
/// Gate pier spacing along the spillway, in blocks.
const SPILL_BAY_PERIOD: f64 = 12.0;
/// Outlet towers are built from this dam height upwards.
const OUTLET_TOWER_MIN_HEIGHT: i32 = 20;
/// Powerhouse halls are built on dams at least this long.
const POWERHOUSE_MIN_CREST_BLOCKS: f64 = 800.0;
/// Cooling tower height in metres when the tag is missing.
const COOLING_TOWER_DEFAULT_M: f64 = 80.0;
/// Control tower height in metres when the tag is missing.
const CONTROL_TOWER_DEFAULT_M: f64 = 40.0;

// ---------------------------------------------------------------------------
// Entry points (called from the element dispatch hooks)
// ---------------------------------------------------------------------------

/// Builds waterway=dam and waterway=weir geometry. Returns true when the way
/// was claimed, so the generic channel writer is skipped.
pub fn generate_waterway_civil(editor: &mut WorldEditor, way: &ProcessedWay, scale: f64) -> bool {
    match way.tags.get("waterway").map(String::as_str) {
        Some("dam") => {
            generate_dam(editor, way, scale);
            true
        }
        Some("weir") => {
            generate_weir(editor, way, scale);
            true
        }
        _ => false,
    }
}

/// Builds man_made=dam|embankment|dyke|levee|cooling_tower way geometry.
pub fn generate_man_made_civil(
    editor: &mut WorldEditor,
    element: &ProcessedElement,
    scale: f64,
) -> bool {
    let ProcessedElement::Way(way) = element else {
        return false;
    };
    match way.tags.get("man_made").map(String::as_str) {
        Some("dam") => {
            generate_dam(editor, way, scale);
            true
        }
        Some("embankment" | "dyke" | "levee") => {
            generate_embankment(editor, way, scale);
            true
        }
        Some("cooling_tower") => {
            let (x, z) = way_centroid(way);
            generate_cooling_tower(editor, x, z, &way.tags, scale);
            true
        }
        _ => false,
    }
}

/// Builds man_made=cooling_tower nodes.
pub fn generate_man_made_node_civil(
    editor: &mut WorldEditor,
    node: &ProcessedNode,
    scale: f64,
) -> bool {
    match node.tags.get("man_made").map(String::as_str) {
        Some("cooling_tower") => {
            generate_cooling_tower(editor, node.x, node.z, &node.tags, scale);
            true
        }
        _ => false,
    }
}

/// Builds aeroway=control_tower way/area geometry.
pub fn generate_aeroway_civil(editor: &mut WorldEditor, way: &ProcessedWay, scale: f64) -> bool {
    match way.tags.get("aeroway").map(String::as_str) {
        Some("control_tower") => {
            generate_control_tower(editor, way, scale);
            true
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// Geometry helpers
// ---------------------------------------------------------------------------

/// Consecutive duplicate vertices removed (rings keep their closing vertex).
fn dedupe_points(nodes: &[ProcessedNode]) -> Vec<(f64, f64)> {
    let mut points: Vec<(f64, f64)> = Vec::with_capacity(nodes.len());
    for node in nodes {
        let point = (node.x as f64, node.z as f64);
        if points.last().is_none_or(|last| *last != point) {
            points.push(point);
        }
    }
    points
}

/// Signed area of a closed ring.
fn ring_area(points: &[(f64, f64)]) -> f64 {
    let n = points.len();
    if n < 3 {
        return 0.0;
    }
    let mut area2 = 0.0;
    for i in 0..n {
        let (x0, z0) = points[i];
        let (x1, z1) = points[(i + 1) % n];
        area2 += x0 * z1 - x1 * z0;
    }
    area2 * 0.5
}

/// Area-weighted centroid of a closed ring.
fn ring_centroid(points: &[(f64, f64)]) -> Option<(f64, f64)> {
    let n = points.len();
    if n < 3 {
        return None;
    }
    let mut area2 = 0.0;
    let mut cx = 0.0;
    let mut cz = 0.0;
    for i in 0..n {
        let (x0, z0) = points[i];
        let (x1, z1) = points[(i + 1) % n];
        let cross = x0 * z1 - x1 * z0;
        area2 += cross;
        cx += (x0 + x1) * cross;
        cz += (z0 + z1) * cross;
    }
    if area2.abs() < 1.0 {
        return None;
    }
    Some((cx / (3.0 * area2), cz / (3.0 * area2)))
}

/// A straight crest line through a mapped dam, weir or embankment.
///
/// u runs along the crest, v points towards the dam body (downstream for a dam
/// whose upstream face is on the opposite side). a_min and a_max bound the
/// crest stations that are inside the mapped footprint.
#[derive(Clone, Copy, Debug)]
struct CrestLine {
    ox: f64,
    oz: f64,
    ux: f64,
    uz: f64,
    vx: f64,
    vz: f64,
    a_min: f64,
    a_max: f64,
    /// Footprint area divided by crest length: the average body width.
    mean_width: Option<f64>,
    closed: bool,
}

impl CrestLine {
    fn length(&self) -> f64 {
        self.a_max - self.a_min
    }

    fn project(&self, x: i32, z: i32) -> (f64, f64) {
        let dx = x as f64 - self.ox;
        let dz = z as f64 - self.oz;
        (dx * self.ux + dz * self.uz, dx * self.vx + dz * self.vz)
    }

    fn point(&self, a: f64, t: f64) -> (i32, i32) {
        (
            (self.ox + a * self.ux + t * self.vx).round() as i32,
            (self.oz + a * self.uz + t * self.vz).round() as i32,
        )
    }

    fn quad(&self, a0: f64, a1: f64, t0: f64, t1: f64) -> (i32, i32, i32, i32) {
        let mut min_x = i32::MAX;
        let mut min_z = i32::MAX;
        let mut max_x = i32::MIN;
        let mut max_z = i32::MIN;
        for a in [a0, a1] {
            for t in [t0, t1] {
                let (x, z) = self.point(a, t);
                min_x = min_x.min(x);
                min_z = min_z.min(z);
                max_x = max_x.max(x);
                max_z = max_z.max(z);
            }
        }
        (min_x, min_z, max_x, max_z)
    }
}

/// The world-space rectangle of a crest quad, clipped to the editor bounds.
fn clipped_quad(
    editor: &WorldEditor,
    crest: &CrestLine,
    a0: f64,
    a1: f64,
    t0: f64,
    t1: f64,
) -> Option<(i32, i32, i32, i32)> {
    let (qx0, qz0, qx1, qz1) = crest.quad(a0, a1, t0, t1);
    let (bx0, bz0, bx1, bz1) = editor.bounds();
    let x0 = qx0.max(bx0);
    let z0 = qz0.max(bz0);
    let x1 = qx1.min(bx1);
    let z1 = qz1.min(bz1);
    if x0 > x1 || z0 > z1 {
        None
    } else {
        Some((x0, z0, x1, z1))
    }
}

/// Detects the crest line of a mapped dam/weir/embankment.
///
/// For a closed footprint the crest is the longest boundary edge extended in
/// both directions until it leaves the polygon (this is how the straight Three
/// Gorges Dam is mapped) and the body side is the side of the polygon centroid.
/// For an open way the crest is its chord, or the longer bounding-box axis when
/// the way is short.
fn crest_from_polyline(nodes: &[ProcessedNode]) -> Option<CrestLine> {
    let mut points = dedupe_points(nodes);
    if points.len() < 2 {
        return None;
    }
    let closed = points.len() >= 3 && points[0] == points[points.len() - 1];
    if closed {
        points.pop();
    }
    if closed && points.len() < 3 {
        return None;
    }
    if closed {
        let n = points.len();
        let mut best_index = 0usize;
        let mut best_len = 0.0f64;
        for i in 0..n {
            let (x0, z0) = points[i];
            let (x1, z1) = points[(i + 1) % n];
            let len = ((x1 - x0).powi(2) + (z1 - z0).powi(2)).sqrt();
            if len > best_len {
                best_len = len;
                best_index = i;
            }
        }
        if best_len < CIVIL_MIN_CREST_BLOCKS {
            return None;
        }
        let (px, pz) = points[best_index];
        let (qx, qz) = points[(best_index + 1) % n];
        let ux = (qx - px) / best_len;
        let uz = (qz - pz) / best_len;
        let (vx0, vz0) = (-uz, ux);
        let side = match ring_centroid(&points) {
            Some((cx, cz)) => {
                let b = (cx - px) * vx0 + (cz - pz) * vz0;
                if b >= 0.0 {
                    1.0
                } else {
                    -1.0
                }
            }
            None => 1.0,
        };
        let (vx, vz) = (vx0 * side, vz0 * side);
        let mut a_min = f64::MAX;
        let mut a_max = f64::MIN;
        for &(x, z) in &points {
            let a = (x - px) * ux + (z - pz) * uz;
            a_min = a_min.min(a);
            a_max = a_max.max(a);
        }
        if a_max - a_min < CIVIL_MIN_CREST_BLOCKS {
            return None;
        }
        let mean_width = ring_area(&points).abs() / (a_max - a_min);
        return Some(CrestLine {
            ox: px,
            oz: pz,
            ux,
            uz,
            vx,
            vz,
            a_min,
            a_max,
            mean_width: Some(mean_width),
            closed: true,
        });
    }

    // Open polyline: the chord is the crest; fall back to the longer bounding
    // box axis for short or folded ways.
    let (fx, fz) = points[0];
    let (lx, lz) = points[points.len() - 1];
    let dx = lx - fx;
    let dz = lz - fz;
    let chord = (dx * dx + dz * dz).sqrt();
    let (ox, oz, ux, uz) = if chord >= CIVIL_MIN_CREST_BLOCKS {
        (fx, fz, dx / chord, dz / chord)
    } else {
        let mut min_x = f64::MAX;
        let mut min_z = f64::MAX;
        let mut max_x = f64::MIN;
        let mut max_z = f64::MIN;
        for &(x, z) in &points {
            min_x = min_x.min(x);
            min_z = min_z.min(z);
            max_x = max_x.max(x);
            max_z = max_z.max(z);
        }
        let extent_x = max_x - min_x;
        let extent_z = max_z - min_z;
        if extent_x >= extent_z && extent_x >= CIVIL_MIN_CREST_BLOCKS {
            (min_x, min_z, 1.0, 0.0)
        } else if extent_z >= CIVIL_MIN_CREST_BLOCKS {
            (min_x, min_z, 0.0, 1.0)
        } else {
            return None;
        }
    };
    let (vx0, vz0) = (-uz, ux);
    let mut a_min = f64::MAX;
    let mut a_max = f64::MIN;
    for &(x, z) in &points {
        let a = (x - ox) * ux + (z - oz) * uz;
        a_min = a_min.min(a);
        a_max = a_max.max(a);
    }
    if a_max - a_min < CIVIL_MIN_CREST_BLOCKS {
        return None;
    }
    Some(CrestLine {
        ox,
        oz,
        ux,
        uz,
        vx: vx0,
        vz: vz0,
        a_min,
        a_max,
        mean_width: None,
        closed: false,
    })
}

/// Median of a value set (the set is sorted in place).
fn median(values: &mut [i32]) -> Option<i32> {
    if values.is_empty() {
        return None;
    }
    values.sort_unstable();
    Some(values[values.len() / 2])
}

/// Lower quartile of a value set (a robust riverbed estimate when a DEM sample
/// set contains the mapped dam surface itself).
fn lower_quartile(values: &mut [i32]) -> Option<i32> {
    if values.is_empty() {
        return None;
    }
    values.sort_unstable();
    Some(values[values.len() / 4])
}

/// Samples ground and water levels on one side of the crest.
///
/// Negative t is the upstream side (reservoir), positive the downstream side.
/// Returns the highest water level found and the ground level samples.
fn sample_side(editor: &WorldEditor, crest: &CrestLine, t_sign: f64) -> (Option<i32>, Vec<i32>) {
    let stations = 13;
    let mut water = Vec::new();
    let mut ground = Vec::new();
    for i in 0..stations {
        let a = crest.a_min + crest.length() * (i as f64 + 0.5) / stations as f64;
        for t in [8.0f64, 16.0, 26.0, 40.0] {
            let (x, z) = crest.point(a, t_sign * t);
            ground.push(editor.get_ground_level(x, z));
            if editor.water_at(x, z) {
                water.push(editor.get_water_level(x, z));
            }
        }
    }
    (water.iter().max().copied(), ground)
}

/// Flips the crest so v points downstream on an open (centroid-less) line.
///
/// The reservoir side has the higher water surface (or, without mapped water,
/// the higher terrain). When both sides are level the direction is unchanged.
fn orient_open_crest(editor: &WorldEditor, crest: &mut CrestLine) {
    if crest.closed {
        return;
    }
    let stations = 9;
    let mut score_pos = 0i64;
    let mut score_neg = 0i64;
    for i in 0..stations {
        let a = crest.a_min + crest.length() * (i as f64 + 0.5) / stations as f64;
        for t in [14.0f64, 28.0] {
            let (xp, zp) = crest.point(a, t);
            let pos = if editor.water_at(xp, zp) {
                editor.get_water_level(xp, zp)
            } else {
                editor.get_ground_level(xp, zp)
            };
            score_pos += pos as i64;
            let (xn, zn) = crest.point(a, -t);
            let neg = if editor.water_at(xn, zn) {
                editor.get_water_level(xn, zn)
            } else {
                editor.get_ground_level(xn, zn)
            };
            score_neg += neg as i64;
        }
    }
    if (score_pos - score_neg).abs() <= (stations as i64) * 4 {
        return;
    }
    if score_pos > score_neg {
        // +v is the higher (reservoir) side, so the body must go the other way.
        crest.vx = -crest.vx;
        crest.vz = -crest.vz;
    }
}

/// A height/dam:height tag converted from metres to whole blocks.
fn parse_height_blocks(tags: &HashMap<String, String>, scale: f64) -> Option<i32> {
    let text = tags.get("height").or_else(|| tags.get("dam:height"))?;
    let metres = parse_length_m(text)?;
    let blocks = (metres * scale).round();
    if !(1.0..).contains(&blocks) {
        return None;
    }
    Some(blocks as i32)
}

fn dam_freeboard(height_blocks: i32) -> i32 {
    ((height_blocks as f64 * 0.06).round() as i32 + 2).clamp(3, 12)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DamKind {
    Concrete,
    Earth,
}

fn dam_material(tags: &HashMap<String, String>) -> DamKind {
    let material = tags
        .get("material")
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_default();
    let fill_type = tags
        .get("type")
        .map(|value| value.to_ascii_lowercase())
        .unwrap_or_default();
    const EARTH_WORDS: [&str; 5] = ["earth", "soil", "clay", "gravel", "rock"];
    if EARTH_WORDS
        .iter()
        .any(|word| material.contains(word) || fill_type.contains(word))
    {
        DamKind::Earth
    } else {
        DamKind::Concrete
    }
}

/// Dimensions of a dam, resolved once from the mapped footprint and the
/// surrounding terrain.
#[derive(Clone, Copy, Debug)]
struct DamDims {
    /// Absolute Y of the crest surface.
    crest_y: i32,
    /// Absolute Y of the upstream water/terrain reference.
    up_ref: i32,
    /// Absolute Y of the downstream reference the body is measured from.
    dn_ref: i32,
    /// Crest road width, blocks.
    crest_w: i32,
    /// Width of the downstream body at its toe, blocks.
    base_w: i32,
    /// Spillway extent along the crest.
    spill_a0: f64,
    spill_a1: f64,
    /// Depth of the spillway notch below the crest.
    spill_notch: i32,
}

fn dam_dims(
    editor: &WorldEditor,
    crest: &CrestLine,
    tags: &HashMap<String, String>,
    scale: f64,
) -> DamDims {
    let (up_water, mut up_ground) = sample_side(editor, crest, -1.0);
    let (dn_water, mut dn_ground) = sample_side(editor, crest, 1.0);
    let up_ground_median = median(&mut up_ground).unwrap_or(0);
    let up_surface = up_water.unwrap_or(up_ground_median);
    let dn_ground_ref = lower_quartile(&mut dn_ground).unwrap_or(0);
    let dn_ref_surface = dn_water.unwrap_or(dn_ground_ref);
    let height = parse_height_blocks(tags, scale);
    let freeboard = height.map(dam_freeboard).unwrap_or(3);
    // A DEM that bakes the dam into its own surface reads the dam crest as the
    // downstream ground. When the downstream reference sits at or above the
    // upstream surface the downstream samples are unreliable, so anchor the
    // crest on the upstream surface instead.
    let baked_surface = up_surface > 0 && dn_ref_surface >= up_surface - 5;
    let mut crest_y = match height {
        Some(_) if baked_surface => (up_surface + freeboard).max(dn_ref_surface + 1),
        Some(blocks) => dn_ref_surface + blocks,
        None if baked_surface => up_surface + 5,
        None => up_surface.max(dn_ref_surface) + 5,
    };
    if let Some(water) = up_water {
        crest_y = crest_y.max(water + freeboard);
    }
    crest_y = crest_y.max(dn_ref_surface + 4).min(world_max_y() - 2);
    let bottom_ref = match height {
        Some(blocks) => (crest_y - blocks).min(dn_ref_surface),
        None => dn_ref_surface,
    };
    let height_blocks = (crest_y - bottom_ref).max(4);
    let crest_w = ((height_blocks as f64 * 0.12).round() as i32 + 4).clamp(6, 18);
    let mut base_w = ((height_blocks as f64 * 0.8).round() as i32).clamp(10, 170);
    if let Some(mean_width) = crest.mean_width {
        let footprint_cap = (mean_width.round() as i32).max(crest_w + 4);
        base_w = base_w.min(footprint_cap);
    }
    let base_w = base_w.max(crest_w + 4);
    let spill_half = (crest.length() * SPILL_FRACTION).clamp(SPILL_HALF_MIN, SPILL_HALF_MAX);
    let spill_centre = (crest.a_min + crest.a_max) * 0.5;
    let spill_a0 = (spill_centre - spill_half).max(crest.a_min + 2.0);
    let spill_a1 = (spill_centre + spill_half).min(crest.a_max - 2.0);
    let mut notch = (height_blocks / 3).clamp(3, 10);
    if up_water.is_some() || baked_surface {
        let headroom = crest_y - up_surface - 1;
        notch = notch.min(headroom.max(2)).max(2);
    }
    DamDims {
        crest_y,
        up_ref: up_surface,
        dn_ref: bottom_ref,
        crest_w,
        base_w,
        spill_a0,
        spill_a1,
        spill_notch: notch,
    }
}

/// Absolute top Y of the dam body at downstream offset tp from the upstream
/// face. Beyond the crest band the body steps down towards the toe.
fn dam_top_y(tp: f64, in_spill: bool, dims: &DamDims) -> i32 {
    let crest_w = dims.crest_w as f64;
    let base_w = dims.base_w as f64;
    let height = (dims.crest_y - dims.dn_ref).max(1);
    let downstream =
        (((tp - crest_w + 1.0).max(0.0) * height as f64) / (base_w - crest_w + 1.0)).floor() as i32;
    let top = dims.crest_y - downstream;
    if in_spill {
        (top - dims.spill_notch).max(dims.dn_ref + 1)
    } else {
        top
    }
}

/// Surface block of a concrete dam column.
fn dam_surface_block(a: f64, tp: f64, in_spill: bool, dims: &DamDims) -> Block {
    let crest_w = dims.crest_w as f64;
    if tp <= crest_w - 1.0 {
        if in_spill {
            return LIGHT_GRAY_CONCRETE;
        }
        if tp <= 1.0 || tp >= crest_w - 1.5 {
            return LIGHT_GRAY_CONCRETE;
        }
        let centre = (crest_w - 1.0) * 0.5;
        if (tp - centre).abs() <= 1.0 && ((a.round() as i64) & 7) < 4 {
            YELLOW_CONCRETE
        } else {
            SMOOTH_STONE
        }
    } else if in_spill {
        let top = dam_top_y(tp, true, dims);
        if ((dims.crest_y - top) / 8) % 2 == 0 {
            WHITE_CONCRETE
        } else {
            LIGHT_GRAY_CONCRETE
        }
    } else {
        let top = dam_top_y(tp, false, dims);
        if ((dims.crest_y - top) / 6) % 2 == 0 {
            LIGHT_GRAY_CONCRETE
        } else {
            GRAY_CONCRETE
        }
    }
}

/// Average position of a way's vertices (consecutive duplicates removed).
fn way_centroid(way: &ProcessedWay) -> (i32, i32) {
    let points = dedupe_points(&way.nodes);
    if points.is_empty() {
        return (way.nodes.first().map_or(0, |node| node.x), 0);
    }
    let mut sum_x = 0.0;
    let mut sum_z = 0.0;
    for &(x, z) in &points {
        sum_x += x;
        sum_z += z;
    }
    (
        (sum_x / points.len() as f64).round() as i32,
        (sum_z / points.len() as f64).round() as i32,
    )
}

//@@ BUILDERS @@
// ---------------------------------------------------------------------------
// Dams
// ---------------------------------------------------------------------------

fn generate_dam(editor: &mut WorldEditor, way: &ProcessedWay, scale: f64) {
    let Some(mut crest) = crest_from_polyline(&way.nodes) else {
        return;
    };
    if !crest.closed {
        orient_open_crest(editor, &mut crest);
    }
    let kind = dam_material(&way.tags);
    let mut dims = dam_dims(editor, &crest, &way.tags, scale);
    if std::env::var_os("ARNIS_CIVIL_DEBUG").is_some() {
        eprintln!(
            "CIVIL dam way {}: origin ({},{}) dir ({:.3},{:.3}) span {:.1}..{:.1} mean_width {:?} closed {} kind {:?} crest_y {} up_ref {} dn_ref {} crest_w {} base_w {} notch {}",
            way.id,
            crest.ox,
            crest.oz,
            crest.ux,
            crest.uz,
            crest.a_min,
            crest.a_max,
            crest.mean_width,
            crest.closed,
            kind,
            dims.crest_y,
            dims.up_ref,
            dims.dn_ref,
            dims.crest_w,
            dims.base_w,
            dims.spill_notch,
        );
    }
    match kind {
        DamKind::Concrete => {
            build_concrete_dam(editor, &crest, &dims);
            build_spillway(editor, &crest, &dims);
            build_gate_towers(editor, &crest, &dims);
            build_powerhouses(editor, &crest, &dims);
            build_crest_railings(editor, &crest, &dims);
        }
        DamKind::Earth => {
            dims.crest_w = 8;
            dims.base_w = (dims.crest_w + 3 * (dims.crest_y - dims.dn_ref)).clamp(12, 220);
            build_earth_dam(editor, &crest, &dims);
        }
    }
}

/// Solid concrete wedge: a vertical upstream face, a crest band and a stepped
/// downstream face that widens towards the toe.
fn build_concrete_dam(editor: &mut WorldEditor, crest: &CrestLine, dims: &DamDims) {
    let Some((x0, z0, x1, z1)) = clipped_quad(
        editor,
        crest,
        crest.a_min,
        crest.a_max,
        0.0,
        dims.base_w as f64,
    ) else {
        return;
    };
    for x in x0..=x1 {
        for z in z0..=z1 {
            let (a, tp) = crest.project(x, z);
            if a < crest.a_min || a > crest.a_max {
                continue;
            }
            if tp < 0.0 || tp > dims.base_w as f64 {
                continue;
            }
            let in_spill = a >= dims.spill_a0 && a <= dims.spill_a1;
            let top = dam_top_y(tp, in_spill, dims);
            let ground = editor.get_ground_level(x, z);
            if ground > dims.crest_y + 2 {
                // The crest runs into a hillside: leave the abutment to terrain.
                continue;
            }
            let bottom = ground.min(dims.dn_ref) - 2;
            if top <= bottom {
                continue;
            }
            editor.fill_column_absolute(GRAY_CONCRETE, x, z, bottom, top - 1, false);
            editor.set_block_absolute(
                dam_surface_block(a, tp, in_spill, dims),
                x,
                top,
                z,
                None,
                None,
            );
        }
    }
}

/// Earth/rock-fill embankment dam: grass top, gravel crest path, grass
/// downstream slope, no concrete appurtenances.
fn build_earth_dam(editor: &mut WorldEditor, crest: &CrestLine, dims: &DamDims) {
    let Some((x0, z0, x1, z1)) = clipped_quad(
        editor,
        crest,
        crest.a_min,
        crest.a_max,
        0.0,
        dims.base_w as f64,
    ) else {
        return;
    };
    let crest_w = dims.crest_w as f64;
    let centre = (crest_w - 1.0) * 0.5;
    for x in x0..=x1 {
        for z in z0..=z1 {
            let (a, tp) = crest.project(x, z);
            if a < crest.a_min || a > crest.a_max {
                continue;
            }
            if tp < 0.0 || tp > dims.base_w as f64 {
                continue;
            }
            let ground = editor.get_ground_level(x, z);
            if ground > dims.crest_y + 2 {
                continue;
            }
            let top = dam_top_y(tp, false, dims);
            let bottom = ground.min(dims.dn_ref) - 2;
            if top <= bottom {
                continue;
            }
            editor.fill_column_absolute(DIRT, x, z, bottom, top - 1, false);
            let surface = if tp <= crest_w - 1.0 {
                if (tp - centre).abs() <= 1.0 {
                    GRAVEL
                } else {
                    GRASS_BLOCK
                }
            } else if ((a.round() as i64) & 3) == 0 {
                DIRT
            } else {
                GRASS_BLOCK
            };
            editor.set_block_absolute(surface, x, top, z, None, None);
        }
    }
}

/// One-block-thick parapets and lamps along both crest edges.
fn build_crest_railings(editor: &mut WorldEditor, crest: &CrestLine, dims: &DamDims) {
    let crest_w = dims.crest_w as f64;
    let a0 = crest.a_min + 2.0;
    let a1 = crest.a_max - 2.0;
    let mut a = a0;
    while a <= a1 {
        let in_spill = a >= dims.spill_a0 && a <= dims.spill_a1;
        let base_y = if in_spill {
            dims.crest_y + 1
        } else {
            dims.crest_y
        };
        for t in [0.8f64, crest_w - 0.8] {
            let (x, z) = crest.point(a, t);
            if !editor.in_bounds(x, z) {
                continue;
            }
            let railing = if ((a.round() as i64) & 3) == 0 {
                IRON_BARS
            } else {
                STONE_BRICK_WALL
            };
            editor.set_block_absolute(railing, x, base_y + 1, z, None, None);
            if ((a.round() as i64) & 31) == 0 {
                editor.set_block_absolute(IRON_BARS, x, base_y + 2, z, None, None);
                editor.set_block_absolute(GLOWSTONE, x, base_y + 3, z, None, None);
            }
        }
        a += 1.0;
    }
}

/// Central spillway: gate piers, gate panels, a deck bridge over the notch and
/// a hoist house.
fn build_spillway(editor: &mut WorldEditor, crest: &CrestLine, dims: &DamDims) {
    let notch_y = dims.crest_y - dims.spill_notch;
    let crest_w = dims.crest_w as f64;
    let mut a = dims.spill_a0;
    while a <= dims.spill_a1 {
        // A gate pier is three blocks wide across the crest.
        for pier in 0..3 {
            let aa = a + pier as f64;
            if aa > dims.spill_a1 {
                continue;
            }
            for tp in 0..=(dims.crest_w + 2) {
                let (x, z) = crest.point(aa, tp as f64);
                editor.fill_column_absolute(
                    WHITE_CONCRETE,
                    x,
                    z,
                    notch_y + 1,
                    dims.crest_y + 2,
                    false,
                );
            }
        }
        // Gate panels between the piers.
        let bay_end = (a + SPILL_BAY_PERIOD).min(dims.spill_a1);
        let mut gate = a + 3.5;
        while gate < bay_end - 1.0 {
            let (x, z) = crest.point(gate, crest_w * 0.5);
            editor.set_block_absolute(SMOOTH_STONE, x, notch_y + 1, z, None, None);
            editor.set_block_absolute(IRON_BLOCK, x, notch_y + 2, z, None, None);
            gate += 3.0;
        }
        a += SPILL_BAY_PERIOD;
    }
    // Deck bridge across the notch, flush with the road one block higher.
    let mut a = dims.spill_a0;
    while a <= dims.spill_a1 {
        for tp in 1..=(dims.crest_w - 2) {
            let (x, z) = crest.point(a, tp as f64);
            editor.set_block_absolute(LIGHT_GRAY_CONCRETE, x, dims.crest_y + 1, z, None, None);
        }
        a += 1.0;
    }
    // Hoist house on the deck at the spillway centre.
    let (hx, hz) = crest.point((dims.spill_a0 + dims.spill_a1) * 0.5, crest_w * 0.5);
    for dx in -1..=1 {
        for dz in -1..=1 {
            for y in dims.crest_y + 2..=dims.crest_y + 4 {
                editor.set_block_absolute(WHITE_CONCRETE, hx + dx, y, hz + dz, None, None);
            }
            editor.set_block_absolute(
                LIGHT_GRAY_CONCRETE,
                hx + dx,
                dims.crest_y + 5,
                hz + dz,
                None,
                None,
            );
        }
    }
}

/// Positions of the upstream outlet/intake towers along the crest.
fn gate_tower_centres(crest: &CrestLine, dims: &DamDims) -> Vec<f64> {
    let spill_centre = (dims.spill_a0 + dims.spill_a1) * 0.5;
    let spill_half = (dims.spill_a1 - dims.spill_a0) * 0.5;
    let mut centres = Vec::new();
    for fraction in [0.34f64, 0.66] {
        let mut a = crest.a_min + crest.length() * fraction;
        if (a - spill_centre).abs() < spill_half + 12.0 {
            a = if a < spill_centre {
                spill_centre - spill_half - 14.0
            } else {
                spill_centre + spill_half + 14.0
            };
        }
        if a >= crest.a_min + 8.0 && a <= crest.a_max - 8.0 {
            centres.push(a);
        }
    }
    centres
}

/// Two square gate towers upstream of the crest for large dams.
fn build_gate_towers(editor: &mut WorldEditor, crest: &CrestLine, dims: &DamDims) {
    let height = dims.crest_y - dims.dn_ref;
    if height < OUTLET_TOWER_MIN_HEIGHT && crest.length() < 200.0 {
        return;
    }
    let shaft_height = (height / 4).clamp(8, 26);
    let roof = dims.crest_y + shaft_height;
    for centre_a in gate_tower_centres(crest, dims) {
        let centre_t = -4.0;
        for du in -3i32..=3 {
            for dt in -3i32..=3 {
                let (x, z) = crest.point(centre_a + du as f64, centre_t + dt as f64);
                let ground = editor.get_ground_level(x, z);
                let bottom = ground.min(dims.up_ref) - 4;
                editor.fill_column_absolute(GRAY_CONCRETE, x, z, bottom, roof - 1, false);
                editor.set_block_absolute(LIGHT_GRAY_CONCRETE, x, roof, z, None, None);
                // Window band on the perimeter.
                for row in [dims.crest_y + 3, dims.crest_y + shaft_height * 2 / 3] {
                    if du.abs() == 3 || dt.abs() == 3 {
                        editor.set_block_absolute(
                            LIGHT_BLUE_CONCRETE,
                            x,
                            row,
                            z,
                            Some(&[GRAY_CONCRETE]),
                            None,
                        );
                    }
                }
            }
        }
        // Control cabin and antenna on the roof.
        for du in -2i32..=2 {
            for dt in -2i32..=2 {
                let (x, z) = crest.point(centre_a + du as f64, centre_t + dt as f64);
                editor.fill_column_absolute(WHITE_CONCRETE, x, z, roof + 1, roof + 2, false);
                editor.set_block_absolute(LIGHT_GRAY_CONCRETE, x, roof + 3, z, None, None);
            }
        }
        let (x, z) = crest.point(centre_a, centre_t);
        for y in roof + 4..=roof + 7 {
            editor.set_block_absolute(IRON_BARS, x, y, z, None, None);
        }
        editor.set_block_absolute(GLOWSTONE, x, roof + 8, z, None, None);
    }
}

/// Centre stations of the two powerhouse halls, empty when the halls do not
/// fit inside the mapped crest.
fn powerhouse_centres(crest: &CrestLine, dims: &DamDims) -> Vec<f64> {
    if crest.length() < POWERHOUSE_MIN_CREST_BLOCKS {
        return Vec::new();
    }
    let hall_half_length = (crest.length() * 0.1).clamp(30.0, 125.0);
    let spill_centre = (dims.spill_a0 + dims.spill_a1) * 0.5;
    let spill_half = (dims.spill_a1 - dims.spill_a0) * 0.5;
    let mut centres = Vec::new();
    for sign in [-1.0f64, 1.0] {
        let centre = spill_centre + sign * (spill_half + 14.0 + hall_half_length);
        if centre - hall_half_length >= crest.a_min + 8.0
            && centre + hall_half_length <= crest.a_max - 8.0
        {
            centres.push(centre);
        }
    }
    centres
}

/// Two long powerhouse halls flanking the spillway at the downstream toe.
fn build_powerhouses(editor: &mut WorldEditor, crest: &CrestLine, dims: &DamDims) {
    let toe_t = dims.base_w as f64 + 2.0;
    let hall_half_length = (crest.length() * 0.1).clamp(30.0, 125.0);
    let hall_width = 22.0;
    let hall_height = ((dims.crest_y - dims.dn_ref) / 5).clamp(10, 28);
    for centre in powerhouse_centres(crest, dims) {
        let Some((x0, z0, x1, z1)) = clipped_quad(
            editor,
            crest,
            centre - hall_half_length,
            centre + hall_half_length,
            toe_t,
            toe_t + hall_width,
        ) else {
            continue;
        };
        for x in x0..=x1 {
            for z in z0..=z1 {
                let (a, t) = crest.project(x, z);
                if a < centre - hall_half_length || a > centre + hall_half_length {
                    continue;
                }
                let tp = t - toe_t;
                if tp < 0.0 || tp > hall_width {
                    continue;
                }
                let ground = editor.get_ground_level(x, z);
                let bottom = ground.min(dims.dn_ref) - 2;
                let top = dims.dn_ref + hall_height;
                if top <= bottom {
                    continue;
                }
                editor.fill_column_absolute(WHITE_CONCRETE, x, z, bottom, top - 1, false);
                // Window band and roof.
                for y in [top - 3, top - 2] {
                    editor.set_block_absolute(GLASS, x, y, z, Some(&[WHITE_CONCRETE]), None);
                }
                editor.set_block_absolute(LIGHT_GRAY_CONCRETE, x, top, z, None, None);
            }
        }
    }
}

fn generate_weir(editor: &mut WorldEditor, way: &ProcessedWay, scale: f64) {
    let Some(mut crest) = crest_from_polyline(&way.nodes) else {
        return;
    };
    if !crest.closed {
        orient_open_crest(editor, &mut crest);
    }
    let height = parse_height_blocks(&way.tags, scale)
        .unwrap_or(2)
        .clamp(1, 4);
    let (up_water, mut up_ground) = sample_side(editor, &crest, -1.0);
    let (dn_water, mut dn_ground) = sample_side(editor, &crest, 1.0);
    let up_surface = up_water.unwrap_or(median(&mut up_ground).unwrap_or(0));
    let dn_ref = dn_water.unwrap_or(lower_quartile(&mut dn_ground).unwrap_or(0));
    let crest_y = (up_surface + height)
        .max(dn_ref + height)
        .min(world_max_y() - 2);
    let crest_w = 5;
    let base_w = (crest_w + 3 * height).clamp(8, 18);
    let Some((x0, z0, x1, z1)) =
        clipped_quad(editor, &crest, crest.a_min, crest.a_max, 0.0, base_w as f64)
    else {
        return;
    };
    for x in x0..=x1 {
        for z in z0..=z1 {
            let (a, t) = crest.project(x, z);
            if a < crest.a_min || a > crest.a_max {
                continue;
            }
            if t < 0.0 || t > base_w as f64 {
                continue;
            }
            let ground = editor.get_ground_level(x, z);
            let step = (t - 2.0) as i32;
            let top = if t <= 2.0 {
                crest_y
            } else {
                (crest_y - step).max(dn_ref + 1)
            };
            let bottom = ground.min(dn_ref) - 2;
            if top <= bottom {
                continue;
            }
            editor.fill_column_absolute(GRAY_CONCRETE, x, z, bottom, top - 1, false);
            let surface = if t <= 2.0 {
                LIGHT_GRAY_CONCRETE
            } else {
                WHITE_CONCRETE
            };
            editor.set_block_absolute(surface, x, top, z, None, None);
        }
    }
    // Sluice piers in the middle third, rising two blocks above the crest.
    let third = crest.length() / 3.0;
    let mut a = crest.a_min + third;
    while a <= crest.a_max - third {
        for pa in 0..2 {
            let aa = a + pa as f64;
            for tp in 0..=2 {
                let (x, z) = crest.point(aa, tp as f64);
                editor.fill_column_absolute(WHITE_CONCRETE, x, z, crest_y, crest_y + 2, false);
            }
        }
        a += 8.0;
    }
    // Downstream apron.
    let Some((ax0, az0, ax1, az1)) = clipped_quad(
        editor,
        &crest,
        crest.a_min,
        crest.a_max,
        base_w as f64,
        base_w as f64 + 4.0,
    ) else {
        return;
    };
    for x in ax0..=ax1 {
        for z in az0..=az1 {
            let (a, t) = crest.project(x, z);
            if a < crest.a_min || a > crest.a_max {
                continue;
            }
            if t < base_w as f64 || t > base_w as f64 + 4.0 {
                continue;
            }
            let ground = editor.get_ground_level(x, z);
            editor.fill_column_absolute(LIGHT_GRAY_CONCRETE, x, z, ground - 1, dn_ref + 1, false);
        }
    }
    let _ = crest_w;
}

// ---------------------------------------------------------------------------
// Embankments and levees
// ---------------------------------------------------------------------------

fn generate_embankment(editor: &mut WorldEditor, way: &ProcessedWay, scale: f64) {
    let Some(mut crest) = crest_from_polyline(&way.nodes) else {
        return;
    };
    if !crest.closed {
        orient_open_crest(editor, &mut crest);
    }
    let height = parse_height_blocks(&way.tags, scale)
        .unwrap_or(4)
        .clamp(2, 12);
    let crest_w = 5.0f64;
    let base_w = crest_w + 3.0 * height as f64;
    let mut grounds = Vec::new();
    let stations = 13;
    for i in 0..stations {
        let a = crest.a_min + crest.length() * (i as f64 + 0.5) / stations as f64;
        let (x, z) = crest.point(a, 0.0);
        grounds.push(editor.get_ground_level(x, z));
    }
    let reference = median(&mut grounds).unwrap_or(0);
    let crest_y = (reference + height).min(world_max_y() - 2);
    let (t0, t1) = if crest.closed {
        (0.0, base_w)
    } else {
        (-base_w * 0.5, base_w * 0.5)
    };
    let Some((x0, z0, x1, z1)) = clipped_quad(editor, &crest, crest.a_min, crest.a_max, t0, t1)
    else {
        return;
    };
    let centre = base_w * 0.5;
    let band_half = crest_w * 0.5;
    let slope = (base_w - crest_w) * 0.5;
    for x in x0..=x1 {
        for z in z0..=z1 {
            let (a, t) = crest.project(x, z);
            if a < crest.a_min || a > crest.a_max {
                continue;
            }
            if t < t0 || t > t1 {
                continue;
            }
            let u = if crest.closed { t } else { t - t0 };
            let distance = if u < centre - band_half {
                centre - band_half - u
            } else if u > centre + band_half {
                u - (centre + band_half)
            } else {
                0.0
            };
            let drop = ((distance / slope) * (crest_y - reference) as f64).round() as i32;
            let top = (crest_y - drop).max(reference - 1);
            let ground = editor.get_ground_level(x, z);
            if ground > crest_y + 2 {
                continue;
            }
            let bottom = ground.min(reference) - 2;
            if top <= bottom {
                continue;
            }
            editor.fill_column_absolute(DIRT, x, z, bottom, top - 1, false);
            let surface = if distance <= 0.0 {
                if (u - centre).abs() <= 1.0 {
                    GRAVEL
                } else {
                    GRASS_BLOCK
                }
            } else if u < centre {
                // Water side: stone revetment.
                if ((a.round() as i64) & 1) == 0 {
                    STONE_BRICKS
                } else {
                    GRASS_BLOCK
                }
            } else {
                GRASS_BLOCK
            };
            editor.set_block_absolute(surface, x, top, z, None, None);
        }
    }
}

// ---------------------------------------------------------------------------
// Cooling towers
// ---------------------------------------------------------------------------

fn generate_cooling_tower(
    editor: &mut WorldEditor,
    centre_x: i32,
    centre_z: i32,
    tags: &HashMap<String, String>,
    scale: f64,
) {
    if !editor.in_bounds(centre_x, centre_z) {
        return;
    }
    let metres = tags
        .get("height")
        .and_then(|text| parse_length_m(text))
        .unwrap_or(COOLING_TOWER_DEFAULT_M);
    let mut height = (metres * scale).round() as i32;
    let ground = editor.get_ground_level(centre_x, centre_z);
    height = height.clamp(12, (world_max_y() - ground - 2).max(12));
    let base_radius = ((height as f64 * 0.42).round() as i32).clamp(6, 90);
    let waist_radius = ((base_radius as f64 * 0.55).round() as i32).max(3);
    let top_radius = ((base_radius as f64 * 0.62).round() as i32).max(4);
    let radius_at = |dy: i32| -> f64 {
        let fraction = dy as f64 / height as f64;
        if fraction <= 0.65 {
            let k = fraction / 0.65;
            base_radius as f64 + (waist_radius - base_radius) as f64 * k * k
        } else {
            let k = (fraction - 0.65) / 0.35;
            waist_radius as f64 + (top_radius - waist_radius) as f64 * k * k
        }
    };
    let top = ground + height - 1;
    for y in ground..=top {
        let radius = radius_at(y - ground);
        let limit = radius.round() as i32 + 1;
        for dx in -limit..=limit {
            for dz in -limit..=limit {
                let distance = ((dx * dx + dz * dz) as f64).sqrt();
                if (distance - radius).abs() > 1.0 {
                    continue;
                }
                let block = if y == top {
                    WHITE_CONCRETE
                } else {
                    GRAY_CONCRETE
                };
                editor.set_block_absolute(block, centre_x + dx, y, centre_z + dz, None, None);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Airport control towers
// ---------------------------------------------------------------------------

fn generate_control_tower(editor: &mut WorldEditor, way: &ProcessedWay, scale: f64) {
    let (centre_x, centre_z) = way_centroid(way);
    if !editor.in_bounds(centre_x, centre_z) {
        return;
    }
    let metres = way
        .tags
        .get("height")
        .and_then(|text| parse_length_m(text))
        .unwrap_or(CONTROL_TOWER_DEFAULT_M);
    let ground = editor.get_ground_level(centre_x, centre_z);
    let mut height = (metres * scale).round() as i32;
    height = height.clamp(12, (world_max_y() - ground - 2).max(12));
    let shaft_top = ground + height;
    // Concrete shaft with a white band every ten blocks.
    for y in ground - 2..=shaft_top {
        for dx in -2i32..=2 {
            for dz in -2i32..=2 {
                let block = if (y - ground) % 10 == 0 {
                    WHITE_CONCRETE
                } else {
                    LIGHT_GRAY_CONCRETE
                };
                editor.set_block_absolute(block, centre_x + dx, y, centre_z + dz, None, None);
            }
        }
    }
    // Small windows around the shaft.
    let mut y = ground + 6;
    while y < shaft_top {
        for dx in -2i32..=2 {
            for dz in -2i32..=2 {
                if dx.abs() == 2 || dz.abs() == 2 {
                    editor.set_block_absolute(
                        GLASS,
                        centre_x + dx,
                        y,
                        centre_z + dz,
                        Some(&[LIGHT_GRAY_CONCRETE]),
                        None,
                    );
                }
            }
        }
        y += 10;
    }
    // Glazed cab: a 7x7 ring two rows high, then a roof slab.
    for y in [shaft_top + 1, shaft_top + 2] {
        for dx in -3i32..=3 {
            for dz in -3i32..=3 {
                if dx.abs() == 3 || dz.abs() == 3 {
                    let block = if (dx.abs() == 3 && dz.abs() == 3) || ((dx + dz).abs() % 3 == 0) {
                        LIGHT_BLUE_CONCRETE
                    } else {
                        GLASS
                    };
                    editor.set_block_absolute(block, centre_x + dx, y, centre_z + dz, None, None);
                }
            }
        }
    }
    for dx in -3i32..=3 {
        for dz in -3i32..=3 {
            editor.set_block_absolute(
                LIGHT_GRAY_CONCRETE,
                centre_x + dx,
                shaft_top + 3,
                centre_z + dz,
                None,
                None,
            );
        }
    }
    for y in shaft_top + 4..=shaft_top + 7 {
        editor.set_block_absolute(IRON_BARS, centre_x, y, centre_z, None, None);
    }
    editor.set_block_absolute(GLOWSTONE, centre_x, shaft_top + 8, centre_z, None, None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coordinate_system::cartesian::XZBBox;
    use crate::element_processing::building_test_support::{
        count_blocks, rect_way, tag_map, test_editor,
    };
    use crate::osm_parser::{ProcessedElement, ProcessedNode, ProcessedWay};
    use std::collections::HashMap;

    // Three Gorges Dam footprint (OSM way 894098127) in local block metres,
    // first == last node omitted; the fixture closes it when building the way.
    const RING: [(i32, i32); 93] = [
        (1293, 1399),
        (1301, 1391),
        (1350, 1442),
        (1352, 1443),
        (1355, 1444),
        (1375, 1466),
        (1363, 1476),
        (1389, 1505),
        (1393, 1510),
        (1407, 1498),
        (1426, 1523),
        (1461, 1587),
        (1347, 1662),
        (1351, 1668),
        (1465, 1594),
        (1467, 1597),
        (1471, 1605),
        (1475, 1612),
        (1546, 1738),
        (1571, 1783),
        (1589, 1772),
        (1511, 1635),
        (1457, 1532),
        (1492, 1515),
        (1481, 1490),
        (1455, 1503),
        (1417, 1460),
        (1428, 1445),
        (1407, 1425),
        (1393, 1437),
        (1363, 1405),
        (1350, 1390),
        (1372, 1374),
        (1400, 1385),
        (1458, 1318),
        (1402, 1267),
        (1006, 846),
        (1131, 728),
        (1131, 728),
        (1129, 726),
        (1129, 726),
        (1123, 726),
        (1123, 726),
        (1120, 722),
        (1120, 722),
        (1123, 719),
        (1123, 718),
        (1121, 717),
        (1120, 717),
        (1108, 716),
        (1107, 716),
        (955, 856),
        (946, 857),
        (943, 859),
        (601, 516),
        (602, 508),
        (600, 506),
        (592, 497),
        (589, 494),
        (569, 473),
        (807, 239),
        (838, 212),
        (866, 195),
        (892, 182),
        (908, 177),
        (913, 174),
        (935, 167),
        (971, 159),
        (996, 156),
        (1005, 155),
        (1008, 154),
        (1012, 153),
        (1013, 149),
        (1010, 146),
        (1006, 146),
        (1002, 142),
        (989, 143),
        (968, 145),
        (930, 153),
        (916, 157),
        (915, 158),
        (912, 160),
        (908, 163),
        (898, 166),
        (867, 180),
        (828, 202),
        (808, 219),
        (793, 232),
        (753, 269),
        (601, 419),
        (211, 17),
        (71, 0),
        (0, 67),
    ];

    fn node(id: u64, x: i32, z: i32, tags: &[(&str, &str)]) -> ProcessedNode {
        ProcessedNode {
            id,
            tags: tag_map(tags),
            x,
            z,
        }
    }

    fn open_way(id: u64, points: &[(i32, i32)], tags: &[(&str, &str)]) -> ProcessedWay {
        let nodes = points
            .iter()
            .enumerate()
            .map(|(i, &(x, z))| ProcessedNode {
                id: id * 100 + i as u64,
                tags: HashMap::new(),
                x,
                z,
            })
            .collect();
        ProcessedWay {
            id,
            nodes,
            tags: tag_map(tags),
        }
    }

    fn ring_dam_way() -> ProcessedWay {
        let mut nodes: Vec<ProcessedNode> = RING
            .iter()
            .enumerate()
            .map(|(i, &(x, z))| ProcessedNode {
                id: i as u64,
                tags: HashMap::new(),
                x,
                z,
            })
            .collect();
        nodes.push(ProcessedNode {
            id: RING.len() as u64,
            tags: HashMap::new(),
            x: RING[0].0,
            z: RING[0].1,
        });
        ProcessedWay {
            id: 1,
            nodes,
            tags: tag_map(&[
                ("waterway", "dam"),
                ("height", "115"),
                ("material", "concrete"),
                ("area", "yes"),
            ]),
        }
    }

    fn ring_dims() -> DamDims {
        let way = ring_dam_way();
        let crest = crest_from_polyline(&way.nodes).expect("crest line");
        let xzbbox = XZBBox::rect_from_xz_lengths(2400.0, 2400.0).unwrap();
        let editor = test_editor(&xzbbox);
        dam_dims(&editor, &crest, &way.tags, 1.0)
    }

    #[test]
    fn three_gorges_crest_is_the_long_straight_boundary_edge() {
        let way = ring_dam_way();
        let crest = crest_from_polyline(&way.nodes).expect("crest line");
        assert!(crest.closed);
        assert!((crest.a_min - 0.0).abs() < 1.5);
        assert!((crest.a_max - 2330.17).abs() < 1.5);
        assert!((crest.length() - 2330.17).abs() < 1.5);
        assert!((crest.mean_width.expect("area") - 143.1).abs() < 2.0);
        // The polygon centroid lies downstream, so +v must point downstream.
        let (_, t_right_bank) = crest.project(71, 0);
        assert!(t_right_bank > 50.0, "right bank should be downstream");
        let (_, t_left_abutment) = crest.project(1589, 1772);
        assert!(t_left_abutment < -20.0, "left abutment should be upstream");
    }

    #[test]
    fn open_crest_follows_the_way() {
        let way = open_way(2, &[(0, 10), (30, 10), (60, 10)], &[("waterway", "weir")]);
        let crest = crest_from_polyline(&way.nodes).expect("crest line");
        assert!(!crest.closed);
        assert!((crest.length() - 60.0).abs() < 1.0);
        let (a, t) = crest.project(30, 10);
        assert!((a - 30.0).abs() < 1.0);
        assert!(t.abs() < 1.0);
    }

    #[test]
    fn dam_profile_is_monotonic_and_notched_at_the_spillway() {
        let dims = DamDims {
            crest_y: 80,
            up_ref: 70,
            dn_ref: 0,
            crest_w: 12,
            base_w: 80,
            spill_a0: 100.0,
            spill_a1: 140.0,
            spill_notch: 6,
        };
        assert_eq!(dam_top_y(0.0, false, &dims), 80);
        assert_eq!(dam_top_y(11.0, false, &dims), 80);
        let mut previous = i32::MAX;
        for tp in 0..=80 {
            let top = dam_top_y(tp as f64, false, &dims);
            assert!(top <= previous, "downstream face must never rise");
            assert!(top >= dims.dn_ref);
            previous = top;
        }
        // The spillway notch is cut into the downstream face only.
        assert_eq!(
            dam_top_y(20.0, true, &dims),
            dam_top_y(20.0, false, &dims) - 6
        );
        assert_eq!(
            dam_top_y(20.0, true, &dims).max(dims.dn_ref + 1),
            dam_top_y(20.0, true, &dims)
        );
    }

    #[test]
    fn dam_surface_blocks_read_as_a_crest_road_and_concrete_face() {
        let dims = DamDims {
            crest_y: 80,
            up_ref: 70,
            dn_ref: 0,
            crest_w: 8,
            base_w: 60,
            spill_a0: 100.0,
            spill_a1: 120.0,
            spill_notch: 6,
        };
        // Edges of the crest band are light concrete, the centre is road.
        assert_eq!(
            dam_surface_block(10.0, 0.0, false, &dims),
            LIGHT_GRAY_CONCRETE
        );
        assert_eq!(
            dam_surface_block(10.0, 7.0, false, &dims),
            LIGHT_GRAY_CONCRETE
        );
        assert_eq!(dam_surface_block(13.0, 3.0, false, &dims), SMOOTH_STONE);
        // A yellow centre-line dash appears on alternating stretches.
        assert_eq!(dam_surface_block(8.0, 3.5, false, &dims), YELLOW_CONCRETE);
        // The spillway chute is light concrete, the ordinary face concrete.
        let spill = dam_surface_block(110.0, 20.0, true, &dims);
        assert!(spill == WHITE_CONCRETE || spill == LIGHT_GRAY_CONCRETE);
        let face = dam_surface_block(10.0, 30.0, false, &dims);
        assert!(face == GRAY_CONCRETE || face == LIGHT_GRAY_CONCRETE);
    }

    #[test]
    fn height_tags_are_parsed_in_metres_and_scaled() {
        let tags = tag_map(&[("height", "185")]);
        assert_eq!(parse_height_blocks(&tags, 1.0), Some(185));
        let tags = tag_map(&[("height", "185 m")]);
        assert_eq!(parse_height_blocks(&tags, 1.0), Some(185));
        let tags = tag_map(&[("height", "57.5")]);
        assert_eq!(parse_height_blocks(&tags, 1.0), Some(58));
        let tags = tag_map(&[("height", "50")]);
        assert_eq!(parse_height_blocks(&tags, 2.0), Some(100));
        let tags = tag_map(&[("dam:height", "20")]);
        assert_eq!(parse_height_blocks(&tags, 1.0), Some(20));
        let tags = tag_map(&[("height", "abc")]);
        assert_eq!(parse_height_blocks(&tags, 1.0), None);
        assert_eq!(parse_height_blocks(&HashMap::new(), 1.0), None);
    }

    #[test]
    fn material_tags_route_to_concrete_or_earth() {
        assert_eq!(
            dam_material(&tag_map(&[("material", "concrete")])),
            DamKind::Concrete
        );
        assert_eq!(
            dam_material(&tag_map(&[("material", "Earth")])),
            DamKind::Earth
        );
        assert_eq!(
            dam_material(&tag_map(&[("material", "rock")])),
            DamKind::Earth
        );
        assert_eq!(
            dam_material(&tag_map(&[("type", "rock-fill")])),
            DamKind::Earth
        );
        assert_eq!(dam_material(&HashMap::new()), DamKind::Concrete);
    }

    #[test]
    fn three_gorges_scale_resolves_gravity_dam_dimensions() {
        let dims = ring_dims();
        assert_eq!(dims.crest_y, 115);
        assert_eq!(dims.crest_w, 18);
        assert_eq!(dims.base_w, 92);
        assert_eq!(dims.spill_notch, 10);
        assert!((dims.spill_a1 - dims.spill_a0 - 320.0).abs() < 1.0);
        let way = ring_dam_way();
        let crest = crest_from_polyline(&way.nodes).expect("crest line");
        let towers = gate_tower_centres(&crest, &dims);
        assert_eq!(towers.len(), 2);
        for centre in &towers {
            assert!(*centre >= crest.a_min + 8.0 && *centre <= crest.a_max - 8.0);
        }
        let halls = powerhouse_centres(&crest, &dims);
        assert_eq!(halls.len(), 2);
    }

    #[test]
    fn concrete_dam_builds_crest_road_spillway_and_gate_towers() {
        let xzbbox = XZBBox::rect_from_xz_lengths(160.0, 160.0).unwrap();
        let mut editor = test_editor(&xzbbox);
        let way = rect_way(
            1,
            0,
            20,
            100,
            40,
            &[
                ("waterway", "dam"),
                ("height", "20"),
                ("material", "concrete"),
                ("area", "yes"),
            ],
        );
        assert!(generate_waterway_civil(&mut editor, &way, 1.0));
        // Crest road: yellow centre dashes flanked by smooth stone.
        assert_eq!(editor.get_block_absolute(32, 20, 22), Some(YELLOW_CONCRETE));
        assert_eq!(editor.get_block_absolute(30, 20, 22), Some(SMOOTH_STONE));
        assert_eq!(
            editor.get_block_absolute(30, 20, 25),
            Some(LIGHT_GRAY_CONCRETE)
        );
        // Parapets on both crest edges.
        assert_eq!(
            editor.get_block_absolute(10, 21, 21),
            Some(STONE_BRICK_WALL)
        );
        assert_eq!(
            editor.get_block_absolute(10, 21, 25),
            Some(STONE_BRICK_WALL)
        );
        // Stepped downstream face.
        assert_eq!(editor.get_block_absolute(30, 11, 30), Some(GRAY_CONCRETE));
        // Spillway notch, deck bridge and hoist house.
        assert_eq!(
            editor.get_block_absolute(50, 14, 23),
            Some(LIGHT_GRAY_CONCRETE)
        );
        assert!(count_blocks(&editor, 38..63, 20..26, 21, &[LIGHT_GRAY_CONCRETE]) > 0);
        assert_eq!(editor.get_block_absolute(50, 22, 23), Some(WHITE_CONCRETE));
        assert_eq!(
            editor.get_block_absolute(50, 25, 23),
            Some(LIGHT_GRAY_CONCRETE)
        );
        assert!(count_blocks(&editor, 38..63, 20..26, 16, &[IRON_BLOCK]) > 0);
        assert!(count_blocks(&editor, 38..63, 20..26, 15, &[SMOOTH_STONE]) > 0);
        // Upstream gate towers: concrete shaft, glazed bands, antenna.
        assert!(count_blocks(&editor, 22..30, 13..21, 27, &[GRAY_CONCRETE]) > 0);
        assert!(count_blocks(&editor, 22..30, 13..21, 23, &[LIGHT_BLUE_CONCRETE]) > 0);
        assert!(count_blocks(&editor, 22..30, 13..21, 28, &[LIGHT_GRAY_CONCRETE]) > 0);
        // Nothing here may place flowing water.
        for y in [0, 5, 10, 20, 25, 28] {
            assert_eq!(count_blocks(&editor, 0..100, 20..40, y, &[WATER]), 0);
        }
        // Deterministic: a second run of the same data is identical.
        let mut second = test_editor(&xzbbox);
        assert!(generate_waterway_civil(&mut second, &way, 1.0));
        for x in 0..100 {
            for z in 20..40 {
                for y in -2..29 {
                    assert_eq!(
                        editor.get_block_absolute(x, y, z),
                        second.get_block_absolute(x, y, z),
                        "column mismatch at {},{} y={}",
                        x,
                        z,
                        y
                    );
                }
            }
        }
    }

    #[test]
    fn earth_dam_uses_soil_palette_wwithout_concrete_appurtenances() {
        let xzbbox = XZBBox::rect_from_xz_lengths(160.0, 160.0).unwrap();
        let mut editor = test_editor(&xzbbox);
        let way = rect_way(
            3,
            0,
            0,
            80,
            20,
            &[("waterway", "dam"), ("height", "12"), ("material", "earth")],
        );
        assert!(generate_waterway_civil(&mut editor, &way, 1.0));
        assert_eq!(editor.get_block_absolute(30, 12, 3), Some(GRAVEL));
        assert_eq!(editor.get_block_absolute(30, 12, 1), Some(GRASS_BLOCK));
        assert_eq!(editor.get_block_absolute(30, 10, 3), Some(DIRT));
        assert_eq!(editor.get_block_absolute(30, 5, 30), Some(GRASS_BLOCK));
        assert_eq!(
            count_blocks(&editor, 0..80, 0..44, 14, &[WHITE_CONCRETE]),
            0
        );
    }

    #[test]
    fn weir_builds_a_low_wall_with_sluice_piers_and_apron() {
        let xzbbox = XZBBox::rect_from_xz_lengths(120.0, 120.0).unwrap();
        let mut editor = test_editor(&xzbbox);
        let way = open_way(
            4,
            &[(0, 10), (20, 10), (40, 10), (60, 10)],
            &[("waterway", "weir"), ("height", "3")],
        );
        assert!(generate_waterway_civil(&mut editor, &way, 1.0));
        assert_eq!(
            editor.get_block_absolute(30, 3, 11),
            Some(LIGHT_GRAY_CONCRETE)
        );
        assert_eq!(editor.get_block_absolute(20, 3, 10), Some(WHITE_CONCRETE));
        assert_eq!(editor.get_block_absolute(20, 4, 10), Some(WHITE_CONCRETE));
        assert!(count_blocks(&editor, 0..60, 24..29, 0, &[LIGHT_GRAY_CONCRETE]) > 0);
    }

    #[test]
    fn embankment_is_a_grass_capped_trapezoid() {
        let xzbbox = XZBBox::rect_from_xz_lengths(120.0, 120.0).unwrap();
        let mut editor = test_editor(&xzbbox);
        let way = open_way(
            5,
            &[(0, 10), (20, 10), (40, 10), (60, 10)],
            &[("man_made", "embankment")],
        );
        assert!(generate_man_made_civil(
            &mut editor,
            &ProcessedElement::Way(way),
            1.0
        ));
        assert_eq!(editor.get_block_absolute(30, 4, 10), Some(GRAVEL));
        assert_eq!(editor.get_block_absolute(30, 4, 8), Some(GRASS_BLOCK));
        assert_eq!(editor.get_block_absolute(30, 1, 16), Some(DIRT));
        assert_eq!(editor.get_block_absolute(30, 2, 4), Some(STONE_BRICKS));
    }

    #[test]
    fn cooling_tower_is_a_hollow_hyperboloid_shell() {
        let xzbbox = XZBBox::rect_from_xz_lengths(60.0, 60.0).unwrap();
        let mut editor = test_editor(&xzbbox);
        let tower = node(
            6,
            30,
            30,
            &[("man_made", "cooling_tower"), ("height", "60")],
        );
        assert!(generate_man_made_node_civil(&mut editor, &tower, 1.0));
        assert_eq!(editor.get_block_absolute(55, 0, 30), Some(GRAY_CONCRETE));
        assert_eq!(editor.get_block_absolute(46, 59, 30), Some(WHITE_CONCRETE));
        assert_eq!(editor.get_block_absolute(30, 0, 30), None);
    }

    #[test]
    fn control_tower_has_a_concrete_shaft_and_a_glazed_cab() {
        let xzbbox = XZBBox::rect_from_xz_lengths(40.0, 40.0).unwrap();
        let mut editor = test_editor(&xzbbox);
        let way = rect_way(
            7,
            0,
            0,
            10,
            10,
            &[("aeroway", "control_tower"), ("height", "50")],
        );
        assert!(generate_aeroway_civil(&mut editor, &way, 1.0));
        assert_eq!(editor.get_block_absolute(4, 50, 4), Some(WHITE_CONCRETE));
        assert_eq!(
            editor.get_block_absolute(4, 45, 4),
            Some(LIGHT_GRAY_CONCRETE)
        );
        assert_eq!(
            editor.get_block_absolute(7, 51, 4),
            Some(LIGHT_BLUE_CONCRETE)
        );
        assert_eq!(editor.get_block_absolute(7, 51, 5), Some(GLASS));
        assert_eq!(
            editor.get_block_absolute(4, 53, 4),
            Some(LIGHT_GRAY_CONCRETE)
        );
        assert_eq!(editor.get_block_absolute(4, 55, 4), Some(IRON_BARS));
        assert_eq!(editor.get_block_absolute(4, 58, 4), Some(GLOWSTONE));
    }

    #[test]
    fn routing_claims_only_civil_tags() {
        let xzbbox = XZBBox::rect_from_xz_lengths(140.0, 140.0).unwrap();
        let mut editor = test_editor(&xzbbox);
        let river = open_way(8, &[(0, 10), (60, 10)], &[("waterway", "river")]);
        assert!(!generate_waterway_civil(&mut editor, &river, 1.0));
        let weir = open_way(9, &[(0, 30), (60, 30)], &[("waterway", "weir")]);
        assert!(generate_waterway_civil(&mut editor, &weir, 1.0));
        let dam = rect_way(10, 0, 50, 80, 70, &[("waterway", "dam"), ("height", "10")]);
        assert!(generate_waterway_civil(&mut editor, &dam, 1.0));

        let pier = rect_way(11, 0, 90, 20, 110, &[("man_made", "pier")]);
        assert!(!generate_man_made_civil(
            &mut editor,
            &ProcessedElement::Way(pier),
            1.0
        ));
        let embankment = open_way(12, &[(0, 120), (60, 120)], &[("man_made", "embankment")]);
        assert!(generate_man_made_civil(
            &mut editor,
            &ProcessedElement::Way(embankment),
            1.0
        ));
        let cooling_way = rect_way(
            13,
            100,
            0,
            120,
            20,
            &[("man_made", "cooling_tower"), ("height", "40")],
        );
        assert!(generate_man_made_civil(
            &mut editor,
            &ProcessedElement::Way(cooling_way),
            1.0
        ));
        let cooling_node = node(14, 120, 120, &[("man_made", "cooling_tower")]);
        assert!(generate_man_made_node_civil(
            &mut editor,
            &cooling_node,
            1.0
        ));
        let lighthouse = node(15, 10, 10, &[("man_made", "lighthouse")]);
        assert!(!generate_man_made_node_civil(&mut editor, &lighthouse, 1.0));
        let node_element = ProcessedElement::Node(node(16, 10, 10, &[("man_made", "dam")]));
        assert!(!generate_man_made_civil(&mut editor, &node_element, 1.0));

        let runway = rect_way(17, 0, 0, 60, 10, &[("aeroway", "runway")]);
        assert!(!generate_aeroway_civil(&mut editor, &runway, 1.0));
        let tower = rect_way(
            18,
            0,
            30,
            10,
            40,
            &[("aeroway", "control_tower"), ("height", "30")],
        );
        assert!(generate_aeroway_civil(&mut editor, &tower, 1.0));
    }
}
