//! Conversion between GCJ-02 ("Mars coordinates", used by AMap) and WGS-84.
//!
//! AMap vector data (POIs, road labels, building footprints) is in GCJ-02, while
//! Minecraft generation and OpenStreetMap use WGS-84, so coordinates coming from
//! AMap have to be shifted back before they are projected into world blocks.
//!
//! The forward offset is the well-known public transform, the same one used by
//! src/gui/js/bbox.js. It has no closed-form inverse, so the inverse is obtained
//! by fixed-point iteration.

const PI: f64 = std::f64::consts::PI;
/// Semi-major axis of the Krasovsky 1940 ellipsoid used by the GCJ transform.
const A: f64 = 6378245.0;
/// Eccentricity squared of the same ellipsoid.
// The WGS-84 eccentricity squared; the extra digits the reference formula carries are below
// f64 resolution here.
const EE: f64 = 0.006_693_421_622_965_943;

/// True when WGS-84 coordinates lie outside the region where the GCJ-02 offset applies.
pub fn out_of_china(lat: f64, lng: f64) -> bool {
    lng < 72.004 || lng > 137.8347 || lat < 0.8293 || lat > 55.8271
}

fn transform_lat(x: f64, y: f64) -> f64 {
    let mut ret = -100.0 + 2.0 * x + 3.0 * y + 0.2 * y * y + 0.1 * x * y + 0.2 * x.abs().sqrt();
    ret += (20.0 * (6.0 * x * PI).sin() + 20.0 * (2.0 * x * PI).sin()) * 2.0 / 3.0;
    ret += (20.0 * (y * PI).sin() + 40.0 * (y / 3.0 * PI).sin()) * 2.0 / 3.0;
    ret += (160.0 * (y / 12.0 * PI).sin() + 320.0 * (y * PI / 30.0).sin()) * 2.0 / 3.0;
    ret
}

fn transform_lng(x: f64, y: f64) -> f64 {
    let mut ret = 300.0 + x + 2.0 * y + 0.1 * x * x + 0.1 * x * y + 0.1 * x.abs().sqrt();
    ret += (20.0 * (6.0 * x * PI).sin() + 20.0 * (2.0 * x * PI).sin()) * 2.0 / 3.0;
    ret += (20.0 * (x * PI).sin() + 40.0 * (x / 3.0 * PI).sin()) * 2.0 / 3.0;
    ret += (150.0 * (x / 12.0 * PI).sin() + 300.0 * (x / 30.0 * PI).sin()) * 2.0 / 3.0;
    ret
}

/// WGS-84 to GCJ-02 offset at a point, as (lat delta, lng delta) in degrees.
fn offset(lat: f64, lng: f64) -> (f64, f64) {
    let d_lat = transform_lat(lng - 105.0, lat - 35.0);
    let d_lng = transform_lng(lng - 105.0, lat - 35.0);

    let rad_lat = lat / 180.0 * PI;
    let magic = 1.0 - EE * rad_lat.sin().powi(2);
    let sqrt_magic = magic.sqrt();

    let d_lat_out = (d_lat * 180.0) / ((A * (1.0 - EE)) / (magic * sqrt_magic) * PI);
    let d_lng_out = (d_lng * 180.0) / (A / sqrt_magic * rad_lat.cos() * PI);
    (d_lat_out, d_lng_out)
}

/// Convert GCJ-02 (lat, lng) to WGS-84 (lat, lng).
pub fn gcj02_to_wgs84(lat: f64, lng: f64) -> (f64, f64) {
    if out_of_china(lat, lng) {
        return (lat, lng);
    }
    let (mut w_lat, mut w_lng) = (lat, lng);
    // The offset varies slowly enough that a few iterations converge to well below a
    // centimetre; six is the customary number.
    for _ in 0..6 {
        let (d_lat, d_lng) = offset(w_lat, w_lng);
        w_lat = lat - d_lat;
        w_lng = lng - d_lng;
    }
    (w_lat, w_lng)
}

/// Convert WGS-84 (lat, lng) to GCJ-02 (lat, lng). Test mirror of the forward offset.
#[cfg(test)]
pub fn wgs84_to_gcj02(lat: f64, lng: f64) -> (f64, f64) {
    if out_of_china(lat, lng) {
        return (lat, lng);
    }
    let (d_lat, d_lng) = offset(lat, lng);
    (lat + d_lat, lng + d_lng)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: (f64, f64), expected: (f64, f64), tolerance: f64) {
        assert!(
            (actual.0 - expected.0).abs() < tolerance && (actual.1 - expected.1).abs() < tolerance,
            "expected {expected:?}, got {actual:?}"
        );
    }

    #[test]
    fn wgs84_to_gcj02_matches_known_pairs() {
        // Values computed with the same formulas as src/gui/js/bbox.js.
        for (wgs, gcj) in [
            ((39.9075, 116.391332), (39.9089012915, 116.3975731983)),
            ((39.908722, 116.397128), (39.9101254157, 116.4033714987)),
            ((39.9042, 116.4074), (39.9056033432, 116.4136422538)),
            ((22.8075, 113.55), (22.8045542736, 113.5551264642)),
        ] {
            assert_close(wgs84_to_gcj02(wgs.0, wgs.1), (gcj.0, gcj.1), 1e-8);
        }
    }

    #[test]
    fn gcj02_to_wgs84_matches_known_inverse() {
        assert_close(
            gcj02_to_wgs84(39.915, 116.404),
            (39.913596235609404, 116.39775575457485),
            1e-8,
        );
    }

    #[test]
    fn roundtrip_recovers_wgs84() {
        for (lat, lng) in [
            (39.9075, 116.391332),
            (39.908722, 116.397128),
            (22.8075, 113.55),
            (31.2304, 121.4737),
        ] {
            let gcj = wgs84_to_gcj02(lat, lng);
            let back = gcj02_to_wgs84(gcj.0, gcj.1);
            assert!(
                (back.0 - lat).abs() < 1e-9 && (back.1 - lng).abs() < 1e-9,
                "roundtrip drifted: {lat}, {lng} -> {gcj:?} -> {back:?}"
            );
        }
    }

    #[test]
    fn outside_china_is_unchanged() {
        for (lat, lng) in [
            (51.5074, -0.1278), // London
            (0.5, 100.0),       // below the southern bound
        ] {
            assert!(out_of_china(lat, lng));
            assert_eq!(wgs84_to_gcj02(lat, lng), (lat, lng));
            assert_eq!(gcj02_to_wgs84(lat, lng), (lat, lng));
        }
        // Beijing is inside, and the GCJ shift is several hundred metres.
        assert!(!out_of_china(39.9075, 116.391332));
        let gcj = wgs84_to_gcj02(39.9075, 116.391332);
        assert!((gcj.1 - 116.391332).abs() > 0.005);
        assert!((gcj.0 - 39.9075).abs() > 0.001);
    }
}
