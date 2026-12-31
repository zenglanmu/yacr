#![allow(unused_imports, unused_macros)]
use super::*;

/// Write `INSERT → ACAD_FILTER → SPATIAL → SPATIAL_FILTER` for one reference.
///
/// `insert` is the handle of the just-built `INSERT`; the returned handle is its
/// extension dictionary, which the caller stores on the entity's common data
/// (that group is what makes the chain reachable from the record). Boundary
/// points are written in the reference's container space — the space the
/// inverse block transform maps back from — so the reader recovers exactly the
/// stored block-local ring.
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
) -> Result<(Handle, Option<String>), String> {
    if !clip.inside {
        return Err(
            "the stored clip is inverted (XCLIP INVERT); acadrust 0.7.0 can write the \
             ACAD_INVERTEDCLIP_ROUNDTRIP record, but the stored model keeps only the drawn \
             boundary, not the complement polygon the filter's boundary points must hold, so \
             the inverted clip cannot be written faithfully"
                .into(),
        );
    }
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
    spatial.boundary_points = boundary;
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
    Ok((xdict_handle, depth_loss))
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
