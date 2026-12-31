#![allow(unused_imports, unused_macros)]
use super::*;
use crate::export::ExportFormat;

/// Write `INSERT → ACAD_FILTER → SPATIAL → SPATIAL_FILTER` for one reference.
///
/// `insert` is the handle of the just-built `INSERT`; the returned handle is its
/// extension dictionary, which the caller stores on the entity's common data
/// (that group is what makes the chain reachable from the record). Boundary
/// points are written in the reference's container space — the space the
/// inverse block transform maps back from — so the reader recovers exactly the
/// stored block-local ring.
///
/// A plain clip (`inside == true`) writes the drawn ring as the filter's
/// boundary. An inverted clip (`inside == false`) writes two things: the
/// filter's boundary is the **kept** region (the frame-with-hole polygon built
/// by [`inverted_stored_boundary`]), and the filter's extension dictionary gets
/// the `ACAD_XREC_ROUNDTRIP` record through
/// `CadDocument::set_inverted_clip(filter, drawn)`, which stores the drawn ring
/// plus a copy of the stored boundary. The `SPATIAL_FILTER`'s
/// extension-dictionary link and reactor chain are written for DXF and binary
/// DWG alike: acadrust 0.7.0 carries the link through the object's common
/// data, and the vendored copy passes the filter's reactors and extension
/// dictionary explicitly (`vendor/acadrust/PATCH.md`, recorded in
/// `docs/acadrust-patches.md`). One write path therefore serves both formats,
/// and no clip is silently written as a plain inside clip on the stored
/// polygon.
///
/// The second return value is a **depth-only** loss: the boundary was written,
/// but `BlockClip`'s front/back distances could not be expressed as WCS lengths
/// (the reference has no positive finite `z` scale). The caller records it as
/// `export.xclip_depth_dropped`, so a depth-only loss never reads as "no clip".
pub(crate) fn write_clip(
    doc: &mut CadDocument,
    insert: Handle,
    clip: &BlockClip,
    placement: &Transform3,
    _format: ExportFormat,
) -> Result<(Handle, Option<String>), String> {
    if clip.vertices.len() < 2 {
        return Err(format!(
            "the stored boundary has {} point(s); a rectangle needs two opposite corners and a \
             polygon at least three",
            clip.vertices.len()
        ));
    }
    let inverse = placement.inverse().ok_or_else(|| {
        "the reference transform is singular, so the WCS → block transform the filter stores does \
         not exist"
            .to_string()
    })?;
    let mut boundary = Vec::with_capacity(clip.vertices.len());
    for vertex in &clip.vertices {
        let point = placement.apply_point(Point3 {
            x: vertex[0],
            y: vertex[1],
            z: 0.0,
        });
        if !point.x.is_finite() || !point.y.is_finite() || !point.z.is_finite() {
            return Err(
                "a stored boundary point maps to a non-finite point under the reference transform"
                    .into(),
            );
        }
        boundary.push(Vector2::new(point.x, point.y));
    }

    // An inverted clip keeps the region outside the drawn boundary. The format
    // has one boundary ring per filter, so the stored ring is the complement
    // polygon (frame minus hole, joined by a slit) and the drawn ring goes to
    // `set_inverted_clip` once the filter is in the document.
    let stored = if clip.inside {
        None
    } else {
        Some(inverted_stored_boundary(&boundary)?)
    };

    let xdict_handle = doc.allocate_handle();
    let filter_handle = doc.allocate_handle();
    let spatial_handle = doc.allocate_handle();

    let mut xdict = Dictionary::new();
    xdict.handle = xdict_handle;
    xdict.owner = insert;
    xdict.add_entry("ACAD_FILTER", filter_handle);

    let mut filter = Dictionary::new();
    filter.handle = filter_handle;
    filter.owner = xdict_handle;
    filter.add_entry("SPATIAL", spatial_handle);

    let mut spatial = SpatialFilter::new();
    spatial.handle = spatial_handle;
    spatial.owner = filter_handle;
    spatial.boundary_points = match &stored {
        Some(stored) => stored.clone(),
        None => boundary.clone(),
    };
    spatial.normal = Vector3::UNIT_Z;
    spatial.display_enabled = clip.visible;
    spatial.inverse_block_transform = Matrix4 { m: inverse.matrix };
    // Front/back clip distances (groups 72/40 and 73/41). `BlockClip` stores them
    // as a block-local z band, so each present side becomes the WCS length the
    // filter carries (the reference's positive z scale) **and** its enabled flag:
    // acadrust writes flag `72`/`73` from `Some`, which is exactly the
    // "distance only with its flag" rule the format requires — a one-sided band
    // sets one flag and one distance, never a distance without a flag.
    let mut depth_loss = None;
    match depth_world(placement, clip) {
        Ok((front, back)) => {
            spatial.front_clip = front;
            spatial.back_clip = back;
        }
        Err(reason) => depth_loss = Some(reason),
    }

    doc.objects
        .insert(xdict_handle, ObjectType::Dictionary(xdict));
    doc.objects
        .insert(filter_handle, ObjectType::Dictionary(filter));
    doc.objects
        .insert(spatial_handle, ObjectType::SpatialFilter(Box::new(spatial)));
    if !clip.inside {
        // acadrust stores the drawn ring as `ACAD_INVERTEDCLIP_ROUNDTRIP` and a
        // copy of the filter's boundary as `ACAD_INVERTEDCLIP_ROUNDTRIP_COMPARE`.
        // `None` means it did nothing (the filter is not a SPATIAL_FILTER of the
        // document, or the boundary has fewer than two points); both are ruled
        // out above, but if it ever refuses, the chain is removed again so a
        // refused inverted clip leaves zero writes.
        if doc.set_inverted_clip(spatial_handle, &boundary).is_none() {
            doc.objects.remove(&xdict_handle);
            doc.objects.remove(&filter_handle);
            doc.objects.remove(&spatial_handle);
            return Err(
                "acadrust refused to record the inverted clip's drawn boundary in the \
                 SPATIAL_FILTER's ACAD_XREC_ROUNDTRIP record"
                    .into(),
            );
        }
    }
    // The `ACAD_FILTER` dictionary owns the filter and lists it as its
    // persistent reactor, the way AutoCAD writes the record (`{ACAD_REACTORS`
    // names the dictionary, then the owner group repeats it). The DWG writer
    // takes it from the document side map.
    doc.add_object_reactor(spatial_handle, filter_handle);
    Ok((xdict_handle, depth_loss))
}

