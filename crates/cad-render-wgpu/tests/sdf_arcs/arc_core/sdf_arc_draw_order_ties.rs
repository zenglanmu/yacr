#![allow(unused_imports, unused_macros)]
use super::*;

/// Fence (e): draw order. An arc-vs-line equal-depth tie is decided by plan
/// order (both `LessEqual` + depth write), sampled at **two** pixels where the
/// line crosses the ring and in **both** orders; an arc wins an equal-depth tie
/// against a mesh (`Less`).
#[test]
pub(crate) fn sdf_arc_draw_order_ties() {
    let Some(gpu0) = gpu() else {
        return;
    };
    drop(gpu0);
    let red = [1.0, 0.0, 0.0];
    let blue = [0.0, 0.0, 1.0];

    // A horizontal line along `y = 0` crossing the circle at `(-40, 0)` and
    // `(40, 0)`, same z, so the two crossings are equal-depth ties.
    let render_pair = |arc_first: bool| -> Vec<[u8; 4]> {
        let Some(gpu) = gpu() else {
            return vec![[0, 0, 0, 0]; 2];
        };
        let mut renderer = init(gpu);
        let base = Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        let mut conic = conic_batch(vec![circle(base, 40.0)], 1);
        conic.color = red;
        let mut line = RenderBatch {
            uvs: Vec::new(),
            texture: None,
            pbr: None,
            local_origin: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            topology: RenderTopology::Lines,
            vertices: vec![[-50.0, 0.0, 0.0], [50.0, 0.0, 0.0]],
            normals: Vec::new(),
            colors: Vec::new(),
            indices: Vec::new(),
            edges: Vec::new(),
            conics: Vec::new(),
            mirrored: false,
            alpha: 1.0,
            color: blue,
            color_unresolved: false,
            lineweight: 0.0,
            lineweight_unresolved: false,
            linetype: LinetypePattern::continuous(),
            linetype_unresolved: false,
            sources: vec![source(2)],
            draw_order: 0,
            text_glyph: false,
        };
        // Both at draw_order 0: upload order is the plan tie-break.
        let batches = if arc_first {
            vec![conic.clone(), line.clone()]
        } else {
            line.color = blue;
            let mut first = line.clone();
            first.draw_order = 0;
            vec![first, conic.clone()]
        };
        let _ = &mut line;
        let cam = aligned_camera(base, 0.5);
        renderer.upload(&scene(batches)).expect("upload tie scene");
        let target = RenderTarget::new(SIZE, SIZE);
        renderer.render(cam, &target).expect("render tie scene");
        let image = renderer.read_target_rgba().unwrap();
        // Both crossings of the line with the ring.
        [(-40.0, 0.0), (40.0, 0.0)]
            .iter()
            .map(|&(wx, wy)| {
                let (sx, sy) = pixel_at(&cam, wx, wy);
                image.pixel(sx, sy)
            })
            .collect()
    };

    let line_after = render_pair(true);
    let arc_after = render_pair(false);
    for (sample, pixel) in line_after.iter().enumerate() {
        assert!(
            pixel[2] > pixel[0].saturating_add(40) && pixel[0] < 40,
            "sample {sample}: a line drawn after the arc must win the equal-depth tie \
             (blue-dominant), got {pixel:?}"
        );
    }
    for (sample, pixel) in arc_after.iter().enumerate() {
        // The arc now rasterises opaquely (triangle filter, peak 1.0), so an arc
        // drawn after the line replaces it: red-dominant, not a red+blue blend.
        assert!(
            pixel[0] > pixel[2].saturating_add(40) && pixel[2] < 40,
            "sample {sample}: an arc drawn after the line must win the depth test and replace it \
             (red-dominant), got {pixel:?}"
        );
    }
    assert_ne!(
        line_after, arc_after,
        "the tie order must change the pixels"
    );

    // Arc vs mesh at equal depth: the arc (`LessEqual`) wins regardless of order.
    let arc_vs_mesh = || -> [u8; 4] {
        let Some(gpu) = gpu() else {
            return [0, 0, 0, 0];
        };
        let mut renderer = init(gpu);
        let base = Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        let mut conic = conic_batch(vec![circle(base, 40.0)], 1);
        conic.color = red;
        // A quad covering the whole view, same z, drawn first.
        let mesh = RenderBatch {
            uvs: Vec::new(),
            texture: None,
            pbr: None,
            local_origin: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            topology: RenderTopology::Mesh,
            vertices: vec![
                [-60.0, -60.0, 0.0],
                [-60.0, 60.0, 0.0],
                [60.0, 60.0, 0.0],
                [60.0, -60.0, 0.0],
            ],
            normals: vec![[0.0, 0.0, 1.0]; 4],
            colors: Vec::new(),
            indices: vec![[0, 2, 1], [0, 3, 2]],
            edges: Vec::new(),
            conics: Vec::new(),
            mirrored: false,
            alpha: 1.0,
            color: blue,
            color_unresolved: false,
            lineweight: 0.0,
            lineweight_unresolved: false,
            linetype: LinetypePattern::continuous(),
            linetype_unresolved: false,
            sources: vec![source(3)],
            draw_order: 0,
            text_glyph: false,
        };
        let cam = aligned_camera(base, 0.5);
        renderer.upload(&scene(vec![mesh, conic])).expect("upload");
        let target = RenderTarget::new(SIZE, SIZE);
        renderer.render(cam, &target).expect("render");
        let image = renderer.read_target_rgba().unwrap();
        let (sx, sy) = pixel_at(&cam, 40.0, 0.0);
        image.pixel(sx, sy)
    };
    let tie = arc_vs_mesh();
    assert!(
        tie[0] > tie[2].saturating_add(40),
        "the arc must win the equal-depth tie against a mesh (its red ink must replace it), \
         got {tie:?}"
    );
}
/// Fence (f): determinism and a camera move never re-uploads a conic stream.
#[test]
pub(crate) fn sdf_arc_determinism_and_camera_move_is_static() {
    let Some(gpu) = gpu() else {
        return;
    };
    let mut renderer = init(gpu);
    let base = Point3 {
        x: 100_000.0,
        y: 100_000.0,
        z: 0.0,
    };
    renderer
        .upload(&scene(vec![conic_batch(
            vec![circle(base, 40.0), arc(base, 25.0, 0.0, 2.0)],
            1,
        )]))
        .expect("upload conic batch");
    assert_eq!(renderer.arc_stream_count(), 1);
    assert_eq!(renderer.arc_instance_count(), 2);

    let target = RenderTarget::new(SIZE, SIZE);
    let cam = aligned_camera(base, 0.5);
    renderer.render(cam, &target).expect("render");
    let first = renderer.read_target_rgba().unwrap();
    let uploads_after_first = renderer.arc_stream_uploads();

    // Determinism: a second identical render is byte-identical.
    renderer.render(cam, &target).expect("render again");
    let second = renderer.read_target_rgba().unwrap();
    assert_eq!(
        first.pixels, second.pixels,
        "the same scene must be deterministic"
    );

    // Pan/zoom: 5 camera moves never re-upload a conic stream.
    for i in 0..5 {
        let moved = camera(
            Point3 {
                x: base.x + i as f64 * 3.0,
                y: base.y - i as f64 * 2.0,
                z: 0.0,
            },
            0.5 + i as f64 * 0.1,
        );
        renderer.render(moved, &target).expect("render panned");
        assert_eq!(
            renderer.arc_stream_uploads(),
            uploads_after_first,
            "a camera move must not re-upload a conic stream"
        );
    }
}
