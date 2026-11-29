#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn geometry_exactly_at_the_tolerance_boundary_agrees() {
    // A line along +x at y = 0; a vertical ray at y = tolerance passes at
    // exactly the tolerance, which the precise stage accepts (`dist <= tol`).
    let tolerance = 0.25;
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(0x7001));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(model_entity(
        1,
        SemanticGeometry::Line {
            start: p(0.0, 0.0, 0.0),
            end: p(10.0, 0.0, 0.0),
        },
        0,
    ))
    .unwrap();
    let db = b.finish().unwrap();
    let doc = DocumentId(0x7001);
    let index = PickIndex::build(&db, doc).unwrap();
    let options = PickOptions::new(tolerance).unwrap();
    for (offset, expect_hit) in [(tolerance, true), (tolerance + 1e-6, false)] {
        let ray = Ray3 {
            origin: p(5.0, offset, 100.0),
            direction: p(0.0, 0.0, -1.0),
        };
        let exhaustive = pick_ray_exhaustive(&db, doc, &ray, &options).unwrap();
        let indexed = pick_ray_with_index(&db, doc, &ray, &options, Some(&index)).unwrap();
        assert_eq!(indexed, exhaustive, "offset={offset}");
        assert_eq!(exhaustive.hit.is_some(), expect_hit, "offset={offset}");
    }
}
#[test]
pub(crate) fn candidates_exactly_on_a_chunk_boundary_agree() {
    // Geometry at exact quarter-unit multiples, picked by rays whose origin
    // is exactly on a grid boundary of the built index.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(0x7002));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for (i, (x, y)) in [
        (0.0, 0.0),
        (0.25, 0.25),
        (0.5, 0.0),
        (0.75, 0.5),
        (1.0, 1.0),
    ]
    .into_iter()
    .enumerate()
    {
        b.insert_entity(model_entity(
            10 + i as u128,
            SemanticGeometry::Point(p(x, y, 0.0)),
            i as i64,
        ))
        .unwrap();
    }
    let db = b.finish().unwrap();
    let doc = DocumentId(0x7002);
    let index = PickIndex::build(&db, doc).unwrap();
    let options = PickOptions::new(0.3).unwrap();
    for (x, y) in [(0.0, 0.0), (0.25, 0.25), (0.5, 0.5), (0.75, 0.25)] {
        let ray = Ray3 {
            origin: p(x, y, 50.0),
            direction: p(0.0, 0.0, -1.0),
        };
        let exhaustive = pick_ray_exhaustive(&db, doc, &ray, &options).unwrap();
        let indexed = pick_ray_with_index(&db, doc, &ray, &options, Some(&index)).unwrap();
        assert_eq!(indexed, exhaustive, "point=({x},{y})");
    }
}
#[test]
pub(crate) fn the_index_examines_fewer_items_on_a_large_scene() {
    // 100 x 50 = 5000 lines on a regular grid.
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(0x9001));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    let spacing = 1.0;
    let mut id = 1u128;
    for row in 0..50 {
        for col in 0..100 {
            let x = col as f64 * spacing;
            let y = row as f64 * spacing;
            b.insert_entity(model_entity(
                id,
                SemanticGeometry::Line {
                    start: p(x, y, 0.0),
                    end: p(x + 0.9, y, 0.0),
                },
                id as i64,
            ))
            .unwrap();
            id += 1;
        }
    }
    let db = b.finish().unwrap();
    let doc = DocumentId(0x9001);
    let index = PickIndex::build(&db, doc).unwrap();
    assert_eq!(index.item_count(), 5000);
    let options = PickOptions::new(1e-3).unwrap();
    // A vertical (2D orthographic) ray at one grid line: the broad phase
    // must hand the precise stage a handful of candidates, not all 5000.
    let ray = Ray3 {
        origin: p(3.1, 4.0, 1000.0),
        direction: p(0.0, 0.0, -1.0),
    };
    let indexed = pick_ray_with_index(&db, doc, &ray, &options, Some(&index)).unwrap();
    let stats = last_pick_stats().expect("a pick ran");
    assert!(stats.indexed, "the index path is used");
    assert_eq!(stats.items, 5000);
    assert!(
        stats.candidates < stats.items / 10,
        "candidates={} items={}",
        stats.candidates,
        stats.items
    );
    assert_eq!(
        indexed,
        pick_ray_exhaustive(&db, doc, &ray, &options).unwrap()
    );
}
#[test]
pub(crate) fn the_fallback_scan_is_used_and_correct_without_an_index() {
    let db = drawing();
    let doc = DocumentId(1);
    let options = PickOptions::new(0.05).unwrap();
    let ray = Ray3 {
        origin: p(0.0, 0.0, 0.0),
        direction: p(1.0, 0.0, 0.0),
    };
    let exhaustive = pick_ray_exhaustive(&db, doc, &ray, &options).unwrap();
    let fallback = pick_ray_with_index(&db, doc, &ray, &options, None).unwrap();
    assert_eq!(fallback, exhaustive);
    let stats = last_pick_stats().expect("a pick ran");
    assert!(!stats.indexed, "no index means the exhaustive fallback");
    assert_eq!(stats.candidates, stats.items);
}
#[test]
pub(crate) fn the_cached_indexed_pick_matches_the_exhaustive_reference() {
    let db = drawing();
    let doc = DocumentId(1);
    let options = PickOptions::new(0.05).unwrap();
    let ray = Ray3 {
        origin: p(0.0, 0.0, 0.0),
        direction: p(1.0, 0.0, 0.0),
    };
    let cached = pick_ray(&db, doc, &ray, &options).unwrap();
    let stats = last_pick_stats().expect("a pick ran");
    let exhaustive = pick_ray_exhaustive(&db, doc, &ray, &options).unwrap();
    assert_eq!(cached, exhaustive);
    assert!(stats.indexed);
}
