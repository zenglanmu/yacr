#![allow(unused_imports, unused_macros)]
use super::*;

/// The minimum extent used by the degeneracy guards (the same order as the
/// other dimension commands).
pub(crate) const MIN_DIMENSION_EDIT_EXTENT: f64 = 1e-9;
/// A named input refusal for this batch.
pub(crate) fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("{code}: {detail}"))
}
/// A named capability-gap refusal for this batch.
pub(crate) fn unsupported(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::Unsupported(format!("{code}: {detail}"))
}
/// The document's drawing, with the ordinary stale-document guard.
pub(crate) fn drawing_of(app: &Application, command: &Command) -> CadResult<Arc<DrawingDatabase>> {
    let document = app
        .workspace
        .documents
        .get(&command.document)
        .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
    if document.id != command.document {
        return Err(CadError::StaleResult);
    }
    Ok(document.drawing.clone())
}
/// One selected dimension resolved from the session selection.
pub(crate) struct SelectedDimension {
    pub(crate) entity: DbEntity,
    pub(crate) dimension: DimensionGeometry,
}
/// The definition-plane Z of a dimension (the Z the text must stay on).
pub(crate) fn plane_z(points: &DimensionPoints) -> f64 {
    match points {
        DimensionPoints::Linear { first, .. } => first.z,
        DimensionPoints::Radial { point_on_arc, .. } => point_on_arc.z,
        DimensionPoints::Angular2Ln { arc_point, .. } => arc_point.z,
        DimensionPoints::Angular3Pt { arc_point, .. } => arc_point.z,
        DimensionPoints::Ordinate { feature, .. } => feature.z,
        DimensionPoints::ArcLength { center, .. } => center.z,
        DimensionPoints::LargeRadial { definition, .. } => definition.z,
    }
}
/// The text anchor for `DIMTEDIT LEFT|RIGHT|CENTER`.
///
/// The domain stores an **anchor** (group 11) and, separately, the glyph-level
/// horizontal alignment ([`DimensionGeometry::text_h_align`]). Justification
/// moves this anchor to the start, end or midpoint of the dimension's own
/// "line", and the caller sets the matching glyph alignment:
///
/// * linear/aligned — the two extension-line feet on the dimension line;
/// * radius/diameter — the centre-side and arc-side ends of the radial leader;
/// * angular — the start/end/mid angle of the dimension arc (the arc is the
///   angular subtype's dimension line), read from the stored display so the
///   anchor is exactly on the drawn arc;
/// * ordinate — the leader, i.e. the feature end and the leader end, with the
///   midpoint between them.
///
/// The only refused case is a dimension whose stored display carries no arc for
/// an angular kind (an imported picture-branch dimension): there is nothing to
/// justify along, so it is a named refusal rather than a guessed anchor.
pub(crate) fn justify_text_anchor(
    dimension: &DimensionGeometry,
    request: DimTextEditCommand,
) -> CadResult<Point3> {
    let select = |start: Point3, end: Point3| match request {
        DimTextEditCommand::Left => start,
        DimTextEditCommand::Right => end,
        _ => Point3 {
            x: (start.x + end.x) * 0.5,
            y: (start.y + end.y) * 0.5,
            z: (start.z + end.z) * 0.5,
        },
    };
    match (dimension.kind(), &dimension.definition().points) {
        (
            DimensionKind::Linear { rotation },
            DimensionPoints::Linear {
                first,
                second,
                dimension_line,
            },
        ) => {
            let direction = direction_of(rotation);
            let t1 = dot(sub(*first, *dimension_line), direction);
            let t2 = dot(sub(*second, *dimension_line), direction);
            let (low, high) = if t1 <= t2 { (t1, t2) } else { (t2, t1) };
            let t = match request {
                DimTextEditCommand::Left => low,
                DimTextEditCommand::Right => high,
                _ => (low + high) * 0.5,
            };
            Ok(add(*dimension_line, scale_point(direction, t)))
        }
        (
            DimensionKind::Aligned,
            DimensionPoints::Linear {
                first,
                second,
                dimension_line,
            },
        ) => {
            let raw = sub(*second, *first);
            let length = dot(raw, raw).sqrt();
            if !length.is_finite() || length <= MIN_DIMENSION_EDIT_EXTENT {
                return Err(invalid(
                    "dimtedit.degenerate",
                    "the aligned dimension has no measurable direction to justify along",
                ));
            }
            let direction = scale_point(raw, 1.0 / length);
            let t1 = dot(sub(*first, *dimension_line), direction);
            let t2 = dot(sub(*second, *dimension_line), direction);
            let (low, high) = if t1 <= t2 { (t1, t2) } else { (t2, t1) };
            let t = match request {
                DimTextEditCommand::Left => low,
                DimTextEditCommand::Right => high,
                _ => (low + high) * 0.5,
            };
            Ok(add(*dimension_line, scale_point(direction, t)))
        }
        (
            DimensionKind::Radius | DimensionKind::Diameter,
            DimensionPoints::Radial {
                center,
                point_on_arc,
                ..
            },
        ) => Ok(select(*center, *point_on_arc)),
        (DimensionKind::Angular2Ln | DimensionKind::Angular3Pt, _) => {
            angular_justify_anchor(dimension, request)
        }
        (
            DimensionKind::Ordinate { .. },
            DimensionPoints::Ordinate {
                feature,
                leader_end,
                ..
            },
        ) => Ok(select(*feature, *leader_end)),
        (kind, _) => Err(unsupported(
            "dimtedit.justify_unsupported",
            format!(
                "DIMTEDIT LEFT/RIGHT/CENTER has no dimension line to justify along on {}",
                describe_dimension_kind(kind)
            ),
        )),
    }
}
/// The anchor of an angular dimension's justification, taken from the **drawn**
/// arc (the angular subtype's dimension line).
///
/// The arc's `start` angle is the first bounding ray and `start + sweep` the
/// second, so LEFT is the arc's start end, RIGHT its end and CENTER the mid
/// angle; the anchor stays on the arc radius in the dimension plane, exactly
/// where the synthesis draws the arc. An angular dimension whose display has no
/// arc (the imported picture branch) is a named refusal.
pub(crate) fn angular_justify_anchor(
    dimension: &DimensionGeometry,
    request: DimTextEditCommand,
) -> CadResult<Point3> {
    let arc = dimension.display().iter().find_map(|child| match child {
        SemanticGeometry::Arc {
            center,
            radius,
            start,
            sweep,
            ..
        } => Some((*center, *radius, *start, *sweep)),
        _ => None,
    });
    let Some((center, radius, start, sweep)) = arc else {
        return Err(unsupported(
            "dimtedit.justify_unsupported",
            format!(
                "DIMTEDIT LEFT/RIGHT/CENTER has no dimension arc to justify along on {}: its \
                 stored display is an imported picture, not our synthesis",
                describe_dimension_kind(dimension.kind())
            ),
        ));
    };
    let angle = match request {
        DimTextEditCommand::Left => start,
        DimTextEditCommand::Right => start + sweep,
        _ => start + sweep * 0.5,
    };
    Ok(Point3 {
        x: center.x + radius * angle.cos(),
        y: center.y + radius * angle.sin(),
        z: center.z,
    })
}
/// The stable kind name used by the DIMTEDIT justification refusal.
pub(crate) fn describe_dimension_kind(kind: DimensionKind) -> &'static str {
    match kind {
        DimensionKind::Linear { .. } => "a linear dimension",
        DimensionKind::Aligned => "an aligned dimension",
        DimensionKind::Angular2Ln | DimensionKind::Angular3Pt => "an angular dimension",
        DimensionKind::Radius => "a radius dimension",
        DimensionKind::Diameter => "a diameter dimension",
        DimensionKind::Ordinate { .. } => "an ordinate dimension",
        DimensionKind::ArcLength { .. } => "an arc-length dimension",
        DimensionKind::LargeRadial { .. } => "a jogged large-radius dimension",
    }
}
/// The XY unit direction of a linear dimension's group-50 rotation.
pub(crate) fn direction_of(rotation: f64) -> Point3 {
    Point3 {
        x: rotation.cos(),
        y: rotation.sin(),
        z: 0.0,
    }
}
pub(crate) fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}
pub(crate) fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}
pub(crate) fn scale_point(point: Point3, factor: f64) -> Point3 {
    Point3 {
        x: point.x * factor,
        y: point.y * factor,
        z: point.z * factor,
    }
}
pub(crate) fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
/// Resolve one selection ref to a directly addressable dimension entity.
pub(crate) fn resolve_dimension(
    drawing: &DrawingDatabase,
    command: &Command,
    reference: &SelectionRef,
    name: &str,
) -> CadResult<SelectedDimension> {
    if reference.document != command.document {
        return Err(invalid(
            &format!("{name}.not_addressable"),
            "the selected dimension belongs to another document",
        ));
    }
    if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
        return Err(invalid(
            &format!("{name}.not_addressable"),
            "a block-instance member or sub-element cannot be edited; select the dimension \
             entity itself",
        ));
    }
    let entity = drawing.entity(reference.entity).cloned().ok_or_else(|| {
        invalid(
            &format!("{name}.target_missing"),
            format!(
                "the selected entity {} no longer exists",
                reference.entity.0
            ),
        )
    })?;
    match entity.geometry.clone() {
        SemanticGeometry::Dimension(dimension) => Ok(SelectedDimension {
            entity,
            dimension: *dimension,
        }),
        other => Err(invalid(
            &format!("{name}.not_dimension"),
            format!("{} is not a DIMENSION entity", geometry_kind(&other)),
        )),
    }
}
/// Resolve every selection ref, refusing duplicates and non-dimensions before
/// anything is staged.
pub(crate) fn resolve_selected_dimensions(
    drawing: &DrawingDatabase,
    command: &Command,
    references: &[SelectionRef],
    name: &str,
) -> CadResult<Vec<SelectedDimension>> {
    let mut seen = std::collections::BTreeSet::new();
    let mut resolved = Vec::with_capacity(references.len());
    for reference in references {
        if !seen.insert(reference.entity) {
            return Err(invalid(
                &format!("{name}.duplicate"),
                format!("entity {} is selected twice", reference.entity.0),
            ));
        }
        resolved.push(resolve_dimension(drawing, command, reference, name)?);
    }
    Ok(resolved)
}
/// Rebuild one dimension from a mutated definition / style / override through
/// the single shared synthesis (never a second geometry path).
///
/// The synthesis places the text centred, so the caller's glyph alignment is
/// applied afterwards with [`DimensionGeometry::with_text_h_align`]; that only
/// rewrites the existing `Text` child's `h_align` and never rebuilds the display.
pub(crate) fn rebuild_dimension(
    dimension: &DimensionGeometry,
    definition: DimensionDefinition,
    style: Option<DimensionStyleValues>,
    text_override: Option<String>,
    h_align: TextAlignH,
) -> CadResult<DimensionGeometry> {
    let rebuilt = DimensionGeometry::synthesized(
        definition,
        dimension.style_name().to_string(),
        style.unwrap_or_else(|| dimension.style().clone()),
        text_override,
    )?
    .with_text_h_align(h_align);
    // R60: a text/style/override edit changes no definition point, so the
    // jog / break line decorations stay valid; carry them through the
    // re-synthesis.
    let rebuilt =
        rebuilt.with_line_decorations(dimension.jog().cloned(), dimension.breaks().to_vec())?;
    // R58: a dimension edit changes text placement/style/override, not the
    // source association: keep the bounded record through the re-synthesis.
    rebuilt.with_associativity(dimension.assoc().cloned())
}
/// The glyph alignment a `DIMTEDIT` request selects; everything except
/// LEFT/RIGHT/CENTER preserves the dimension's current alignment.
pub(crate) fn dimtedit_alignment(
    dimension: &DimensionGeometry,
    request: DimTextEditCommand,
) -> TextAlignH {
    match request {
        DimTextEditCommand::Left => TextAlignH::Left,
        DimTextEditCommand::Right => TextAlignH::Right,
        DimTextEditCommand::Center => TextAlignH::Center,
        _ => dimension.text_h_align(),
    }
}
/// Read a required batch payload.
pub(crate) fn batch_payload<'a>(
    command: &'a Command,
    name: &str,
) -> CadResult<&'a DimensionBatchPayload> {
    match &command.payload {
        CommandPayload::Dimension(payload) => Ok(payload.as_ref()),
        CommandPayload::None => Err(invalid(
            &format!("{name}.needs_option"),
            "the typed form needs an option on the same command line",
        )),
        _ => Err(invalid(
            &format!("{name}.payload"),
            "the typed form takes the documented dimension payload",
        )),
    }
}
