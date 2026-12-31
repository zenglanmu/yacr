#![allow(unused_imports, unused_macros)]
use super::*;

impl Application {
    /// DIMRADIUS: a radius dimension for a picked arc/circle (ADR 0017 decision C).
    pub(crate) fn dim_radius(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.create_radial_dimension(session, command, RadialKind::Radius)
    }

    /// DIMDIAMETER: a diameter dimension for a picked arc/circle (ADR 0017
    /// decision C).
    pub(crate) fn dim_diameter(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        self.create_radial_dimension(session, command, RadialKind::Diameter)
    }

    /// The shared DIMRADIUS/DIMDIAMETER body: validate the payload and target,
    /// resolve the arc/circle, build the definition, synthesize, insert one entity.
    ///
    /// Payload is `DimRadial { target, location }` — the ref resolved at capture
    /// time plus the dimension-line location. The kind (radius vs diameter) comes
    /// from the command id. Every input is resolved to plain data before any write,
    /// so a refusal changes nothing.
    fn create_radial_dimension(
        &mut self,
        session: &SessionState,
        command: &Command,
        kind: RadialKind,
    ) -> CadResult<CommandOutcome> {
        let name = kind.name();
        let CommandPayload::DimRadial(input) = &command.payload else {
            return Err(CadError::InvalidInput(format!(
                "{name} needs a DimRadial {{ target, location }} payload"
            )));
        };
        if input.target.document != command.document {
            return Err(CadError::InvalidInput(format!(
                "{name} target belongs to another document"
            )));
        }
        let location = input.location;
        let document_id = command.document;
        let (definition, style_name, style) = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            let entity = document
                .drawing
                .entity(input.target.entity)
                .cloned()
                .ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "{name} target {} does not exist",
                        input.target.entity.0
                    ))
                })?;
            let frame = resolve_arc_or_circle(&entity.geometry, name)?;
            let definition = radial_definition(kind, &frame, location, name)?;
            let (style_name, style) =
                super::super::helpers::current_dim_style(document.drawing.as_ref(), session)?;
            (definition, style_name, style)
        };
        let dimension = DimensionGeometry::synthesized(definition, style_name, style, None)?;
        if dimension.measurement() <= MIN_DIMENSION_EXTENT {
            return Err(CadError::InvalidInput(format!(
                "{name} is degenerate: the measured radius is zero"
            )));
        }
        // R58: an entity-picked radial dimension records its source CIRCLE/ARC
        // (centre + radius + leader direction anchor) so later source edits
        // rebuild it in the same transaction. R59: only `DIMASSOC = 2` creates
        // that record; `0`/`1` create the same dimension non-associatively and
        // the outcome carries the named note.
        let dimension = if session.dim_assoc_creation_associates() {
            dimension.with_associativity(Some(DimensionAssociativity::new(
                input.target.entity,
                DimensionAssocAnchor::CenterRadius,
            )))?
        } else {
            dimension
        };
        let mut outcome = self.commit_new_entity(
            session,
            command,
            SemanticGeometry::Dimension(Box::new(dimension)),
            kind.label(),
        )?;
        note_dim_assoc_creation_skipped(session, &mut outcome);
        Ok(outcome)
    }
}

