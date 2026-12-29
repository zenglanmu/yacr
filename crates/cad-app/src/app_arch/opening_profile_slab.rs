//! Non-rectangular floor-/roof-hosted openings:
//! `OPENINGPROFILESLAB <FLOOR|ROOF> <x> <y> <width> <depth> <CIRCLE|ELLIPSE>`.
//!
//! The host contract is the rectangular slab-opening one
//! (`opening_slab.rs`): exactly one selected floor/roof body whose stored BIM
//! psets carry `Dimensions.Thickness`/`Dimensions.Area` matching the exact
//! B-rep extents (rectangular footprint, z-span equal to the stored thickness).
//! `x`/`y` are the opening centre in world XY, `width` spans X and `depth`
//! spans Y. The host kind and shape tokens are case-insensitive.
//!
//! # Profile geometry
//!
//! The profile lies in a horizontal plane just below the slab's bottom face
//! (`min.z - 0.05`) and is extruded along `+Z` through the full thickness plus
//! a margin on both faces (`thickness + 0.1`). One exact `Boolean Subtract`
//! cuts the host slab's exact B-rep; the opening is never inserted as a solid
//! body itself. The closed boundary marker is a horizontal `Polyline` on the
//! slab's top face (`max.z`): 32 segments for a circle, 64 for an ellipse.
//!
//! * `CIRCLE`: requires `width == depth` within tolerance; radius `width / 2`,
//!   centre `(x, y, min.z - 0.05)`. **Exact**: one `BrepCurve::Circle` curve
//!   (normal `+Z`, `u_dir = +X`) extruded into a right cylinder
//!   (`approximate = false`, `Approximation = "exact"`).
//! * `ELLIPSE`: semi-axes `width / 2` (along X) and `depth / 2` (along Y),
//!   centred `(x, y)`. **Approximate**: the neutral B-rep curve vocabulary has
//!   no ellipse, so the cutter is a closed 64-segment line polygon inscribed
//!   in the ellipse; `Dimensions.Approximation` says `polygonal-64` and the
//!   applied diagnostic says `approximate=true`. The declared volume is the
//!   actual 64-gon area times the slab thickness.
//!
//! # BIM
//!
//! The new element is category `opening`, named by
//! `auto_name(drawing, "opening", "Opening")`. `Dimensions`,
//! `Opening Data` and `Identity Data` carry width/depth/centre, the shape
//! token, the volume, the approximation and the anchoring host
//! (`HostEntityId`, plus `HostName` when the host has one); the host's `Level`
//! pset is copied when present. The host slab geometry, the new marker row and
//! the BIM identity commit in one transaction/undo step.
//!
//! Refusals are named before the kernel runs and write nothing:
//! `openingslabprofile.selection`, `.host`, `.payload`, `.host_kind`, `.shape`,
//! `.width`, `.depth`, `.offset`, `.kernel_busy`, plus the stable
//! `unsupported-runtime: solid-modeler` marker when no modeler is injected.

use super::*;

use cad_db::BimPropertySet;
use cad_domain::{Body3d, BrepCurve, ObjectId, Point3, SemanticGeometry};
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_kernel_adapter::{
    brep_bounds, execute_solid, BooleanOp, SolidOperation, SolidOutcome, SolidProduct, SolidRequest,
};

/// Extra length beyond each slab face so the cut is never a coincident-face
/// boolean (same 0.05 as the rectangular opening cutter).
const SLAB_PROFILE_MARGIN: f64 = 0.05;
/// Cutter polygon segments for the approximate ellipse profile.
const SLAB_PROFILE_ELLIPSE_SEGMENTS: usize = 64;
/// Boundary-marker segments for a circular opening outline.
const SLAB_PROFILE_CIRCLE_MARKER_SEGMENTS: usize = 32;
/// Boundary-marker segments for an elliptical opening outline.
const SLAB_PROFILE_ELLIPSE_MARKER_SEGMENTS: usize = 64;
/// Tolerance for stored-pset vs exact-extent consistency and cursor shape.
const SLAB_PROFILE_TOLERANCE: f64 = 1e-6;

