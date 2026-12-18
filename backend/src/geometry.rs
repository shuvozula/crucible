//! GeoJSON conversion helpers for canvas polygons.
//!
//! `work_centers.shape` and `work_stations.shape` are both `geometry(Polygon, 0)`
//! — SRID 0 (undefined planar), because canvas pixels are not geographic
//! coordinates (round 4, 2026-12-18; stations became polygons in round 4.5).
//! The wire format stays `[[x,y],…]`; these helpers convert at the API edge:
//! `ST_GeomFromGeoJSON` on write (the ring **must** be closed; callers wrap it
//! in `ST_SetSRID(..., 0)` — bare output is SRID 4326), `ST_AsGeoJSON` on read
//! (its output **includes** the closing point — strip it).

use serde_json::{json, Value};

/// Build the GeoJSON literal `ST_GeomFromGeoJSON` accepts — closes the ring.
pub fn polygon_geojson(points: &[[i32; 2]]) -> Value {
    let mut ring: Vec<Value> = points.iter().map(|[x, y]| json!([x, y])).collect();
    if let Some(&[x, y]) = points.first() {
        ring.push(json!([x, y]));
    }
    json!({ "type": "Polygon", "coordinates": [ring] })
}

/// Parse `ST_AsGeoJSON` output back to `[[x,y],…]`, dropping the closing point.
/// NULL / non-polygon input → empty vec (unset floor).
pub fn points_from_geojson(geo: &Value) -> Vec<[i32; 2]> {
    let mut pts: Vec<[i32; 2]> = Vec::new();
    if let Some(ring) = geo.get("coordinates").and_then(|c| c.get(0)).and_then(Value::as_array) {
        for p in ring {
            if let Some(xy) = p.as_array() {
                if let (Some(x), Some(y)) = (
                    xy.first().and_then(Value::as_i64),
                    xy.get(1).and_then(Value::as_i64),
                ) {
                    pts.push([x as i32, y as i32]);
                }
            }
        }
    }
    if pts.len() > 1 && pts.first() == pts.last() {
        pts.pop();
    }
    pts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geojson_closes_the_ring() {
        let geo = polygon_geojson(&[[0, 0], [10, 0], [10, 10]]);
        let ring = geo["coordinates"][0].as_array().expect("ring");
        assert_eq!(ring.len(), 4, "closing point appended");
        assert_eq!(ring[0], ring[3]);
    }

    #[test]
    fn points_strip_the_closing_point() {
        let geo = json!({
            "type": "Polygon",
            "coordinates": [[[0, 0], [10, 0], [10, 10], [0, 0]]]
        });
        assert_eq!(points_from_geojson(&geo), vec![[0, 0], [10, 0], [10, 10]]);
        assert!(points_from_geojson(&Value::Null).is_empty());
    }

    #[test]
    fn round_trip() {
        let pts = vec![[0, 0], [1000, 0], [1000, 350], [450, 350], [450, 700], [0, 700]];
        assert_eq!(points_from_geojson(&polygon_geojson(&pts)), pts);
    }
}