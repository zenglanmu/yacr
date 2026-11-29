#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn validate_reference<'a>(
    drawing: &'a DrawingDatabase,
    document: DocumentId,
    active_space: &SpaceId,
    reference: &SelectionRef,
) -> CadResult<&'a DbEntity> {
    if reference.document != document {
        return Err(CadError::StaleResult);
    }
    let mut expected_space = active_space.clone();
    if reference.instance.0.len() > 64 {
        return Err(CadError::InvalidInput(
            "selection instance path exceeds depth limit".into(),
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    for instance_id in &reference.instance.0 {
        if !seen.insert(*instance_id) {
            return Err(CadError::InvalidInput(
                "selection instance path is cyclic".into(),
            ));
        }
        let insert = drawing.entity(*instance_id).ok_or_else(|| {
            CadError::InvalidInput(format!(
                "selection instance {} does not exist",
                instance_id.0
            ))
        })?;
        if insert.space != expected_space {
            return Err(CadError::InvalidInput(
                "selection instance path is not contiguous".into(),
            ));
        }
        let SemanticGeometry::Insert { block, .. } = &insert.geometry else {
            return Err(CadError::InvalidInput(
                "selection path entry is not an INSERT".into(),
            ));
        };
        if drawing.block(*block).is_none() {
            return Err(CadError::InvalidInput(
                "selection INSERT block is missing".into(),
            ));
        }
        expected_space = SpaceId::Block(*block);
    }
    let leaf = drawing.entity(reference.entity).ok_or_else(|| {
        CadError::InvalidInput(format!(
            "selection entity {} does not exist",
            reference.entity.0
        ))
    })?;
    if leaf.space != expected_space {
        return Err(CadError::InvalidInput(
            "selection leaf does not belong to the resolved space".into(),
        ));
    }
    if let Some(sub_element) = &reference.sub_element {
        let SemanticGeometry::Mesh(mesh) = &leaf.geometry else {
            return Err(CadError::InvalidInput(
                "sub-element selection requires mesh geometry".into(),
            ));
        };
        if !mesh
            .face_sources
            .iter()
            .flatten()
            .any(|candidate| candidate == sub_element)
        {
            return Err(CadError::StaleResult);
        }
    }
    Ok(leaf)
}
pub(crate) fn validate_top_level_edit_reference(reference: &SelectionRef) -> CadResult<()> {
    if !reference.instance.0.is_empty() || reference.sub_element.is_some() {
        return Err(CadError::Unsupported(
            "API edits require a top-level whole-entity reference".into(),
        ));
    }
    Ok(())
}
pub(crate) fn finite_point(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
pub(crate) fn zero_point(point: Point3) -> bool {
    point.x == 0.0 && point.y == 0.0 && point.z == 0.0
}
pub(crate) fn validate_new_entity(entity: &NewEntity) -> CadResult<()> {
    match entity {
        NewEntity::Line { start, end } => {
            if !finite_point(*start) || !finite_point(*end) {
                return Err(CadError::InvalidInput("line points must be finite".into()));
            }
            if start == end {
                return Err(CadError::InvalidInput("line endpoints must differ".into()));
            }
        }
        NewEntity::Circle { center, radius } => {
            if !finite_point(*center) || !radius.is_finite() || *radius <= 0.0 {
                return Err(CadError::InvalidInput(
                    "circle center and positive radius must be finite".into(),
                ));
            }
        }
        NewEntity::Arc {
            center,
            radius,
            start_angle,
            end_angle,
        } => {
            if !finite_point(*center)
                || !radius.is_finite()
                || *radius <= 0.0
                || !start_angle.is_finite()
                || !end_angle.is_finite()
            {
                return Err(CadError::InvalidInput(
                    "arc parameters must be finite with positive radius".into(),
                ));
            }
            let sweep = (end_angle - start_angle).rem_euclid(std::f64::consts::TAU);
            if !sweep.is_finite() || sweep <= f64::EPSILON {
                return Err(CadError::InvalidInput(
                    "arc start and end angles must define a non-degenerate arc".into(),
                ));
            }
        }
        NewEntity::Polyline { points, closed } => {
            let minimum = if *closed { 3 } else { 2 };
            if points.len() < minimum {
                return Err(CadError::InvalidInput(format!(
                    "line polyline needs at least {minimum} points"
                )));
            }
            if !points.iter().all(|point| finite_point(*point)) {
                return Err(CadError::InvalidInput(
                    "polyline points must be finite".into(),
                ));
            }
            if points.windows(2).any(|pair| pair[0] == pair[1])
                || (*closed && points.first() == points.last())
            {
                return Err(CadError::InvalidInput(
                    "polyline segments must be non-degenerate".into(),
                ));
            }
        }
        NewEntity::Text {
            value,
            origin,
            height,
            rotation,
        } => {
            if !finite_point(*origin) || !height.is_finite() || *height <= 0.0 {
                return Err(CadError::InvalidInput(
                    "text origin and positive height must be finite".into(),
                ));
            }
            if !rotation.is_finite() {
                return Err(CadError::InvalidInput(
                    "text rotation must be finite".into(),
                ));
            }
            if value.trim().is_empty() {
                return Err(CadError::InvalidInput(
                    "text value must not be empty".into(),
                ));
            }
        }
    }
    Ok(())
}
pub(crate) fn new_geometry(entity: &NewEntity) -> SemanticGeometry {
    let normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    match entity {
        NewEntity::Line { start, end } => SemanticGeometry::Line {
            start: *start,
            end: *end,
        },
        NewEntity::Circle { center, radius } => SemanticGeometry::Circle {
            center: *center,
            normal,
            radius: *radius,
        },
        NewEntity::Arc {
            center,
            radius,
            start_angle,
            end_angle,
        } => SemanticGeometry::Arc {
            center: *center,
            normal,
            radius: *radius,
            start: *start_angle,
            sweep: (end_angle - start_angle).rem_euclid(std::f64::consts::TAU),
        },
        NewEntity::Polyline { points, closed } => SemanticGeometry::Polyline {
            points: points.clone(),
            bulges: Vec::new(),
            closed: *closed,
            width: 0.0,
        },
        NewEntity::Text {
            value,
            origin,
            height,
            rotation,
        } => SemanticGeometry::Text {
            text: value.clone(),
            position: *origin,
            style: StyleId(0),
            height: *height,
            rotation: *rotation,
            font: None,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: TextLineSpacing::default(),
            mirrored: false,
        },
    }
}
