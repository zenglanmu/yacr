//! `DUCTFITTING` and `PIPEFITTING`: 90-degree MEP fittings.
//!
//! `DUCTFITTING` extrudes a planar L-shaped rectangular footprint along world
//! `+Z` by the declared height: two straight rectangular arms of `width`
//! meeting at the corner. The arms overlap at the corner, so the footprint area
//! is `2 * arm * width - width * width` and the real volume is that area times
//! the height.
//!
//! `PIPEFITTING` builds two full-circular-section legs from the corner: one
//! extruded along `+X` by `arm` and one along `+Y` by `arm`, both of diameter
//! `diameter`. The two legs overlap near the corner, so the final body is their
//! **exact boolean union** through the injected solid modeler (never two loose
//! bodies). The `LegVolume` pset is the sum of both leg volumes
//! (`2 * pi * r^2 * arm`), **not** the net volume of the union where the legs
//! overlap.
//!
//! Both commands commit the body and its declared BIM identity (category,
//! name, psets) in one revision and one undo step. Every refusal happens
//! before any write; a carrier without a solid modeler refuses both with the
//! stable `unsupported-runtime: solid-modeler` marker.

use super::framing::perpendicular;
use super::*;

use cad_domain::{BrepCurve, Point3, TaskStamp};
use cad_kernel_adapter::{
    execute_solid, BooleanOp, SolidOperation, SolidOutcome, SolidProduct, SolidRequest,
};

