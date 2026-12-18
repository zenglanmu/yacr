#![allow(unused_imports, unused_macros)]
use super::*;

/// Explode one INSERT into its **direct** block members, baking the placement
/// transform into each (ADR 0016 decision G).
///
/// The walk is **exactly one level**: a member that is itself a block reference
/// (a nested INSERT) is emitted **as a block reference** with its own transform
/// composed with the placement, and its contents are produced only by exploding
/// that reference again — AutoCAD's "remove one grouping level at a time".
///
/// Because the walk never descends into a member's block definition, the export
/// layer's block-reference **cycle stack** and **depth cap are not needed here**:
/// a self-referential block exploded once simply yields the self-reference again,
/// so no infinite loop exists. (This deliberately differs from the export layer,
/// which flattens a block reference to leaf geometry.)
///
/// Members keep their own block-definition layer. The placement is baked through
/// the existing [`transform_geometry`] surface, which handles `Line`, a
/// straight-segment `Polyline`, `Point`, `Mesh`, `Spline`, `Image`, `Mask` and
/// the similarity-only conics exactly.
///
/// **Non-uniform scale.** AutoCAD warns that a non-uniformly scaled block's
/// exploded result may be unexpected; this build implements the deterministic
/// subset instead of refusing the whole reference:
///
/// * every member whose geometry has an exact image under the composed transform
///   is placed (the `transform_geometry` surface above);
/// * a `Circle`/`Arc`/`Ellipse` member whose exact image is an **ellipse** (or an
///   elliptical arc) is converted to one — the domain's `Ellipse { normal,
///   major_axis, ratio, start, sweep }` represents it exactly, so nothing is
///   approximated;
/// * any other member (a `Text` whose glyphs would be sheared, a polyline with
///   bulge arcs, a `Shape`/`Opaque`/`Compound`) is a **named refusal listing the
///   member id and kind**, and the whole command writes nothing.
///
/// A plain (non-nested) MINSERT never reaches this function: it imports as a
/// `Compound(Insert…)` and is refused by [`explode_compound`]. An XREF block
/// reference is refused here by name. Block attribute values are dropped (this
/// list is preserved, and the exploded reference's own values are dropped
/// (`BURST` is the value-preserving command).
pub(crate) fn explode_insert(
    drawing: &DrawingDatabase,
    parent: &DbEntity,
    block: BlockId,
    transform: &Transform3,
    explode_mode: bool,
    out: &mut Vec<Produced>,
) -> CadResult<()> {
    // AutoCAD cannot explode an external reference, and this build has no
    // meaningful decomposition of one: refuse by name instead of emitting the
    // xref's cached members as ordinary geometry.
    if drawing.is_xref_block(block) {
        return Err(CadError::Unsupported(
            "EXPLODE refuses an XREF block reference: an external reference cannot be \
             exploded into this drawing's own entities"
                .into(),
        ));
    }
    let definition = drawing.block(block).ok_or_else(|| {
        CadError::Unsupported(format!("EXPLODE: block {block:?} is not in the database"))
    })?;
    let uniform = transform.is_uniform_scale(INSERT_SIMILARITY_TOLERANCE);
    if !uniform && !explode_mode {
        return Err(CadError::Unsupported(
            "EXPLODE explode.expmode_off: this INSERT is non-uniformly scaled and EXPLMODE is 0, \
             so this build does not explode it; set EXPLMODE 1 (`SETVAR EXPLMODE 1` or \
             `EXPLODE MODE 1`) to decompose its representable subset. Nothing was written"
                .into(),
        ));
    }
    // Dynamic-block visibility follows the export layer's active-state rule; a
    // block without a descriptor exposes every member.
    let members: Vec<EntityId> = match drawing.block_visible_entities(block) {
        Some(visible) => visible,
        None => definition.entities.clone(),
    };
    for member in &members {
        let child = drawing.entity(*member).ok_or_else(|| {
            CadError::Unsupported(format!(
                "EXPLODE: block member {} is not in the database",
                member.0
            ))
        })?;
        // An in-block MULTILEADER is refused explicitly by its stored type key,
        // not as a side effect of `transform_geometry`: the variant now has a
        // transform arm, so relying on that refusal would silently change the
        // behaviour (ADR 0019 decision G).
        if child.object.type_key == "AcDbMultiLeader" {
            return Err(CadError::Unsupported(format!(
                "EXPLODE refuses the in-block {} by type_key: a block member is not \
                 decomposed (only a top-level MULTILEADER becomes its display children)",
                child.object.type_key
            )));
        }
        match &child.geometry {
            // A nested block reference stays a reference: only the placement is
            // composed into its transform, and its contents await another EXPLODE.
            SemanticGeometry::Insert {
                block: nested,
                transform: nested_transform,
                attributes: nested_attributes,
            } => {
                let geometry = SemanticGeometry::Insert {
                    block: *nested,
                    transform: transform.matrix_mul(nested_transform),
                    attributes: nested_attributes.clone(),
                };
                push_block_member(drawing, parent, child, parent.space.clone(), geometry, out)?;
            }
            other => {
                let placed = match transform_geometry(other, transform) {
                    Ok(placed) => placed,
                    // A non-uniform scale has an exact affine image for every
                    // conic; the shared transform surface refuses it because it
                    // is a similarity-only API, so the deterministic subset is
                    // completed here.
                    Err(CadError::Unsupported(_)) if !uniform => {
                        affine_conic_image(other, transform).ok_or_else(|| {
                            CadError::Unsupported(format!(
                                "EXPLODE cannot place block member {} ({}): its exact image \
                                 under the non-uniform placement is not representable",
                                member.0,
                                geometry_kind(other)
                            ))
                        })?
                    }
                    Err(error) => {
                        return Err(CadError::Unsupported(format!(
                            "EXPLODE cannot place block member {} ({}): {error}",
                            member.0,
                            geometry_kind(other)
                        )))
                    }
                };
                push_block_member(drawing, parent, child, parent.space.clone(), placed, out)?;
            }
        }
    }
    Ok(())
}
/// The exact affine image of a `Circle`/`Arc`/`Ellipse` as an `Ellipse`, or
/// `None` when the image collapses (or the source kind is not a conic).
///
/// The source is written as `center + cos θ · p + sin θ · q` (the same
/// parameterisation the tessellator uses: the AutoCAD arbitrary-axis frame for a
/// circle/arc, the stored major/minor vectors for an ellipse). An affine map
/// sends that to `center' + cos θ · p' + sin θ · q'`, which is an ellipse with
/// conjugate semi-diameters `p'`/`q'`. The principal axes come from the 2×2
/// eigenproblem of `(p·p, p·q, q·q)`; `normal` is the oriented plane normal
/// `p' × q'`, so a mirror reverses it exactly like the similarity path does.
/// The parameter offset between `θ` and the ellipse's own `start` is read from
/// the transformed start point; the sweep magnitude and sign are preserved
/// (the parameter map has slope +1 in both directions).
pub(crate) fn affine_conic_image(
    geometry: &SemanticGeometry,
    transform: &Transform3,
) -> Option<SemanticGeometry> {
    let (center, _normal, p, q, start, sweep) = match geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            let (u, v, _) = cad_geometry::arbitrary_axis(*normal);
            (
                *center,
                *normal,
                cad_geometry::scale(u, radius.abs()),
                cad_geometry::scale(v, radius.abs()),
                0.0,
                std::f64::consts::TAU,
            )
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            let (u, v, _) = cad_geometry::arbitrary_axis(*normal);
            (
                *center,
                *normal,
                cad_geometry::scale(u, radius.abs()),
                cad_geometry::scale(v, radius.abs()),
                *start,
                *sweep,
            )
        }
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            let major_len = cad_geometry::length(*major_axis);
            if major_len < 1e-12 {
                return None;
            }
            let u = cad_geometry::scale(*major_axis, 1.0 / major_len);
            // `minor = cross(normal, major_unit)`, the domain's own rule.
            let minor_unit =
                cad_geometry::normalize(cad_geometry::cross(cad_geometry::normalize(*normal), u));
            (
                *center,
                *normal,
                *major_axis,
                cad_geometry::scale(minor_unit, major_len * ratio.abs()),
                *start,
                *sweep,
            )
        }
        _ => return None,
    };

    let p = transform.apply_vector(p);
    let q = transform.apply_vector(q);
    let a = cad_geometry::dot(p, p);
    let b = cad_geometry::dot(p, q);
    let c = cad_geometry::dot(q, q);
    let mean = (a + c) * 0.5;
    let spread = ((a - c) * 0.5).powi(2) + b * b;
    if !mean.is_finite() || !spread.is_finite() || spread < 0.0 {
        return None;
    }
    let root = spread.sqrt();
    let major_sq = mean + root;
    let minor_sq = mean - root;
    let major_len = major_sq.max(0.0).sqrt();
    let minor_len = minor_sq.max(0.0).sqrt();
    if !major_len.is_finite() || !minor_len.is_finite() || minor_len < 1e-12 {
        return None;
    }
    // Eigenvector of the major axis in the (p, q) parameter basis.
    let (w1, w2) = if b.abs() > 1e-12 {
        (b, major_sq - a)
    } else if a >= c {
        (1.0, 0.0)
    } else {
        (0.0, 1.0)
    };
    let norm = (w1 * w1 + w2 * w2).sqrt();
    if !norm.is_finite() || norm < 1e-12 {
        return None;
    }
    let (w1, w2) = (w1 / norm, w2 / norm);
    let major_dir = cad_geometry::normalize(cad_geometry::add(
        cad_geometry::scale(p, w1),
        cad_geometry::scale(q, w2),
    ));
    let normal_image = cad_geometry::cross(p, q);
    if cad_geometry::length(normal_image) < 1e-12 {
        return None;
    }
    let normal_image = cad_geometry::normalize(normal_image);
    let minor_dir = cad_geometry::normalize(cad_geometry::cross(normal_image, major_dir));
    if cad_geometry::length(minor_dir) < 1e-12 {
        return None;
    }
    // Read the ellipse parameter at the transformed start point.
    let start_offset = cad_geometry::add(
        cad_geometry::scale(p, start.cos()),
        cad_geometry::scale(q, start.sin()),
    );
    let new_start = (cad_geometry::dot(start_offset, minor_dir) / minor_len)
        .atan2(cad_geometry::dot(start_offset, major_dir) / major_len);
    let ratio = minor_len / major_len;
    if !new_start.is_finite() || !ratio.is_finite() || ratio <= 0.0 {
        return None;
    }
    Some(SemanticGeometry::Ellipse {
        center: transform.apply_point(center),
        normal: normal_image,
        major_axis: cad_geometry::scale(major_dir, major_len),
        ratio,
        start: new_start,
        sweep,
    })
}
/// `Compound` decomposition (one level).
///
/// A compound whose members are all `Insert` instances is the importer's
/// MINSERT representation (`rows × columns` cells). AutoCAD cannot explode a
/// MINSERT, so it is a named refusal rather than a silent fan-out into block
/// references.
pub(crate) fn explode_compound(
    source: &DbEntity,
    children: &[SemanticGeometry],
    out: &mut Vec<Produced>,
) -> CadResult<()> {
    if !children.is_empty()
        && children
            .iter()
            .all(|child| matches!(child, SemanticGeometry::Insert { .. }))
    {
        return Err(CadError::Unsupported(
            "EXPLODE refuses a MINSERT (an insert array imports as a Compound of Insert \
             instances): this build cannot explode a MINSERT"
                .into(),
        ));
    }
    refuse_compound_type_key(source)?;
    for child in children {
        push_produced(source.layer, source.space.clone(), child.clone(), out)?;
    }
    Ok(())
}
/// The exact `DIMENSION` decomposition: every derived display child becomes a
/// real entity on the dimension's layer, space and draw order, then the source
/// is deleted by the caller.
///
/// The display already holds the extension/dimension lines, the angular arc, the
/// arrowhead triangle meshes (the domain has no 2D-solid variant, so the arrow
/// stays a `MESH`; AutoCAD's exact output kind is NOT modelled) and the
/// measurement text. The text is produced as `TEXT`, not decomposed further.
/// Every child is exact display geometry; a child kind this build cannot stand
/// alone is a named refusal.
pub(crate) fn explode_dimension(
    source: &DbEntity,
    dimension: &cad_domain::DimensionGeometry,
    out: &mut Vec<Produced>,
) -> CadResult<()> {
    let display = dimension.display();
    if display.is_empty() {
        return Err(CadError::Unsupported(
            "EXPLODE cannot explode a DIMENSION with no derived display geometry".into(),
        ));
    }
    for child in display {
        push_display_child(
            source.layer,
            source.space.clone(),
            source.draw_order,
            None,
            child.clone(),
            out,
        )?;
    }
    Ok(())
}
/// The `MULTILEADER` decomposition: leader paths, arrowhead meshes, doglegs and
/// the annotation text.
///
/// A `Polyline` path is exploded into its straight `LINE` segments (the display
/// only ever builds a straight path as a polyline), a `Spline` path stays the
/// `SPLINE` it already is, and the annotation text is produced as `MTEXT`
/// (`AcDbMText`, the source class of a leader's annotation). Arrowheads are the
/// derived triangle `MESH` (there is no 2D-solid variant). Parts with no
/// semantic form (`Shape`/`Opaque` and any nested compound) are named refusals.
pub(crate) fn explode_multileader(
    source: &DbEntity,
    leader: &cad_domain::MultiLeaderGeometry,
    out: &mut Vec<Produced>,
) -> CadResult<()> {
    let display = leader.display();
    if display.is_empty() {
        return Err(CadError::Unsupported(
            "EXPLODE cannot explode a MULTILEADER with no derived display geometry".into(),
        ));
    }
    for child in display {
        match child {
            SemanticGeometry::Polyline {
                points,
                bulges,
                closed,
                ..
            } => {
                for geometry in polyline_segments(points, bulges, *closed)? {
                    push_display_child(
                        source.layer,
                        source.space.clone(),
                        source.draw_order,
                        None,
                        geometry,
                        out,
                    )?;
                }
            }
            SemanticGeometry::Text { .. } => push_display_child(
                source.layer,
                source.space.clone(),
                source.draw_order,
                Some(text_policy::MTEXT_TYPE_KEY),
                child.clone(),
                out,
            )?,
            other => push_display_child(
                source.layer,
                source.space.clone(),
                source.draw_order,
                None,
                other.clone(),
                out,
            )?,
        }
    }
    Ok(())
}