/// Which slab a floor/roof opening is hosted in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SlabProfileHostKind {
    Floor,
    Roof,
}

impl SlabProfileHostKind {
    fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_uppercase().as_str() {
            "FLOOR" => Some(Self::Floor),
            "ROOF" => Some(Self::Roof),
            _ => None,
        }
    }

    fn category(self) -> &'static str {
        self.label()
    }

    fn label(self) -> &'static str {
        match self {
            Self::Floor => "floor",
            Self::Roof => "roof",
        }
    }
}

/// The non-rectangular plan shapes a slab opening accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SlabProfileShape {
    Circle,
    Ellipse,
}

impl SlabProfileShape {
    fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_uppercase().as_str() {
            "CIRCLE" => Some(Self::Circle),
            "ELLIPSE" => Some(Self::Ellipse),
            _ => None,
        }
    }

    /// The canonical uppercase token stored in BIM text properties and the
    /// applied diagnostic.
    fn label(self) -> &'static str {
        match self {
            Self::Circle => "CIRCLE",
            Self::Ellipse => "ELLIPSE",
        }
    }

    /// Whether the cutter is a bounded polygonal approximation of a curved
    /// profile. Only `ELLIPSE`, because the exact B-rep curve vocabulary has
    /// no ellipse.
    fn is_approximate(self) -> bool {
        matches!(self, Self::Ellipse)
    }

    /// Number of segments in the closed horizontal boundary marker.
    fn marker_segments(self) -> usize {
        match self {
            Self::Circle => SLAB_PROFILE_CIRCLE_MARKER_SEGMENTS,
            Self::Ellipse => SLAB_PROFILE_ELLIPSE_MARKER_SEGMENTS,
        }
    }
}

/// A slab host read from its stored BIM psets and exact B-rep extents.
struct SlabProfileHost {
    id: EntityId,
    entity: DbEntity,
    body: Body3d,
    thickness: f64,
    /// World-space AABB of the exact body (footprint + z-band).
    min: Point3,
    max: Point3,
    /// The host slab's `Level` pset copied onto the opening.
    level: Option<BimPropertySet>,
    /// The host's BIM name, copied as `HostName` when present.
    name: Option<String>,
}