// ---------------------------------------------------------------------------
// DIMCENTER (ADR 0017 decision C/D.7, P5d): plain geometry, not a DIMENSION.
// ---------------------------------------------------------------------------
/// The centre-mark/centreline geometry `DIMCENTER` inserts (plain `Line`s).
///
/// Pinned `DIMCEN` sign reading (the same one the radial synthesis uses): `> 0` a
/// **centre mark** — a crossed pair of LINEs with arms `|DIMCEN|`; `< 0`
/// **centrelines** — a crossed pair reaching `radius + |DIMCEN|` past the circle.
/// The cross is aligned with the world X/Y axes.
///
/// **Declared approximation**: AutoCAD's negative-`DIMCEN` centrelines are a centre
/// mark plus **gapped** centrelines (which is why ADR 0017 decision C calls the
/// output "LINE/ARC"); we draw a plain cross, the **same** declared approximation
/// as the radial synthesis (ADR 0017 P5b deviation 3). The gap/arc variant is not
/// modelled.
///
/// `dimcen` is the already-resolved (`DIMSCALE`-baked) value; a non-finite or zero
/// value is handled by the caller (zero produces nothing, never this).
pub(crate) fn center_mark_geometry(
    frame: &CircleFrame,
    dimcen: f64,
) -> CadResult<Vec<SemanticGeometry>> {
    let arm = dimcen.abs();
    let reach = if dimcen > 0.0 {
        arm
    } else {
        frame.radius + arm
    };
    if !reach.is_finite() || reach <= MIN_DIMENSION_EXTENT {
        return Err(CadError::InvalidInput(
            "DIMCENTER needs a finite, non-zero DIMCEN size".into(),
        ));
    }
    let center = frame.center;
    let mut out = Vec::with_capacity(2);
    for axis in [(1.0_f64, 0.0_f64), (0.0, 1.0)] {
        out.push(SemanticGeometry::Line {
            start: Point3 {
                x: center.x - axis.0 * reach,
                y: center.y - axis.1 * reach,
                z: center.z,
            },
            end: Point3 {
                x: center.x + axis.0 * reach,
                y: center.y + axis.1 * reach,
                z: center.z,
            },
        });
    }
    Ok(out)
}
impl Application {
    /// DIMCENTER: the non-associative centre mark/centrelines of a picked
    /// arc/circle as **plain geometry** (ADR 0017 decision C/D.7).
    ///
    /// Autodesk documents DIMCENTER as creating a non-associative centre mark or
    /// centrelines, i.e. ordinary LINE geometry — **not** a `DIMENSION` entity. The
    /// one pick is an entity pick of an arc/circle. With `DIMCEN = 0` the command
    /// produces **nothing** and reports it with an explicit diagnostic, opening **no
    /// transaction** (never a silent empty success). Otherwise the crossed LINEs are
    /// committed through the batch funnel in one transaction / one undo step on the
    /// active layer. The AutoCAD centre-mark "only outside the circle" placement
    /// rule and the gapped-centrelines variant are declared approximations (see
    /// [`center_mark_geometry`]).
    pub(crate) fn dim_center(
        &mut self,
        session: &SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let CommandPayload::DimCenter(target) = &command.payload else {
            return Err(CadError::InvalidInput(
                "DIMCENTER needs a DimCenter(target) payload".into(),
            ));
        };
        if target.document != command.document {
            return Err(CadError::InvalidInput(
                "DIMCENTER target belongs to another document".into(),
            ));
        }
        let document_id = command.document;
        let (frame, dimcen) = {
            let document = self
                .workspace
                .documents
                .get(&document_id)
                .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
            let entity = document
                .drawing
                .entity(target.entity)
                .cloned()
                .ok_or_else(|| {
                    CadError::InvalidInput(format!(
                        "DIMCENTER target {} does not exist",
                        target.entity.0
                    ))
                })?;
            let frame = resolve_arc_or_circle(&entity.geometry, "DIMCENTER")?;
            check_circle_frame(&frame, "DIMCENTER")?;
            let dimcen =
                super::super::helpers::current_dim_style(document.drawing.as_ref(), session)?
                    .1
                    .center_mark;
            (frame, dimcen)
        };
        // DIMCEN = 0 (or non-finite): nothing is produced. This is an explicit
        // diagnostic with **no transaction**, the same shape as ARRAY's 1x1
        // no-copy case — never a silent empty success.
        if !dimcen.is_finite() || dimcen == 0.0 {
            return Ok(CommandOutcome {
                objects: Vec::new(),
                changes: None,
                diagnostics: vec![Diagnostic {
                    object: None,
                    code: "drawing.dimcenter".into(),
                    message: "DIMCENTER: DIMCEN is 0; no centre mark or centrelines are created \
                              (no transaction)"
                        .into(),
                }],
                measurement: None,
                point_report: None,
            });
        }
        let geometries = center_mark_geometry(&frame, dimcen)?;
        self.commit_new_entities(session, command, geometries, "create dimcenter")
    }
}
