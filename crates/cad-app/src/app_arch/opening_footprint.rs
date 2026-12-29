
/// The four corners of a rectangle centred on `centre`, `half_along` in the
/// baseline direction and `half_across` in the normal direction.
pub(super) fn opening_footprint(
    centre: Point3,
    dx: f64,
    dy: f64,
    nx: f64,
    ny: f64,
    half_along: f64,
    half_across: f64,
) -> Vec<BrepCurve> {
    let corner = |along: f64, across: f64| Point3 {
        x: centre.x + dx * along + nx * across,
        y: centre.y + dy * along + ny * across,
        z: centre.z,
    };
    let a = corner(-half_along, -half_across);
    let b = corner(half_along, -half_across);
    let c = corner(half_along, half_across);
    let d = corner(-half_along, half_across);
    vec![
        BrepCurve::Line { start: a, end: b },
        BrepCurve::Line { start: b, end: c },
        BrepCurve::Line { start: c, end: d },
        BrepCurve::Line { start: d, end: a },
    ]
}

/// The closed rectangular boundary marker of a leaf-less opening: the outline
/// of the cut in the plane parallel to the wall baseline, offset `across` from
/// the baseline (the wall's near face for `OPENING`). It is a closed
/// `AcDbPolyline`, never a filled solid.
fn opening_boundary_marker(
    centre: Point3,
    dx: f64,
    dy: f64,
    nx: f64,
    ny: f64,
    width: f64,
    height: f64,
    across: f64,
) -> SemanticGeometry {
    let corner = |along: f64, z: f64| Point3 {
        x: centre.x + dx * along + nx * across,
        y: centre.y + dy * along + ny * across,
        z,
    };
    let bottom = centre.z;
    let top = centre.z + height;
    SemanticGeometry::Polyline {
        points: vec![
            corner(-width * 0.5, bottom),
            corner(width * 0.5, bottom),
            corner(width * 0.5, top),
            corner(-width * 0.5, top),
        ],
        bulges: Vec::new(),
        closed: true,
        width: 0.0,
    }
}

/// The typed payload that matches this hosting kind; another kind's payload is
/// refused by name rather than reinterpreted.
fn hosted_input(kind: OpeningKind, payload: &CommandPayload) -> Option<&HostedOpeningInput> {
    match (kind, payload) {
        (OpeningKind::Door, CommandPayload::Architecture(ArchCommand::Door(input)))
        | (OpeningKind::Window, CommandPayload::Architecture(ArchCommand::Window(input)))
        | (OpeningKind::Opening, CommandPayload::Architecture(ArchCommand::Opening(input))) => {
            Some(input)
        }
        _ => None,
    }
}

/// Read the selected wall's stored baseline, thickness, base and height.
fn read_host(
    drawing: &cad_db::DrawingDatabase,
    id: EntityId,
    kind: OpeningKind,
) -> CadResult<WallHost> {
    let entity = drawing.entity(id).cloned().ok_or_else(|| {
        invalid(
            &format!("{}.host", kind.label()),
            format!("entity {} no longer exists", id.0),
        )
    })?;
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return Err(invalid(
            &format!("{}.host", kind.label()),
            "the selected entity is not a 3D body",
        ));
    };
    let element = drawing.bim_element(id).ok_or_else(|| {
        invalid(
            &format!("{}.host", kind.label()),
            "the selected body carries no BIM identity; host the opening in a WALL",
        )
    })?;
    if element.category.as_deref() != Some("wall") {
        return Err(invalid(
            &format!("{}.host", kind.label()),
            format!(
                "the selected element is a {:?}, not a wall",
                element.category.as_deref().unwrap_or("non-BIM element")
            ),
        ));
    }
    let number = |set: &str, name: &str| {
        pset_real(element, set, name).ok_or_else(|| {
            invalid(
                &format!("{}.host", kind.label()),
                format!("the wall's stored BIM data has no {set}.{name}"),
            )
        })
    };
    let start = Point3 {
        x: number("Identity Data", "StartX")?,
        y: number("Identity Data", "StartY")?,
        z: number("Dimensions", "BaseOffset")?,
    };
    let end = Point3 {
        x: number("Identity Data", "EndX")?,
        y: number("Identity Data", "EndY")?,
        z: start.z,
    };
    let body = (**body).clone();
    let level = super::level_pset_from_element(element);
    Ok(WallHost {
        id,
        entity,
        body,
        start,
        end,
        thickness: number("Dimensions", "Thickness")?,
        base: start.z,
        height: number("Dimensions", "Height")?,
        level,
    })
}

const OPENING_MARGIN: f64 = 0.05;
const PANEL_INSET: f64 = 0.02;
const PANEL_HALF_THICKNESS: f64 = 0.02;
