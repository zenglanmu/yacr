#![allow(unused_imports, unused_macros)]
use super::*;

/// Append one **derived display** child (`DIMENSION`/`MULTILEADER`) as a real
/// entity with the source's layer, space and draw order.
///
/// Unlike [`push_produced`] this accepts `Text` and `Spline`: they are not being
/// decomposed further, they are already the exact display entity and can stand
/// alone. `type_key` overrides the stored class (`MULTILEADER` text is MTEXT).
pub(crate) fn push_display_child(
    layer: LayerId,
    space: SpaceId,
    draw_order: i64,
    type_key: Option<&str>,
    geometry: SemanticGeometry,
    out: &mut Vec<Produced>,
) -> CadResult<()> {
    match &geometry {
        SemanticGeometry::Image { .. }
        | SemanticGeometry::Mask { .. }
        | SemanticGeometry::Shape { .. }
        | SemanticGeometry::Opaque { .. }
        | SemanticGeometry::Compound(_)
        | SemanticGeometry::Dimension(_)
        | SemanticGeometry::Hatch(_)
        | SemanticGeometry::MultiLeader(_)
        | SemanticGeometry::Table(_) => Err(child_refusal(&geometry)),
        _ => {
            out.push(Produced {
                layer,
                space,
                type_key: type_key
                    .unwrap_or_else(|| class_name(&geometry))
                    .to_string(),
                geometry,
                draw_order: Some(draw_order),
                display: None,
                parent_layer: None,
                parent_display: None,
            });
            Ok(())
        }
    }
}
/// Validate and append one produced child geometry.
///
/// `Image`/`Mask` are refused by **policy** (they are transformable, so this is
/// deliberately not the transform layer); every other non-decomposable child is
/// refused by an **explicit named reason** in [`child_refusal`] — including
/// `Text`, whose transform is now supported (ADR 0019 decision B) and therefore
/// can no longer be refused as a side effect of `transform_geometry`.
pub(crate) fn push_produced(
    layer: LayerId,
    space: SpaceId,
    geometry: SemanticGeometry,
    out: &mut Vec<Produced>,
) -> CadResult<()> {
    match &geometry {
        SemanticGeometry::Image { .. } => Err(policy_refusal("IMAGE")),
        SemanticGeometry::Mask { .. } => Err(policy_refusal("MASK")),
        SemanticGeometry::Text { .. }
        | SemanticGeometry::Spline { .. }
        | SemanticGeometry::Shape { .. }
        | SemanticGeometry::Opaque { .. }
        | SemanticGeometry::Dimension(_)
        | SemanticGeometry::Compound(_)
        | SemanticGeometry::Hatch(_)
        | SemanticGeometry::MultiLeader(_)
        | SemanticGeometry::Table(_) => Err(child_refusal(&geometry)),
        _ => {
            let type_key = class_name(&geometry).to_string();
            out.push(Produced {
                layer,
                space,
                type_key,
                geometry,
                draw_order: None,
                display: None,
                parent_layer: None,
                parent_display: None,
            });
            Ok(())
        }
    }
}
/// Push one block-member child and capture the member/reference display state
/// XPLODE's `Inherit from parent block` option needs.
///
/// The ordinary [`push_produced`] call is the single refused-kind gate, so this
/// wrapper never bypasses it; it only attaches the two display snapshots after
/// the child has passed that gate.
pub(crate) fn push_block_member(
    drawing: &DrawingDatabase,
    parent: &DbEntity,
    member: &DbEntity,
    space: SpaceId,
    geometry: SemanticGeometry,
    out: &mut Vec<Produced>,
) -> CadResult<()> {
    let before = out.len();
    push_produced(member.layer, space, geometry, out)?;
    debug_assert_eq!(out.len(), before + 1);
    let child = out.last_mut().expect("push_produced pushed one child");
    child.display = Some(drawing.entity_render_attributes(member.id));
    child.parent_layer = Some(parent.layer);
    child.parent_display = Some(drawing.entity_render_attributes(parent.id));
    Ok(())
}
/// The `IMAGE`/`MASK` policy refusal: AutoCAD does not explode raster images,
/// but the official wording is **unverified**, and both kinds **are**
/// transformable, so this is a stated policy choice rather than a transform-layer
/// refusal.
pub(crate) fn policy_refusal(kind: &str) -> CadError {
    CadError::Unsupported(format!(
        "EXPLODE refuses {kind} by policy (AutoCAD does not explode raster images; its \
         wording is unverified). {kind} is transformable, so this is a policy refusal, \
         not the transform layer"
    ))
}
/// Refuse a produced child with its **own named reason** (never a transform
/// side effect).
///
/// ADR 0019 decision B changed the old mechanism: `Text` used to be refused by
/// `transform_geometry`, so an INSERT with a Text member failed implicitly. Text
/// is now transformable, so the refusal is made explicit here — the command still
/// fails as a whole (the behaviour is unchanged), but for a stated reason.
pub(crate) fn child_refusal(geometry: &SemanticGeometry) -> CadError {
    let reason = match geometry {
        SemanticGeometry::Text { .. } => {
            "EXPLODE does not decompose TEXT: a text run is one atomic glyph layout and \
             AutoCAD does not document it as an exploding kind"
        }
        SemanticGeometry::Spline { .. } => {
            "EXPLODE does not decompose SPLINE: the domain keeps control points/knots only, \
             so the exploded segments would not be the source curve"
        }
        SemanticGeometry::Shape { .. } => {
            "EXPLODE does not decompose a SHAPE: its glyph needs the compiled shape file"
        }
        SemanticGeometry::Opaque { .. } => {
            "EXPLODE does not decompose opaque/proxy geometry: it has no semantic form"
        }
        SemanticGeometry::Dimension(_) => {
            "EXPLODE does not decompose a DIMENSION member inside a compound in this build"
        }
        SemanticGeometry::Compound(_) => {
            "EXPLODE does not decompose a nested Compound member (for example an in-block \
             MINSERT or hatch) in this build"
        }
        SemanticGeometry::Hatch(_) => {
            "EXPLODE does not decompose a HATCH member inside a compound in this build"
        }
        SemanticGeometry::MultiLeader(_) => {
            "EXPLODE does not decompose a MULTILEADER member inside a compound in this build"
        }
        SemanticGeometry::Table(_) => {
            "EXPLODE does not decompose an AcDbTable: no table explosion model is implemented"
        }
        _ => "EXPLODE does not decompose this kind",
    };
    CadError::Unsupported(format!(
        "EXPLODE cannot explode {}: {reason}",
        geometry_kind(geometry)
    ))
}
/// Refuse a legacy `Compound` carrying a dimension/table/mleader `type_key`.
///
/// A real `DIMENSION`/`MULTILEADER` is its own [`SemanticGeometry`] variant and
/// is decomposed by [`explode_dimension`]/[`explode_multileader`]. A `Compound`
/// that merely carries the old key is a legacy/ambiguous representation: the
/// general "Compound → all children" rule would silently change its meaning, so
/// it stays an explicit `type_key` refusal. `AcDbTable` (MTable) has no
/// explosion model in this build at all.
pub(crate) fn refuse_compound_type_key(source: &DbEntity) -> CadResult<()> {
    match source.object.type_key.as_str() {
        "AcDbDimension" | "AcDbTable" | "AcDbMultiLeader" => Err(CadError::Unsupported(format!(
            "EXPLODE refuses a {} compound by type_key: a real {} entity uses its own \
             semantic variant; a Compound carrying this key is not decomposed",
            source.object.type_key, source.object.type_key
        ))),
        _ => Ok(()),
    }
}