/// Build the stored (kept) boundary of an inverted clip from the boundary that
/// was drawn, in the filter's boundary coordinates (the container/WCS points).
///
/// AutoCAD stores one boundary ring per clip; for an inverted clip that ring is
/// the region that **stays**: a frame around the block with the drawn boundary
/// cut out as a hole, the frame and the hole joined by a hairline slit, so a
/// program that knows nothing of the round-trip record still clips to the right
/// picture. acadrust's `CadDocument::set_inverted_clip` does not build that
/// ring: it stores the drawn boundary and a copy of whatever
/// `SpatialFilter::boundary_points` holds as the two lists of the
/// `ACAD_XREC_ROUNDTRIP` record, and `inverted_clip` only reports the clip
/// while that copy still equals the filter's boundary. The filter's boundary
/// therefore has to be this polygon, and the drawn ring goes to
/// `set_inverted_clip`.
///
/// `BlockClip` keeps only the drawn boundary, not a frame, so the frame is the
/// drawn boundary's bounding box grown by its larger side: deterministic and
/// strictly enclosing the hole on every side. The ring is the counter-clockwise
/// outer frame (closing vertex repeated), a slit to one hole vertex, the hole
/// ring in clockwise order (closing vertex repeated), and the slit back out as
/// the closing edge. Outer counter-clockwise with the hole clockwise leaves the
/// right region under both the even-odd and the non-zero winding rule.
///
/// Shapes with no faithful polygon are refused by name instead of fabricated: a
/// degenerate zero-area ring, a self-intersecting or folding ring, and a ring
/// from which no straight slit to the frame stays outside the hole.
fn inverted_stored_boundary(drawn: &[Vector2]) -> Result<Vec<Vector2>, String> {
    let points: Vec<[f64; 2]> = drawn.iter().map(|p| [p.x, p.y]).collect();
    let ring = if points.len() == 2 {
        rectangle_ring(points[0], points[1])?
    } else {
        normalized_polygon_ring(&points)?
    };
    let (min_x, max_x, min_y, max_y) = bounds(&ring);
    let extent = (max_x - min_x).max(max_y - min_y);
    if !extent.is_finite() || extent <= 0.0 {
        return Err(format!(
            "the drawn boundary has no extent (x {min_x}..{max_x}, y {min_y}..{max_y}), so no \
             frame around it can be built"
        ));
    }
    let margin = extent;
    let corners = [
        [min_x - margin, min_y - margin],
        [max_x + margin, min_y - margin],
        [max_x + margin, max_y + margin],
        [min_x - margin, max_y + margin],
    ];
    let (corner_index, hole_start) = slit_endpoints(&corners, &ring).ok_or_else(|| {
        "no straight slit from the frame to a vertex of the drawn boundary stays outside the \
         boundary ring"
            .to_string()
    })?;
    let n = ring.len();
    let mut stored = Vec::with_capacity(n + 6);
    {
        let mut push = |point: [f64; 2]| stored.push(Vector2::new(point[0], point[1]));
        // The outer frame, counter-clockwise, closed at the corner the slit leaves.
        for step in 0..=4 {
            push(corners[(corner_index + step) % 4]);
        }
        // The slit to the hole, the hole clockwise, closed at its slit vertex; the
        // closing edge of the ring is the slit back out.
        for step in 0..n {
            push(ring[(hole_start + n - step) % n]);
        }
        push(ring[hole_start]);
    }
    Ok(stored)
}