/// Read the selected slab's stored thickness/area, exact extents, `Level` and
/// name.
fn read_slab_profile_host(
    drawing: &cad_db::DrawingDatabase,
    id: EntityId,
    host_kind: SlabProfileHostKind,
) -> CadResult<SlabProfileHost> {
    let entity = drawing.entity(id).cloned().ok_or_else(|| {
        invalid(
            "openingslabprofile.host",
            format!("entity {} no longer exists", id.0),
        )
    })?;
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return Err(invalid(
            "openingslabprofile.host",
            "the selected entity is not a 3D body",
        ));
    };
    let element = drawing.bim_element(id).ok_or_else(|| {
        invalid(
            "openingslabprofile.host",
            "the selected body carries no BIM identity; host the opening in a FLOOR or ROOF",
        )
    })?;
    if element.category.as_deref() != Some(host_kind.category()) {
        return Err(invalid(
            "openingslabprofile.host",
            format!(
                "the selected element is a {:?}, not a {}",
                element.category.as_deref().unwrap_or("non-BIM element"),
                host_kind.label()
            ),
        ));
    }
    let number = |name: &str| {
        element.pset_real("Dimensions", name).ok_or_else(|| {
            invalid(
                "openingslabprofile.host",
                format!(
                    "the {}'s stored BIM data has no Dimensions.{name}",
                    host_kind.label()
                ),
            )
        })
    };
    let thickness = validate_length(
        "openingslabprofile.host",
        "the host slab thickness",
        number("Thickness")?,
    )?;
    let area = number("Area")?;
    if !area.is_finite() || area <= 0.0 {
        return Err(invalid(
            "openingslabprofile.host",
            format!(
                "the {}'s stored Dimensions.Area {area} is not positive",
                host_kind.label()
            ),
        ));
    }
    let Some(brep) = body.exact_brep() else {
        return Err(invalid(
            "openingslabprofile.host",
            format!(
                "the selected {} has no exact B-rep to cut",
                host_kind.label()
            ),
        ));
    };
    let Some((min, max)) = brep_bounds(brep) else {
        return Err(invalid(
            "openingslabprofile.host",
            format!(
                "the selected {} has no measurable exact extent",
                host_kind.label()
            ),
        ));
    };
    if !(min.x.is_finite()
        && min.y.is_finite()
        && min.z.is_finite()
        && max.x.is_finite()
        && max.y.is_finite()
        && max.z.is_finite())
    {
        return Err(invalid(
            "openingslabprofile.host",
            format!(
                "the selected {}'s exact extent is not finite",
                host_kind.label()
            ),
        ));
    }
    let (x_span, y_span, z_span) = (max.x - min.x, max.y - min.y, max.z - min.z);
    if x_span <= SLAB_PROFILE_TOLERANCE
        || y_span <= SLAB_PROFILE_TOLERANCE
        || z_span <= SLAB_PROFILE_TOLERANCE
    {
        return Err(invalid(
            "openingslabprofile.host",
            format!(
                "the selected {} has a degenerate extent ({x_span} x {y_span} x {z_span})",
                host_kind.label()
            ),
        ));
    }
    if (z_span - thickness).abs() > SLAB_PROFILE_TOLERANCE * thickness.max(1.0) {
        return Err(invalid(
            "openingslabprofile.host",
            format!(
                "the {}'s stored thickness {thickness} does not match its body's z-span {z_span}",
                host_kind.label()
            ),
        ));
    }
    let extent_area = x_span * y_span;
    if (area - extent_area).abs() > SLAB_PROFILE_TOLERANCE * extent_area.max(1.0) {
        return Err(invalid(
            "openingslabprofile.host",
            format!(
                "the {}'s footprint is not rectangular: stored area {area} differs from its \
                 extent area {extent_area}; rectangular slab hosts only",
                host_kind.label()
            ),
        ));
    }
    let body = (**body).clone();
    Ok(SlabProfileHost {
        id,
        entity,
        body,
        thickness,
        min,
        max,
        level: level_pset_from_element(element),
        name: element.name.clone(),
    })
}

/// The closed ellipse polygon as `(dx, dy)` offsets from its centre, traversed
/// counter-clockwise about `+Z` (the cutter extrusion direction).
fn slab_profile_ellipse_ring(a: f64, b: f64, segments: usize) -> Vec<(f64, f64)> {
    (0..segments)
        .map(|index| {
            let theta = std::f64::consts::TAU * index as f64 / segments as f64;
            (a * theta.cos(), b * theta.sin())
        })
        .collect()
}

fn slab_profile_polygon_area(points: &[(f64, f64)]) -> f64 {
    let mut twice = 0.0;
    for index in 0..points.len() {
        let (x0, y0) = points[index];
        let (x1, y1) = points[(index + 1) % points.len()];
        twice += x0 * y1 - x1 * y0;
    }
    (twice * 0.5).abs()
}

/// The closed exact/approximate cutter profile in the horizontal plane just
/// outside the slab's bottom face (`min.z - margin`).
fn slab_profile_cutter_curves(
    host: &SlabProfileHost,
    shape: SlabProfileShape,
    center_x: f64,
    center_y: f64,
    width: f64,
    depth: f64,
) -> Vec<BrepCurve> {
    let z = host.min.z - SLAB_PROFILE_MARGIN;
    match shape {
        SlabProfileShape::Circle => {
            let radius = width * 0.5;
            vec![BrepCurve::Circle {
                center: Point3 {
                    x: center_x,
                    y: center_y,
                    z,
                },
                normal: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                u_dir: Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                radius,
            }]
        }
        SlabProfileShape::Ellipse => {
            let ring =
                slab_profile_ellipse_ring(width * 0.5, depth * 0.5, SLAB_PROFILE_ELLIPSE_SEGMENTS);
            let points: Vec<Point3> = ring
                .iter()
                .map(|&(dx, dy)| Point3 {
                    x: center_x + dx,
                    y: center_y + dy,
                    z,
                })
                .collect();
            (0..points.len())
                .map(|index| BrepCurve::Line {
                    start: points[index],
                    end: points[(index + 1) % points.len()],
                })
                .collect()
        }
    }
}

