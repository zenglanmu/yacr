//! Non-rectangular wall-hosted openings:
//! `OPENINGPROFILE <offset> <width> <height> <sill> <CIRCLE|ELLIPSE|ARCH>`.
//!
//! The host contract is the rectangular `OPENING` one: exactly one selected
//! wall body (`category = "wall"`) whose stored BIM psets carry the baseline
//! (`Identity Data` StartX/StartY/EndX/EndY), thickness, height and base
//! elevation (`Dimensions` Thickness/Height/BaseOffset). The opening is placed
//! on that baseline: `offset` is measured from the wall start to the opening
//! centre, `sill` is the bottom elevation above the wall base, and
//! `width`/`height` are the overall profile extents in the wall's elevation
//! plane. The shape token is case-insensitive.
//!
//! # Profile geometry
//!
//! The profile lies in the wall's elevation plane (baseline direction ×
//! vertical) and is extruded along the wall normal through the full thickness
//! plus a margin at both faces. One exact `Boolean Subtract` cuts the host
//! wall's exact B-rep; the opening row is never inserted as a body. The closed
//! boundary marker is a 32-segment `Polyline` on the wall's near face.
//!
//! * `CIRCLE`: width and height must be equal; radius `width / 2`, centre at
//!   `(offset, sill + height / 2)`. **Exact**: one circular profile curve
//!   swept into a right cylinder (`approximate = false`).
//! * `ELLIPSE`: full ellipse with semi-axes `width / 2` (along the wall) and
//!   `height / 2` (vertical), centred at `(offset, sill + height / 2)`.
//!   **Approximate**: the neutral B-rep curve vocabulary has no ellipse, so
//!   the cutter is a closed 64-segment polygon inscribed in the ellipse; the
//!   `openingprofile.applied` diagnostic says `approximate=true` and
//!   `Dimensions.Approximation` says `polygonal-64`.
//! * `ARCH`: a flat bottom of width `width`, two straight jambs up to
//!   `springline = height - width / 2`, and a semicircular head of radius
//!   `width / 2` centred at `(offset, sill + springline)`; requires
//!   `height > width / 2`. Total width is `width` and total height is
//!   `height`. **Exact**: lines plus one proper circular arc
//!   (`approximate = false`).
//!
//! # BIM
//!
//! The new element is category `opening`, named by `auto_name(drawing,
//! "opening", "Opening")`. `Dimensions`, `Opening Data` and `Identity Data`
//! carry width/height/sill/offset, the canonical shape token, the volume and
//! the anchoring host (`HostEntityId`, plus `HostName` when the host has one);
//! the host's `Level` pset is copied when present. The host wall geometry, the
//! new marker row and the BIM identity commit in one transaction/undo step.
//!
//! Refusals are named before the kernel runs and write nothing:
//! `openingprofile.selection`, `.host`, `.payload`, `.width`, `.height`,
//! `.sill`, `.offset`, `.shape`, `.kernel_busy`, plus the stable
//! `unsupported-runtime: solid-modeler` marker when no modeler is injected.

use super::*;

use cad_db::BimElement;
use cad_domain::{Body3d, BrepCurve, ObjectId, Point3, SemanticGeometry, SpaceId};
use cad_history::{drawing_patch, DrawingUndoRecord};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, SolidOperation, SolidOutcome, SolidProduct, SolidRequest,
};

/// Margin beyond each wall face so the cutter never meets a face in a
/// coincident-face boolean (same 0.05 as the rectangular opening cutter).
const PROFILE_MARGIN: f64 = 0.05;
/// Cutter polygon segments for the approximate ellipse profile.
const PROFILE_ELLIPSE_SEGMENTS: usize = 64;
/// Boundary-marker segments for a full circle or ellipse.
const PROFILE_MARKER_SEGMENTS: usize = 32;
/// Boundary-marker segments for the semicircular arch head.
const PROFILE_ARCH_MARKER_SEGMENTS: usize = 16;