/// The frame corner and the hole vertex a slit can join without crossing the
/// hole ring: the first pair, in frame-corner then ring order, whose segment
/// touches the ring only at its hole vertex.
fn slit_endpoints(corners: &[[f64; 2]; 4], ring: &[[f64; 2]]) -> Option<(usize, usize)> {
    let n = ring.len();
    for (corner_index, corner) in corners.iter().enumerate() {
        let corner = *corner;
        for hole_start in 0..n {
            let hole = ring[hole_start];
            let clear = ring.iter().enumerate().all(|(index, vertex)| {
                index == hole_start || !point_on_segment(*vertex, corner, hole)
            }) && (0..n).all(|index| {
                let next = (index + 1) % n;
                if index == hole_start || next == hole_start {
                    // These edges meet the hole at the slit's own vertex.
                    return true;
                }
                !segments_intersect(corner, hole, ring[index], ring[next])
            });
            if clear {
                return Some((corner_index, hole_start));
            }
        }
    }
    None
}

/// A two-point rectangle as a counter-clockwise ring of its four corners.
fn rectangle_ring(a: [f64; 2], b: [f64; 2]) -> Result<Vec<[f64; 2]>, String> {
    let (min_x, max_x) = (a[0].min(b[0]), a[0].max(b[0]));
    let (min_y, max_y) = (a[1].min(b[1]), a[1].max(b[1]));
    let (width, height) = (max_x - min_x, max_y - min_y);
    if !width.is_finite() || width <= 0.0 || !height.is_finite() || height <= 0.0 {
        return Err(format!(
            "the drawn rectangle ({}, {})..({}, {}) encloses no area, so it makes no hole",
            a[0], a[1], b[0], b[1]
        ));
    }
    Ok(vec![
        [min_x, min_y],
        [max_x, min_y],
        [max_x, max_y],
        [min_x, max_y],
    ])
}

/// Normalize a drawn polygon ring: drop repeated closing and adjacent points,
/// refuse a ring that is not a simple polygon with area, and orient it
/// counter-clockwise.
fn normalized_polygon_ring(points: &[[f64; 2]]) -> Result<Vec<[f64; 2]>, String> {
    let mut ring: Vec<[f64; 2]> = Vec::with_capacity(points.len());
    for &point in points {
        if !point[0].is_finite() || !point[1].is_finite() {
            return Err("the drawn boundary has a non-finite point".into());
        }
        if ring.last() != Some(&point) {
            ring.push(point);
        }
    }
    while ring.len() > 1 && ring.first() == ring.last() {
        ring.pop();
    }
    if ring.len() < 3 {
        return Err(format!(
            "the drawn boundary has {} distinct point(s) after repeated closing and adjacent \
             points are removed; an inverted polygon clip needs at least three",
            ring.len()
        ));
    }
    let n = ring.len();
    for i in 0..n {
        let previous = ring[(i + n - 1) % n];
        let current = ring[i];
        let next = ring[(i + 1) % n];
        let incoming = sub(current, previous);
        let outgoing = sub(next, current);
        let scale = incoming[0]
            .abs()
            .max(incoming[1].abs())
            .max(outgoing[0].abs())
            .max(outgoing[1].abs())
            .max(1.0);
        if cross(incoming, outgoing).abs() <= 1e-12 * scale * scale && dot(incoming, outgoing) < 0.0
        {
            return Err(format!(
                "the drawn boundary folds back on itself at vertex {i} ({current:?}), so it is \
                 not a simple polygon ring"
            ));
        }
    }
    for i in 0..n {
        let a = ring[i];
        let b = ring[(i + 1) % n];
        for j in (i + 1)..n {
            if j == i + 1 || (i == 0 && j == n - 1) {
                continue;
            }
            let c = ring[j];
            let d = ring[(j + 1) % n];
            if segments_intersect(a, b, c, d) {
                return Err(format!(
                    "the drawn boundary intersects itself between edges {i} and {j}, so the hole \
                     of an inverted clip is not a simple polygon ring"
                ));
            }
        }
    }
    let (min_x, max_x, min_y, max_y) = bounds(&ring);
    let extent = (max_x - min_x).max(max_y - min_y);
    let area = signed_area(&ring);
    if !extent.is_finite()
        || extent <= 0.0
        || !area.is_finite()
        || area.abs() <= 1e-12 * extent * extent
    {
        return Err(format!(
            "the drawn boundary encloses no area (signed area {area}), so it makes no hole"
        ));
    }
    if area < 0.0 {
        ring.reverse();
    }
    Ok(ring)
}