/// The removed material volume through the slab thickness. Circle uses its
/// exact analytic area; the ellipse uses the area of the actual 64-segment
/// cutter polygon (not the analytic ellipse area) so the declared volume
/// matches the geometry that was cut.
fn slab_profile_volume(shape: SlabProfileShape, width: f64, depth: f64, thickness: f64) -> f64 {
    let area = match shape {
        SlabProfileShape::Circle => {
            let radius = width * 0.5;
            std::f64::consts::PI * radius * radius
        }
        SlabProfileShape::Ellipse => slab_profile_polygon_area(&slab_profile_ellipse_ring(
            width * 0.5,
            depth * 0.5,
            SLAB_PROFILE_ELLIPSE_SEGMENTS,
        )),
    };
    area * thickness
}

/// The closed horizontal boundary marker of the opening: the outline of the
/// cut on the slab's top face (world XY plane at `top`), never a filled solid.
fn slab_profile_marker(
    shape: SlabProfileShape,
    center_x: f64,
    center_y: f64,
    width: f64,
    depth: f64,
    top: f64,
) -> SemanticGeometry {
    let a = width * 0.5;
    let b = depth * 0.5;
    let segments = shape.marker_segments();
    let points: Vec<Point3> = (0..segments)
        .map(|index| {
            let theta = std::f64::consts::TAU * index as f64 / segments as f64;
            Point3 {
                x: center_x + a * theta.cos(),
                y: center_y + b * theta.sin(),
                z: top,
            }
        })
        .collect();
    SemanticGeometry::Polyline {
        points,
        bulges: Vec::new(),
        closed: true,
        width: 0.0,
    }
}