impl Application {
    /// `DUCTFITTING <x> <y> <z> <width> <arm> <height> [name]`.
    pub(crate) fn build_duct_fitting(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::DuctFitting(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "ductfitting.payload",
                    "DUCTFITTING takes <x> <y> <z> <width> <arm> <height> [name]",
                ))
            }
        };
        require_point(input.corner, "ductfitting.point", "corner")?;
        let width = validate_length("ductfitting.width", "the fitting width", input.width)?;
        let arm = validate_length("ductfitting.arm", "the fitting arm", input.arm)?;
        let height = validate_length("ductfitting.height", "the fitting height", input.height)?;
        if arm <= width {
            return Err(invalid(
                "ductfitting.arm",
                format!(
                    "the arm {arm} must be greater than the duct width {width} so the L-shaped \
                     elbow does not self-intersect"
                ),
            ));
        }
        let x = input.corner.x;
        let y = input.corner.y;
        let z = input.corner.z;
        let corner = |dx: f64, dy: f64| Point3 {
            x: x + dx,
            y: y + dy,
            z,
        };
        let a = corner(0.0, 0.0);
        let b = corner(arm, 0.0);
        let c = corner(arm, width);
        let d = corner(width, width);
        let e = corner(width, arm);
        let f = corner(0.0, arm);
        let curves = vec![
            BrepCurve::Line { start: a, end: b },
            BrepCurve::Line { start: b, end: c },
            BrepCurve::Line { start: c, end: d },
            BrepCurve::Line { start: d, end: e },
            BrepCurve::Line { start: e, end: f },
            BrepCurve::Line { start: f, end: a },
        ];
        let up = Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        };
        let body = self.exact_solid(session, command, &curves, up, height, "ductfitting")?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("ductfitting.name", name)?,
            None => auto_name(drawing, "duct_fitting", "DuctFitting"),
        };
        let area = 2.0 * arm * width - width * width;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Width", width),
                    real_property("Arm", arm),
                    real_property("Height", height),
                    real_property("Area", area),
                    real_property("Volume", area * height),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "duct_fitting"),
                    text_property("Name", &name),
                    real_property("CornerX", x),
                    real_property("CornerY", y),
                    real_property("CornerZ", z),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(drawing, z) {
            psets.push(level);
        }
        let element = native_element("duct_fitting", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            "duct_fitting",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "ductfitting.created".into(),
            message: format!(
                "DUCTFITTING: created `{name}` (width {width}, arm {arm}, height {height}) at \
                 ({x}, {y}, {z})"
            ),
        }];
        Ok(outcome)
    }

    /// `PIPEFITTING <x> <y> <z> <diameter> <arm> [name]`.
    pub(crate) fn build_pipe_fitting(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::PipeFitting(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "pipefitting.payload",
                    "PIPEFITTING takes <x> <y> <z> <diameter> <arm> [name]",
                ))
            }
        };
        require_point(input.corner, "pipefitting.point", "corner")?;
        let diameter = validate_length(
            "pipefitting.diameter",
            "the fitting diameter",
            input.diameter,
        )?;
        let arm = validate_length("pipefitting.arm", "the fitting arm", input.arm)?;
        let radius = diameter * 0.5;
        if arm <= radius {
            return Err(invalid(
                "pipefitting.arm",
                format!(
                    "the arm {arm} must be greater than the pipe radius {radius} so the two legs \
                     overlap and union into one body"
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
                "pipefitting.kernel_busy: a solid boolean is running; wait for it to settle".into(),
            ));
        }
        let corner = input.corner;
        let x_dir = Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        };
        let y_dir = Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        };
        let leg_profile = |dir: Point3| {
            [BrepCurve::Circle {
                center: corner,
                normal: dir,
                u_dir: perpendicular(dir),
                radius,
            }]
        };
        let along_x = self.exact_solid(
            session,
            command,
            &leg_profile(x_dir),
            x_dir,
            arm,
            "pipefitting",
        )?;
        let Some(x_brep) = along_x.exact_brep().cloned() else {
            return Err(CadError::Invariant(
                "pipefitting.unexpected_missing_brep: the +X leg came back without exact \
                 geometry"
                    .into(),
            ));
        };
        let along_y = self.exact_solid(
            session,
            command,
            &leg_profile(y_dir),
            y_dir,
            arm,
            "pipefitting",
        )?;
        let Some(y_brep) = along_y.exact_brep().cloned() else {
            return Err(CadError::Invariant(
                "pipefitting.unexpected_missing_brep: the +Y leg came back without exact \
                 geometry"
                    .into(),
            ));
        };
        let result = execute_solid(
            modeler.as_ref(),
            &SolidRequest {
                stamp: TaskStamp::new(command.document, session.generation),
                operation: SolidOperation::Boolean {
                    op: BooleanOp::Union,
                    left: &x_brep,
                    right: &y_brep,
                },
            },
            &|| false,
        )?;
        let union_brep = match result.outcome {
            SolidOutcome::Success(SolidProduct::Body { brep, .. }) => brep,
            SolidOutcome::Success(SolidProduct::Mass(_)) => {
                return Err(CadError::Invariant(
                    "pipefitting.unexpected_mass: the modeler answered a union with mass \
                     properties"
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
        let body =
            crate::app_drawing::solids::solid_body(union_brep, self.solid_tessellator.as_deref())?;
        let drawing = self.drawing(command.document)?;
        let name = match input.name.as_deref() {
            Some(name) => validate_name("pipefitting.name", name)?,
            None => auto_name(drawing, "pipe_fitting", "PipeFitting"),
        };
        let leg_volume = 2.0 * std::f64::consts::PI * radius * radius * arm;
        let mut psets = vec![
            pset(
                "Dimensions",
                vec![
                    real_property("Diameter", diameter),
                    real_property("Radius", radius),
                    real_property("Arm", arm),
                    real_property("LegVolume", leg_volume),
                ],
            ),
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "pipe_fitting"),
                    text_property("Name", &name),
                    real_property("CornerX", corner.x),
                    real_property("CornerY", corner.y),
                    real_property("CornerZ", corner.z),
                ],
            ),
        ];
        if let Some(level) = level_pset_for_z(drawing, corner.z) {
            psets.push(level);
        }
        let element = native_element("pipe_fitting", &name, psets);
        let mut outcome = self.insert_with_bim(
            session,
            command,
            vec![ArchitectureEntry::typed(
                SemanticGeometry::Body3d(Box::new(body)),
                crate::app_drawing::solids::SOLID_TYPE_KEY,
            )
            .with_element(element)],
            "pipe_fitting",
        )?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "pipefitting.created".into(),
            message: format!(
                "PIPEFITTING: created `{name}` (diameter {diameter}, arm {arm}) as the union of \
                 the +X and +Y legs at ({}, {}, {})",
                corner.x, corner.y, corner.z
            ),
        }];
        Ok(outcome)
    }
}