fn bounds(ring: &[[f64; 2]]) -> (f64, f64, f64, f64) {
    let (mut min_x, mut max_x, mut min_y, mut max_y) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for point in ring {
        min_x = min_x.min(point[0]);
        max_x = max_x.max(point[0]);
        min_y = min_y.min(point[1]);
        max_y = max_y.max(point[1]);
    }
    (min_x, max_x, min_y, max_y)
}

fn signed_area(ring: &[[f64; 2]]) -> f64 {
    let n = ring.len();
    (0..n)
        .map(|index| {
            let a = ring[index];
            let b = ring[(index + 1) % n];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        / 2.0
}

fn sub(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

fn cross(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// Whether `p` lies on the closed segment `a`–`b`, within a coordinate-relative
/// tolerance so a joint written through a file still counts as touching.
fn point_on_segment(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> bool {
    let ab = sub(b, a);
    let ap = sub(p, a);
    let scale = ab[0].abs().max(ab[1].abs()).max(1.0);
    if cross(ab, ap).abs() > 1e-12 * scale * scale {
        return false;
    }
    let length_squared = dot(ab, ab);
    if length_squared <= 0.0 {
        return false;
    }
    let t = dot(ap, ab) / length_squared;
    (-1e-12..=1.0 + 1e-12).contains(&t)
}

/// Whether two closed segments meet anywhere (crossing, touching or overlapping).
fn segments_intersect(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let ab = sub(b, a);
    let cd = sub(d, c);
    let scale = ab[0]
        .abs()
        .max(ab[1].abs())
        .max(cd[0].abs())
        .max(cd[1].abs())
        .max(1.0);
    let tolerance = 1e-12 * scale * scale;
    let o1 = cross(ab, sub(c, a));
    let o2 = cross(ab, sub(d, a));
    let o3 = cross(cd, sub(a, c));
    let o4 = cross(cd, sub(b, c));
    let straddle =
        |p: f64, q: f64| (p > tolerance && q < -tolerance) || (p < -tolerance && q > tolerance);
    if straddle(o1, o2) && straddle(o3, o4) {
        return true;
    }
    point_on_segment(c, a, b)
        || point_on_segment(d, a, b)
        || point_on_segment(a, c, d)
        || point_on_segment(b, c, d)
}
/// Convert a stored block-local depth band into the WCS distances the filter
/// carries, or name why the format cannot carry them.
///
/// The filter's distances run along the boundary's normal (written as `+Z`) from
/// the boundary plane, which is the reference's local `z = 0`, so the length is
/// the reference's `z` scale times the stored distance. A reference whose `z`
/// axis is not a positive finite scale (a degenerate or mirrored placement) has
/// no such length; the caller keeps the written boundary and reports the depth
/// band by name instead of inventing a value.
pub(crate) fn depth_world(
    placement: &Transform3,
    clip: &BlockClip,
) -> Result<(Option<f64>, Option<f64>), String> {
    if clip.front_clip.is_none() && clip.back_clip.is_none() {
        return Ok((None, None));
    }
    let origin = placement.apply_point(Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    });
    let unit = placement.apply_point(Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    });
    let scale = unit.z - origin.z;
    if !scale.is_finite() || scale <= 0.0 {
        return Err(format!(
            "the reference maps the block's +Z to a {} z scale, so the stored front/back \
             distances ({}..{}) have no WCS length the SPATIAL_FILTER groups 40/41 can carry",
            if scale.is_finite() {
                scale.to_string()
            } else {
                "non-finite".to_string()
            },
            clip.front_clip
                .map_or("-inf".to_string(), |value| value.to_string()),
            clip.back_clip
                .map_or("inf".to_string(), |value| value.to_string())
        ));
    }
    let map = |distance: Option<f64>| distance.map(|value| value * scale);
    Ok((map(clip.front_clip), map(clip.back_clip)))
}
