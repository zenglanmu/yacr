//! Unconnected point primitives become zero-length line pairs in the scene.

use super::*;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn points_representation(entity: u128, points: Vec<Point3>) -> DisplayRepresentation {
    let mut rep = line_representation(entity, Vec::new());
    rep.fragments[0].primitive = DisplayPrimitive::Points(Arc::from(points.into_boxed_slice()));
    rep
}

#[test]
fn points_become_one_lines_batch_of_zero_length_pairs() {
    let points = vec![p(1.0, 2.0, 3.0), p(4.0, 5.0, 6.0), p(7.0, 8.0, 9.0)];
    let mut rep = points_representation(11, points.clone());
    rep.fragments[0].color = [0.2, 0.4, 0.6];
    rep.fragments[0].color_unresolved = false;
    rep.fragments[0].alpha = 0.75;
    rep.fragments[0].draw_order = 42;
    rep.fragments[0].linetype = cad_db::LinetypePattern {
        elements: vec![1.0, -1.0],
        cycle: 2.0,
    };
    rep.fragments[0].linetype_unresolved = false;

    let delta = SceneCache::default().build(&rep, stamp()).unwrap();
    assert_eq!(delta.added.len(), 1);
    let batch = &delta.added[0];
    assert_eq!(batch.topology, RenderTopology::Lines);
    assert_eq!(batch.vertices.len(), 2 * points.len());
    let origin = points[0];
    assert_eq!(batch.local_origin, origin);
    for (index, point) in points.iter().enumerate() {
        let relative = [
            (point.x - origin.x) as f32,
            (point.y - origin.y) as f32,
            (point.z - origin.z) as f32,
        ];
        assert_eq!(batch.vertices[index * 2], relative);
        assert_eq!(batch.vertices[index * 2 + 1], relative);
    }
    assert_eq!(batch.color, [0.2, 0.4, 0.6]);
    assert_eq!(batch.alpha, 0.75);
    assert_eq!(batch.draw_order, 42);
    assert_eq!(batch.linetype, rep.fragments[0].linetype);
    assert_eq!(batch.sources, vec![rep.fragments[0].source.clone()]);
    assert!(batch.indices.is_empty());
    assert!(batch.normals.is_empty());
    assert!(batch.uvs.is_empty());
    assert!(batch.edges.is_empty());
    assert!(batch.conics.is_empty());
    assert!(batch.texture.is_none());
    assert!(!batch.text_glyph);
}

#[test]
fn a_single_point_yields_one_duplicated_pair() {
    let points = vec![p(10.0, 20.0, 30.0)];
    let rep = points_representation(12, points.clone());
    for compact in [false, true] {
        let mut cache = SceneCache::default();
        let delta = if compact {
            cache.build_compact(&rep, stamp())
        } else {
            cache.build(&rep, stamp())
        }
        .unwrap();
        assert_eq!(delta.added.len(), 1);
        let batch = &delta.added[0];
        assert_eq!(batch.topology, RenderTopology::Lines);
        assert_eq!(batch.vertices, vec![[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]]);
        assert_eq!(batch.local_origin, points[0]);
    }
}

#[test]
fn empty_points_are_skipped_without_error() {
    let rep = points_representation(13, Vec::new());
    for compact in [false, true] {
        let mut cache = SceneCache::default();
        let delta = if compact {
            cache.build_compact(&rep, stamp())
        } else {
            cache.build(&rep, stamp())
        }
        .unwrap();
        assert!(delta.added.is_empty());
    }
}

#[test]
fn compact_merges_points_into_adjacent_line_batches_without_connectors() {
    let p0 = p(0.0, 0.0, 0.0);
    let p1 = p(5.0, 0.0, 0.0);
    let p2 = p(10.0, 5.0, 0.0);
    // A line followed by two point fragments: one compact line batch, each
    // point duplicated in place.
    let mut rep = line_representation(1, vec![p0, p1]);
    rep.fragments[0].color = [0.1, 0.2, 0.3];
    rep.fragments[0].color_unresolved = false;
    let mut points_fragment = points_representation(2, vec![p2]).fragments.remove(0);
    points_fragment.color = [0.1, 0.2, 0.3];
    points_fragment.color_unresolved = false;
    rep.fragments.push(points_fragment);
    let mut second_points = points_representation(3, vec![p(20.0, 30.0, 0.0)])
        .fragments
        .remove(0);
    second_points.color = [0.1, 0.2, 0.3];
    second_points.color_unresolved = false;
    rep.fragments.push(second_points);

    let delta = SceneCache::default().build_compact(&rep, stamp()).unwrap();
    assert_eq!(delta.added.len(), 1);
    let batch = &delta.added[0];
    assert_eq!(batch.topology, RenderTopology::Lines);
    assert_eq!(
        batch.vertices,
        vec![
            [0.0, 0.0, 0.0],
            [5.0, 0.0, 0.0],
            [10.0, 5.0, 0.0],
            [10.0, 5.0, 0.0],
            [20.0, 30.0, 0.0],
            [20.0, 30.0, 0.0],
        ]
    );
    assert_eq!(batch.sources.len(), 3);

    // Non-compact keeps them as separate batches, each still duplicated.
    let separate = SceneCache::default().build(&rep, stamp()).unwrap();
    assert_eq!(separate.added.len(), 3);
    assert_eq!(separate.added[1].vertices.len(), 2);
    assert_eq!(separate.added[2].vertices.len(), 2);
}

#[test]
fn section_clipping_keeps_points_on_the_kept_side_and_drops_removed_points() {
    let rep = points_representation(
        14,
        vec![p(0.0, 0.0, -1.0), p(1.0, 0.0, 1.0), p(2.0, 0.0, 0.0)],
    );
    let mut delta = SceneCache::default().build(&rep, stamp()).unwrap();
    let plane = ClipPlane::new(p(0.0, 0.0, 0.0), p(0.0, 0.0, 1.0)).expect("unit normal");
    clip_delta(&mut delta, &plane);
    assert_eq!(delta.added.len(), 1);
    let batch = &delta.added[0];
    assert_eq!(batch.vertices.len(), 4, "two surviving points, duplicated");
    assert_eq!(
        batch.vertices,
        vec![
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 1.0],
            [2.0, 0.0, 1.0],
        ]
    );
}