/// The non-rectangular wall-opening profile shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OpeningProfileShape {
    Circle,
    Ellipse,
    Arch,
}

impl OpeningProfileShape {
    fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_uppercase().as_str() {
            "CIRCLE" => Some(Self::Circle),
            "ELLIPSE" => Some(Self::Ellipse),
            "ARCH" => Some(Self::Arch),
            _ => None,
        }
    }

    /// The canonical uppercase token stored in BIM text properties and the
    /// applied diagnostic.
    fn label(self) -> &'static str {
        match self {
            Self::Circle => "CIRCLE",
            Self::Ellipse => "ELLIPSE",
            Self::Arch => "ARCH",
        }
    }

    /// Whether the cutter is a bounded polygonal approximation of a curved
    /// profile. Only `ELLIPSE`, because the exact B-rep curve vocabulary has
    /// no ellipse.
    fn is_approximate(self) -> bool {
        matches!(self, Self::Ellipse)
    }
}

/// The wall an opening is hosted in, read from its stored BIM psets.
struct ProfileWallHost {
    id: EntityId,
    entity: DbEntity,
    body: Body3d,
    start: Point3,
    end: Point3,
    thickness: f64,
    base: f64,
    height: f64,
    /// The host wall's `Level` pset, copied onto the opening so it follows the
    /// same level move.
    level: Option<BimPropertySet>,
    /// The host's BIM name, copied as `HostName` when present.
    name: Option<String>,
}

fn profile_pset_real(element: &BimElement, set: &str, name: &str) -> Option<f64> {
    element
        .psets
        .iter()
        .find(|candidate| candidate.name == set)?
        .properties
        .iter()
        .find(|property| property.name == name)
        .and_then(|property| match property.value {
            cad_db::BimValue::Real { value, .. } => Some(value),
            _ => None,
        })
}