impl Application {
    /// `OPENINGPROFILESLAB <FLOOR|ROOF> <x> <y> <width> <depth> <CIRCLE|ELLIPSE>`:
    /// cut one non-rectangular opening into the selected floor/roof slab.
    pub(crate) fn opening_profile_slab(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = session.selection.refs();
        if refs.len() != 1 {
            return Err(invalid(
                "openingslabprofile.selection",
                format!(
                    "select exactly one floor or roof body to host the opening; {} row(s) are \
                     selected",
                    refs.len()
                ),
            ));
        }
        if refs[0].document != command.document {
            return Err(invalid(
                "openingslabprofile.selection",
                format!(
                    "the selected row belongs to document {}, not the active document {}",
                    refs[0].document.0, command.document.0
                ),
            ));
        }
        if !refs[0].instance.0.is_empty() {
            return Err(invalid(
                "openingslabprofile.selection",
                "the selected slab must be the top-level body, not a block instance member",
            ));
        }
        if refs[0].sub_element.is_some() {
            return Err(invalid(
                "openingslabprofile.selection",
                "the opening host must be a whole slab body, not a sub-element",
            ));
        }
        let host_id = refs[0].entity;
        let document_id = command.document;
        let drawing = self.drawing(document_id)?;
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::OpeningProfileSlab(input)) => input,
            _ => {
                return Err(invalid(
                    "openingslabprofile.payload",
                    "OPENINGPROFILESLAB takes <FLOOR|ROOF> <x> <y> <width> <depth> \
                     <CIRCLE|ELLIPSE>",
                ))
            }
        };
        let host_kind = SlabProfileHostKind::parse(&input.host_kind).ok_or_else(|| {
            invalid(
                "openingslabprofile.host_kind",
                format!(
                    "unknown slab host kind {:?}; expected FLOOR or ROOF",
                    input.host_kind
                ),
            )
        })?;
        let shape = SlabProfileShape::parse(&input.shape).ok_or_else(|| {
            invalid(
                "openingslabprofile.shape",
                format!(
                    "unknown slab opening shape {:?}; expected CIRCLE or ELLIPSE",
                    input.shape
                ),
            )
        })?;
        let host = read_slab_profile_host(drawing, host_id, host_kind)?;
        let width = validate_length("openingslabprofile.width", "the opening width", input.width)?;
        let depth = validate_length("openingslabprofile.depth", "the opening depth", input.depth)?;
        if shape == SlabProfileShape::Circle && (width - depth).abs() > 1e-9 * width.abs().max(1.0)
        {
            return Err(invalid(
                "openingslabprofile.shape",
                format!("CIRCLE requires width == depth; got width {width} and depth {depth}"),
            ));
        }
        let x_span = host.max.x - host.min.x;
        let y_span = host.max.y - host.min.y;
        if width >= x_span {
            return Err(invalid(
                "openingslabprofile.width",
                format!(
                    "the opening width {width} does not fit the {}'s x-span {x_span}",
                    host_kind.label()
                ),
            ));
        }
        if depth >= y_span {
            return Err(invalid(
                "openingslabprofile.depth",
                format!(
                    "the opening depth {depth} does not fit the {}'s y-span {y_span}",
                    host_kind.label()
                ),
            ));
        }
        let center_x = input.x;
        let center_y = input.y;
        let usable_x = (host.min.x + width * 0.5, host.max.x - width * 0.5);
        if !center_x.is_finite() || center_x < usable_x.0 || center_x > usable_x.1 {
            return Err(invalid(
                "openingslabprofile.offset",
                format!(
                    "the opening centre x {center_x} is outside the {}'s usable {}..{}",
                    host_kind.label(),
                    usable_x.0,
                    usable_x.1
                ),
            ));
        }
        let usable_y = (host.min.y + depth * 0.5, host.max.y - depth * 0.5);
        if !center_y.is_finite() || center_y < usable_y.0 || center_y > usable_y.1 {
            return Err(invalid(
                "openingslabprofile.offset",
                format!(
                    "the opening centre y {center_y} is outside the {}'s usable {}..{}",
                    host_kind.label(),
                    usable_y.0,
                    usable_y.1
                ),
            ));
        }
        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "openingslabprofile.kernel_busy: a solid boolean is running; wait for it to settle"
                    .into(),
            ));
        }
        let Some(slab_brep) = host.body.exact_brep().cloned() else {
            return Err(invalid(
                "openingslabprofile.host",
                format!(
                    "the selected {} has no exact B-rep to cut",
                    host_kind.label()
                ),
            ));
        };
        // The cutter spans the opening footprint and the full slab thickness
        // plus a margin on both faces.
        let cutter_curves =
            slab_profile_cutter_curves(&host, shape, center_x, center_y, width, depth);
        let cutter = self.exact_solid(
            session,
            command,
            &cutter_curves,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            host.thickness + 2.0 * SLAB_PROFILE_MARGIN,
            "openingslabprofile",
        )?;
        let Some(cutter_brep) = cutter.exact_brep().cloned() else {
            return Err(CadError::Invariant(
                "openingslabprofile.unexpected_missing_brep: the cutter came back without exact \
                 geometry"
                    .into(),
            ));
        };
        let result = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: TaskStamp::new(command.document, session.generation),
                operation: SolidOperation::Boolean {
                    op: BooleanOp::Subtract,
                    left: &slab_brep,
                    right: &cutter_brep,
                },
            },
            &|| false,
        )?;
        let cut_brep = match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(
                    "openingslabprofile.unexpected_mass: the modeler answered a subtract with \
                     mass properties"
                        .into(),
                ))
            }
            SolidOutcome::Unsupported { reason } => {
                return Err(CadError::Unsupported(format!(
                    "{}: {}",
                    reason.code, reason.detail
                )))
            }
            SolidOutcome::Failed { diagnostics } => {
                return Err(CadError::Unsupported(format!(
                    "solid.kernel_failed: {}",
                    crate::app_drawing::solids::kernel_failure_message(&diagnostics)
                )))
            }
        };
        let slab_after =
            crate::app_drawing::solids::solid_body(cut_brep, self.solid_tessellator.as_deref())?;
        let marker = slab_profile_marker(shape, center_x, center_y, width, depth, host.max.z);
        let marker_type_key = crate::app_drawing::class_name(&marker).to_string();
        let name = auto_name(drawing, "opening", "Opening");
        let approximate = shape.is_approximate();
        let approximation = if approximate {
            format!("polygonal-{SLAB_PROFILE_ELLIPSE_SEGMENTS}")
        } else {
            "exact".to_string()
        };
        let volume = slab_profile_volume(shape, width, depth, host.thickness);
        let slab_kind = host_kind.label();
        let mut identity = vec![
            text_property("Category", "opening"),
            text_property("Name", &name),
            text_property("Shape", shape.label()),
            text_property("SlabKind", slab_kind),
            text_property("HostEntityId", host.id.0.to_string()),
        ];
        if let Some(host_name) = host.name.as_deref() {
            identity.push(text_property("HostName", host_name));
        }
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Width", width),
                    real_property("Depth", depth),
                    real_property("Volume", volume),
                    text_property("Shape", shape.label()),
                    text_property("Approximation", &approximation),
                    text_property("SlabKind", slab_kind),
                ],
            ),
            pset(
                "Opening Data",
                vec![
                    real_property("Width", width),
                    real_property("Depth", depth),
                    real_property("CenterX", center_x),
                    real_property("CenterY", center_y),
                    text_property("SlabKind", slab_kind),
                    text_property("Shape", shape.label()),
                    text_property("HostId", host.id.0.to_string()),
                ],
            ),
            pset("Identity Data", identity),
        ];
        if let Some(level) = host.level.clone() {
            psets.push(level);
        }
        let element = native_element("opening", &name, psets);
        let mut candidate = drawing.clone();
        let transaction = crate::app_drawing::next_transaction_id();
        let mut slab_after_entity = host.entity.clone();
        slab_after_entity.geometry = SemanticGeometry::Body3d(Box::new(slab_after));
        let marker_id = candidate.allocate_entity_id();
        let marker_entity = DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(marker_id.0),
                type_key: marker_type_key,
                revision: Revision(0),
                source_handle: None,
            },
            id: marker_id,
            layer: host.entity.layer,
            space: host.entity.space.clone(),
            geometry: marker,
            draw_order: host.entity.draw_order.saturating_add(1),
        };
        let change_set = candidate.apply_entity_changes_with_bim(
            "openingslabprofile",
            transaction,
            vec![
                (host.id, Some(slab_after_entity.clone())),
                (marker_id, Some(marker_entity.clone())),
            ],
            &[(marker_id, Some(element.clone()))],
        )?;
        let stored_slab = candidate
            .entity(host.id)
            .cloned()
            .unwrap_or(slab_after_entity.clone());
        self.publish_candidate_with_bim(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "openingslabprofile".to_string(),
                patches: vec![
                    drawing_patch(host.id, Some(host.entity.clone()), Some(stored_slab)),
                    drawing_patch(marker_id, None, Some(marker_entity)),
                ],
                block_patches: Vec::new(),
                layer_patches: Vec::new(),
                style_patches: Vec::new(),
                dim_style_patches: Vec::new(),
                mleader_style_patches: Vec::new(),
                layout_patches: Vec::new(),
                merge_key: None,
            },
            vec![cad_db::BimPatch {
                id: marker_id,
                before: None,
                after: Some(element),
            }],
        )?;
        let message = format!(
            "OPENINGPROFILESLAB: cut {shape} opening `{name}` at ({center_x}, {center_y}), width \
             {width}, depth {depth} through {slab_kind} host {host} (slab={slab_kind}, \
             shape={shape}, center_x={center_x}, center_y={center_y}, width={width}, \
             depth={depth}, host={host}, approximate={approximate})",
            shape = shape.label(),
            host = host.id.0,
        );
        Ok(CommandOutcome {
            objects: vec![ObjectId(host.id.0), ObjectId(marker_id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(marker_id.0)),
                code: "openingslabprofile.applied".into(),
                message,
            }],
            measurement: None,
            point_report: None,
        })
    }
}
