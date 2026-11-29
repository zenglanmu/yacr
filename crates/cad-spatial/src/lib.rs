//! CPU candidate lookup remains available to the WebGL2 path.
//!
//! Spec v2.0 §8.5: basic picking must not depend on GPU readback. This uniform
//! grid answers viewport-bounds and ray candidate queries without scanning the
//! whole drawing.

#![allow(unused_imports, unused_macros)]
use cad_domain::*;

pub mod chunk;
mod grid;
pub mod pick;
pub use chunk::ChunkGridIndex;
pub use pick::{
    hit_geometry, pick_closest, pick_closest_borrowed, pick_world_bounds, ray_segment_closest,
    ray_triangle, validate_ray, BackFacePolicy, GeometryHit, PickItem, PickOptions, PickOutcome,
    PickReport, SkippedGeometry, MAX_PICK_SEGMENTS, MIN_RAY_DIRECTION, REASON_FACE_SOURCES_ABSENT,
    REASON_FACE_SOURCE_MISSING, REASON_FACE_SOURCE_OUT_OF_RANGE,
};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod validation_tests {
    use super::*;

    fn entry(id: u128) -> SpatialEntry {
        SpatialEntry {
            source: SelectionRef {
                document: DocumentId(1),
                entity: EntityId(id),
                instance: InstancePath::default(),
                sub_element: None,
            },
            bounds: Bounds3 {
                min: Point3 {
                    x: -1.0,
                    y: -1.0,
                    z: -1.0,
                },
                max: Point3 {
                    x: 1.0,
                    y: 1.0,
                    z: 1.0,
                },
            },
        }
    }

    fn ray() -> Ray3 {
        Ray3 {
            origin: Point3 {
                x: -2.0,
                y: 0.0,
                z: 0.0,
            },
            direction: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        }
    }

    fn coordinate(point: &mut Point3, axis: usize) -> &mut f64 {
        match axis {
            0 => &mut point.x,
            1 => &mut point.y,
            _ => &mut point.z,
        }
    }

    fn invalid_bounds() -> Vec<Bounds3> {
        let valid = entry(1).bounds;
        let mut cases = Vec::new();
        for axis in 0..3 {
            for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut bounds = valid;
                *coordinate(&mut bounds.min, axis) = value;
                cases.push(bounds);
                let mut bounds = valid;
                *coordinate(&mut bounds.max, axis) = value;
                cases.push(bounds);
            }
            let mut bounds = valid;
            *coordinate(&mut bounds.min, axis) = 2.0;
            cases.push(bounds);
        }
        cases
    }

    #[test]
    fn invalid_rebuild_preserves_existing_index() {
        let original = entry(1);
        let mut index = GridSpatialIndex::new();
        index.rebuild(std::slice::from_ref(&original)).unwrap();
        for bounds in invalid_bounds() {
            let mut invalid = entry(3);
            invalid.bounds = bounds;
            assert!(matches!(
                index.rebuild(&[entry(2), invalid]),
                Err(CadError::InvalidInput(_))
            ));
            assert_eq!(index.entry_count(), 1);
            assert_eq!(
                index.query_bounds(&original.bounds).unwrap(),
                vec![original.source.clone()]
            );
            assert_eq!(
                index.ray_candidates(&ray()).unwrap(),
                vec![original.source.clone()]
            );
        }
    }

    #[test]
    fn invalid_update_preserves_removals_and_rejects_all_insertions() {
        let original = entry(1);
        let mut index = GridSpatialIndex::new();
        index.rebuild(std::slice::from_ref(&original)).unwrap();
        for bounds in invalid_bounds() {
            let mut invalid = entry(3);
            invalid.bounds = bounds;
            assert!(matches!(
                index.update(&[entry(2), invalid], std::slice::from_ref(&original.source)),
                Err(CadError::InvalidInput(_))
            ));
            assert_eq!(index.entry_count(), 1);
            assert_eq!(
                index.query_bounds(&original.bounds).unwrap(),
                vec![original.source.clone()]
            );
            assert_eq!(
                index.ray_candidates(&ray()).unwrap(),
                vec![original.source.clone()]
            );
        }
    }

    #[test]
    fn invalid_bounds_queries_are_errors_even_without_entries() {
        let mut index = GridSpatialIndex::new();
        for state in 0..3 {
            if state == 1 {
                index.rebuild(&[]).unwrap();
            } else if state == 2 {
                index.rebuild(&[entry(1)]).unwrap();
            }
            for bounds in invalid_bounds() {
                assert!(matches!(
                    index.query_bounds(&bounds),
                    Err(CadError::InvalidInput(_))
                ));
            }
        }
    }

    #[test]
    fn invalid_ray_queries_are_errors_even_without_entries() {
        let mut cases = Vec::new();
        for axis in 0..3 {
            for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut invalid = ray();
                *coordinate(&mut invalid.origin, axis) = value;
                cases.push(invalid);
                let mut invalid = ray();
                *coordinate(&mut invalid.direction, axis) = value;
                cases.push(invalid);
            }
        }
        for magnitude in [0.0, MIN_RAY_DIRECTION * 0.5] {
            let mut invalid = ray();
            invalid.direction.x = magnitude;
            cases.push(invalid);
        }
        let mut index = GridSpatialIndex::new();
        for state in 0..3 {
            if state == 1 {
                index.rebuild(&[]).unwrap();
            } else if state == 2 {
                index.rebuild(&[entry(1)]).unwrap();
            }
            for invalid in &cases {
                assert!(matches!(
                    index.ray_candidates(invalid),
                    Err(CadError::InvalidInput(_))
                ));
            }
        }
    }

    #[test]
    fn valid_empty_degenerate_bounds_and_threshold_ray_remain_supported() {
        let mut index = GridSpatialIndex::new();
        let mut point = entry(1);
        point.bounds.max = point.bounds.min;
        assert!(index.query_bounds(&point.bounds).unwrap().is_empty());
        assert!(index.ray_candidates(&ray()).unwrap().is_empty());
        index.rebuild(&[]).unwrap();
        assert!(index.query_bounds(&point.bounds).unwrap().is_empty());
        assert!(index.ray_candidates(&ray()).unwrap().is_empty());
        index.rebuild(std::slice::from_ref(&point)).unwrap();
        assert_eq!(
            index.query_bounds(&point.bounds).unwrap(),
            vec![point.source.clone()]
        );
        let threshold_ray = Ray3 {
            origin: point.bounds.min,
            direction: Point3 {
                x: MIN_RAY_DIRECTION,
                y: 0.0,
                z: 0.0,
            },
        };
        assert_eq!(
            index.ray_candidates(&threshold_ray).unwrap(),
            vec![point.source.clone()]
        );
        let replacement = entry(2);
        index
            .update(
                std::slice::from_ref(&replacement),
                std::slice::from_ref(&point.source),
            )
            .unwrap();
        assert_eq!(index.entry_count(), 1);
        assert_eq!(
            index.query_bounds(&replacement.bounds).unwrap(),
            vec![replacement.source]
        );
        index.rebuild(&[]).unwrap();
        assert_eq!(index.entry_count(), 0);
        assert!(index.query_bounds(&point.bounds).unwrap().is_empty());
    }
}
#[path = "lib/lib_spatial_entry.rs"]
mod lib_spatial_entry;
pub(crate) use lib_spatial_entry::{intersects, ray_hits_aabb, source_key, validate_bounds};
pub use lib_spatial_entry::{
    GridSpatialIndex, PendingSpatialIndex, PickHit, SpatialEntry, SpatialIndex,
};