/// Read the selected wall's stored baseline, thickness, base and height.
fn read_profile_host(
    drawing: &cad_db::DrawingDatabase,
    id: EntityId,
) -> CadResult<ProfileWallHost> {
    let entity = drawing.entity(id).cloned().ok_or_else(|| {
        invalid(
            "openingprofile.host",
            format!("entity {} no longer exists", id.0),
        )
    })?;
    let SemanticGeometry::Body3d(body) = &entity.geometry else {
        return Err(invalid(
            "openingprofile.host",
            "the selected entity is not a 3D body",
        ));
    };
    let body = (**body).clone();
    let element = drawing.bim_element(id).ok_or_else(|| {
        invalid(
            "openingprofile.host",
            "the selected body carries no BIM identity; host the opening in a WALL",
        )
    })?;
    if element.category.as_deref() != Some("wall") {
        return Err(invalid(
            "openingprofile.host",
            format!(
                "the selected element is a {:?}, not a wall",
                element.category.as_deref().unwrap_or("non-BIM element")
            ),
        ));
    }
    let number = |set: &str, name: &str| {
        profile_pset_real(element, set, name).ok_or_else(|| {
            invalid(
                "openingprofile.host",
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
    let thickness = number("Dimensions", "Thickness")?;
    let height = number("Dimensions", "Height")?;
    if !(start.x.is_finite()
        && start.y.is_finite()
        && start.z.is_finite()
        && end.x.is_finite()
        && end.y.is_finite())
    {
        return Err(invalid(
            "openingprofile.host",
            "the wall's stored baseline is not finite",
        ));
    }
    if !thickness.is_finite() || thickness <= 0.0 {
        return Err(invalid(
            "openingprofile.host",
            format!("the wall's stored thickness {thickness} is not a positive finite length"),
        ));
    }
    if !height.is_finite() || height <= 0.0 {
        return Err(invalid(
            "openingprofile.host",
            format!("the wall's stored height {height} is not a positive finite length"),
        ));
    }
    Ok(ProfileWallHost {
        id,
        entity,
        body,
        start,
        end,
        thickness,
        base: start.z,
        height,
        level: level_pset_from_element(element),
        name: element.name.clone(),
    })
}

/// The wall-local elevation frame of one opening.
///
/// `point(s, z, across)` maps `s` along the wall baseline from the opening
/// centre, `z` vertically from the opening bottom (`sill`), and `across` along
/// the wall's left normal `(-dy, dx)` from the baseline.
struct ProfileFrame {
    origin: Point3,
    dx: f64,
    dy: f64,
    nx: f64,
    ny: f64,
    thickness: f64,
}

impl ProfileFrame {
    fn point(&self, s: f64, z: f64, across: f64) -> Point3 {
        Point3 {
            x: self.origin.x + self.dx * s + self.nx * across,
            y: self.origin.y + self.dy * s + self.ny * across,
            z: self.origin.z + z,
        }
    }

    /// Unit wall normal `(-dy, dx)`: the cutter extrusion direction from the
    /// near face through the wall.
    fn normal(&self) -> Point3 {
        Point3 {
            x: self.nx,
            y: self.ny,
            z: 0.0,
        }
    }

    /// Unit wall baseline direction.
    fn along(&self) -> Point3 {
        Point3 {
            x: self.dx,
            y: self.dy,
            z: 0.0,
        }
    }

    /// The plane the cutter profile is drawn in: just outside the near face.
    fn cutter_across(&self) -> f64 {
        -(self.thickness * 0.5 + PROFILE_MARGIN)
    }

    /// The plane the boundary marker is written on: the near wall face.
    fn near_face_across(&self) -> f64 {
        -self.thickness * 0.5
    }

    /// The extrusion distance through the full wall thickness plus margins.
    fn cutter_distance(&self) -> f64 {
        self.thickness + 2.0 * PROFILE_MARGIN
    }
}

/// The closed ellipse polygon as `(along, vertical)` offsets from its centre,
/// traversed counter-clockwise about the wall normal. Local `+vertical` for a
/// counter-clockwise loop about `normal` is `normal × along = -up`, hence the
/// negated sine.
fn ellipse_ring(width: f64, height: f64, segments: usize) -> Vec<(f64, f64)> {
    let a = width * 0.5;
    let b = height * 0.5;
    (0..segments)
        .map(|index| {
            let theta = std::f64::consts::TAU * index as f64 / segments as f64;
            (a * theta.cos(), -b * theta.sin())
        })
        .collect()
}

fn polygon_area(points: &[(f64, f64)]) -> f64 {
    let mut twice = 0.0;
    for index in 0..points.len() {
        let (x0, y0) = points[index];
        let (x1, y1) = points[(index + 1) % points.len()];
        twice += x0 * y1 - x1 * y0;
    }
    (twice * 0.5).abs()
}

/// The closed exact/approximate cutter profile in the wall elevation plane,
/// drawn on the near-side margin plane.
fn profile_cutter_curves(
    frame: &ProfileFrame,
    shape: OpeningProfileShape,
    width: f64,
    height: f64,
) -> Vec<BrepCurve> {
    let across = frame.cutter_across();
    match shape {
        OpeningProfileShape::Circle => {
            let radius = width * 0.5;
            vec![BrepCurve::Circle {
                center: frame.point(0.0, height * 0.5, across),
                normal: frame.normal(),
                u_dir: frame.along(),
                radius,
            }]
        }
        OpeningProfileShape::Ellipse => {
            let ring = ellipse_ring(width, height, PROFILE_ELLIPSE_SEGMENTS);
            let points: Vec<Point3> = ring
                .iter()
                .map(|&(s, dz)| frame.point(s, height * 0.5 + dz, across))
                .collect();
            (0..points.len())
                .map(|index| BrepCurve::Line {
                    start: points[index],
                    end: points[(index + 1) % points.len()],
                })
                .collect()
        }
        OpeningProfileShape::Arch => {
            let radius = width * 0.5;
            let springline = height - radius;
            let bottom_right = frame.point(radius, 0.0, across);
            let bottom_left = frame.point(-radius, 0.0, across);
            let left_spring = frame.point(-radius, springline, across);
            let right_spring = frame.point(radius, springline, across);
            vec![
                BrepCurve::Line {
                    start: bottom_right,
                    end: bottom_left,
                },
                BrepCurve::Line {
                    start: bottom_left,
                    end: left_spring,
                },
                // The top half-circle from the left springline over the top to
                // the right springline is counter-clockwise about the wall
                // normal (`u_dir = along`, `v_dir = normal × along = -up`).
                BrepCurve::Arc {
                    center: frame.point(0.0, springline, across),
                    normal: frame.normal(),
                    u_dir: frame.along(),
                    radius,
                    start: left_spring,
                    end: right_spring,
                },
                BrepCurve::Line {
                    start: right_spring,
                    end: bottom_right,
                },
            ]
        }
    }
}

/// The closed boundary marker on the wall's near face: a segmented outline of
/// the cut. `ARCH` uses two straight jambs, the bottom edge and a segmented
/// semicircular head; circle and ellipse are 32-segment outlines.
fn profile_marker(
    frame: &ProfileFrame,
    shape: OpeningProfileShape,
    width: f64,
    height: f64,
) -> SemanticGeometry {
    let across = frame.near_face_across();
    let points: Vec<Point3> = match shape {
        OpeningProfileShape::Circle => {
            let radius = width * 0.5;
            (0..PROFILE_MARKER_SEGMENTS)
                .map(|index| {
                    let theta =
                        std::f64::consts::TAU * index as f64 / PROFILE_MARKER_SEGMENTS as f64;
                    frame.point(
                        radius * theta.cos(),
                        height * 0.5 + radius * theta.sin(),
                        across,
                    )
                })
                .collect()
        }
        OpeningProfileShape::Ellipse => {
            let a = width * 0.5;
            let b = height * 0.5;
            (0..PROFILE_MARKER_SEGMENTS)
                .map(|index| {
                    let theta =
                        std::f64::consts::TAU * index as f64 / PROFILE_MARKER_SEGMENTS as f64;
                    frame.point(a * theta.cos(), height * 0.5 + b * theta.sin(), across)
                })
                .collect()
        }
        OpeningProfileShape::Arch => {
            let radius = width * 0.5;
            let springline = height - radius;
            let mut points = vec![
                frame.point(-radius, 0.0, across),
                frame.point(radius, 0.0, across),
                frame.point(radius, springline, across),
            ];
            for step in 1..=PROFILE_ARCH_MARKER_SEGMENTS {
                let angle =
                    std::f64::consts::PI * step as f64 / PROFILE_ARCH_MARKER_SEGMENTS as f64;
                points.push(frame.point(
                    radius * angle.cos(),
                    springline + radius * angle.sin(),
                    across,
                ));
            }
            points
        }
    };
    SemanticGeometry::Polyline {
        points,
        bulges: Vec::new(),
        closed: true,
        width: 0.0,
    }
}

/// The removed material volume through the wall thickness. Circle and arch
/// use their exact analytic area; the ellipse uses the area of the actual
/// 64-segment cutter polygon (not the analytic ellipse area) so the declared
/// volume matches the geometry that was cut.
fn profile_volume(shape: OpeningProfileShape, width: f64, height: f64, thickness: f64) -> f64 {
    let area = match shape {
        OpeningProfileShape::Circle => {
            let radius = width * 0.5;
            std::f64::consts::PI * radius * radius
        }
        OpeningProfileShape::Ellipse => {
            let ring = ellipse_ring(width, height, PROFILE_ELLIPSE_SEGMENTS);
            polygon_area(&ring)
        }
        OpeningProfileShape::Arch => {
            let radius = width * 0.5;
            let springline = height - radius;
            width * springline + 0.5 * std::f64::consts::PI * radius * radius
        }
    };
    area * thickness
}

impl Application {
    /// `OPENINGPROFILE <offset> <width> <height> <sill> <CIRCLE|ELLIPSE|ARCH>`:
    /// cut one non-rectangular opening into the selected wall.
    pub(crate) fn opening_profile(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let refs = session.selection.refs();
        if refs.len() != 1 {
            return Err(invalid(
                "openingprofile.selection",
                format!(
                    "select exactly one wall body to host the opening; {} row(s) are selected",
                    refs.len()
                ),
            ));
        }
        if refs[0].document != command.document {
            return Err(invalid(
                "openingprofile.selection",
                format!(
                    "the selected row belongs to document {}, not the active document {}",
                    refs[0].document.0, command.document.0
                ),
            ));
        }
        if !refs[0].instance.0.is_empty() {
            return Err(invalid(
                "openingprofile.selection",
                "the selected wall must be the top-level body, not a block instance member",
            ));
        }
        if refs[0].sub_element.is_some() {
            return Err(invalid(
                "openingprofile.selection",
                "the opening host must be a whole wall body, not a sub-element",
            ));
        }
        let host_id = refs[0].entity;
        let document_id = command.document;
        let drawing = self.drawing(document_id)?;
        let host = read_profile_host(drawing, host_id)?;
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::OpeningProfile(input)) => input,
            _ => {
                return Err(invalid(
                    "openingprofile.payload",
                    "OPENINGPROFILE takes <offset> <width> <height> <sill> \
                     <CIRCLE|ELLIPSE|ARCH>",
                ))
            }
        };
        let shape = OpeningProfileShape::parse(&input.shape).ok_or_else(|| {
            invalid(
                "openingprofile.shape",
                format!(
                    "unknown opening profile shape {:?}; expected CIRCLE, ELLIPSE or ARCH",
                    input.shape
                ),
            )
        })?;
        let length =
            ((host.end.x - host.start.x).powi(2) + (host.end.y - host.start.y).powi(2)).sqrt();
        if !length.is_finite() || length <= 0.0 {
            return Err(invalid(
                "openingprofile.host",
                "the wall's stored baseline has no usable length",
            ));
        }
        let width = validate_length("openingprofile.width", "the opening width", input.width)?;
        let height = validate_length("openingprofile.height", "the opening height", input.height)?;
        if width >= length {
            return Err(invalid(
                "openingprofile.width",
                format!("the opening width {width} does not fit a wall {length} long"),
            ));
        }
        if !input.sill.is_finite() || input.sill < 0.0 || input.sill + height > host.height + 1e-9 {
            return Err(invalid(
                "openingprofile.sill",
                format!(
                    "the opening spans sill {}..{}, outside the wall's 0..{}",
                    input.sill,
                    input.sill + height,
                    host.height
                ),
            ));
        }
        let offset = input.offset;
        if !offset.is_finite() || offset < width * 0.5 || offset > length - width * 0.5 {
            return Err(invalid(
                "openingprofile.offset",
                format!("the opening centre {offset} is outside the wall's usable 0..{length}"),
            ));
        }
        match shape {
            OpeningProfileShape::Circle => {
                if (width - height).abs() > 1e-9 * width.abs().max(1.0) {
                    return Err(invalid(
                        "openingprofile.shape",
                        format!(
                            "CIRCLE requires width == height; got width {width} and height \
                             {height}"
                        ),
                    ));
                }
            }
            OpeningProfileShape::Arch => {
                if height <= width * 0.5 {
                    return Err(invalid(
                        "openingprofile.shape",
                        format!(
                            "ARCH requires height > width / 2 (the head radius); got height \
                             {height} and width {width}"
                        ),
                    ));
                }
            }
            OpeningProfileShape::Ellipse => {}
        }
        let dx = (host.end.x - host.start.x) / length;
        let dy = (host.end.y - host.start.y) / length;
        let (nx, ny) = (-dy, dx);
        let origin = Point3 {
            x: host.start.x + dx * offset,
            y: host.start.y + dy * offset,
            z: host.base + input.sill,
        };
        let frame = ProfileFrame {
            origin,
            dx,
            dy,
            nx,
            ny,
            thickness: host.thickness,
        };
        let cutter_curves = profile_cutter_curves(&frame, shape, width, height);
        let Some(modeler) = self.solid_modeler.clone() else {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        };
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "openingprofile.kernel_busy: a solid boolean is running; wait for it to settle"
                    .into(),
            ));
        }
        let Some(wall_brep) = host.body.exact_brep().cloned() else {
            return Err(invalid(
                "openingprofile.host",
                "the selected wall has no exact B-rep to cut",
            ));
        };
        let cutter = self.exact_solid(
            session,
            command,
            &cutter_curves,
            frame.normal(),
            frame.cutter_distance(),
            "openingprofile",
        )?;
        let Some(cutter_brep) = cutter.exact_brep().cloned() else {
            return Err(CadError::Invariant(
                "openingprofile.unexpected_missing_brep: the cutter came back without exact \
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
                    left: &wall_brep,
                    right: &cutter_brep,
                },
            },
            &|| false,
        )?;
        let cut_brep =
            match result.outcome {
                SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
                SolidOutcome::Success(SolidProduct::Mass(_)) => return Err(CadError::Invariant(
                    "openingprofile.unexpected_mass: the modeler answered a subtract with mass \
                     properties"
                        .into(),
                )),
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
        let wall_after =
            crate::app_drawing::solids::solid_body(cut_brep, self.solid_tessellator.as_deref())?;
        let name = auto_name(drawing, "opening", "Opening");
        let approximate = shape.is_approximate();
        let approximation = if approximate {
            format!("polygonal-{PROFILE_ELLIPSE_SEGMENTS}")
        } else {
            "exact".to_string()
        };
        let volume = profile_volume(shape, width, height, host.thickness);
        let mut identity = vec![
            text_property("Category", "opening"),
            text_property("Name", &name),
            text_property("Shape", shape.label()),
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
                    real_property("Height", height),
                    real_property("Sill", input.sill),
                    real_property("Offset", offset),
                    real_property("Volume", volume),
                    text_property("Shape", shape.label()),
                    text_property("Approximation", &approximation),
                ],
            ),
            pset(
                "Opening Data",
                vec![
                    real_property("Width", width),
                    real_property("Height", height),
                    real_property("Sill", input.sill),
                    real_property("Offset", offset),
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
        let mut wall_after_entity = host.entity.clone();
        wall_after_entity.geometry = SemanticGeometry::Body3d(Box::new(wall_after));
        let marker_id = candidate.allocate_entity_id();
        let marker = profile_marker(&frame, shape, width, height);
        let type_key = crate::app_drawing::class_name(&marker).to_string();
        let marker_entity = DbEntity {
            object: cad_db::DbObject {
                id: ObjectId(marker_id.0),
                type_key,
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
            "openingprofile",
            transaction,
            vec![
                (host.id, Some(wall_after_entity.clone())),
                (marker_id, Some(marker_entity.clone())),
            ],
            &[(marker_id, Some(element.clone()))],
        )?;
        let stored_wall = candidate
            .entity(host.id)
            .cloned()
            .unwrap_or(wall_after_entity.clone());
        self.publish_candidate_with_bim(
            document_id,
            candidate,
            DrawingUndoRecord {
                transaction: change_set.transaction,
                label: "openingprofile".to_string(),
                patches: vec![
                    drawing_patch(host.id, Some(host.entity.clone()), Some(stored_wall)),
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
            "OPENINGPROFILE: cut {shape} opening `{name}` at offset {offset}, width {width}, \
             height {height}, sill {sill} into wall {host} (approximate={approximate})",
            shape = shape.label(),
            sill = input.sill,
            host = host.id.0,
        );
        Ok(CommandOutcome {
            objects: vec![ObjectId(host.id.0), ObjectId(marker_id.0)],
            changes: Some(Arc::new(change_set)),
            diagnostics: vec![Diagnostic {
                object: Some(ObjectId(marker_id.0)),
                code: "openingprofile.applied".into(),
                message,
            }],
            measurement: None,
            point_report: None,
        })
    }
}
