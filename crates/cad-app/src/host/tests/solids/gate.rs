#![allow(unused_imports, unused_macros)]
use super::*;

#[derive(Default)]
pub(crate) struct Gate {
    open: Mutex<bool>,
    ready: Condvar,
}
impl Gate {
    fn wait(&self) {
        let mut open = self.open.lock().expect("gate");
        while !*open {
            open = self.ready.wait(open).expect("gate wait");
        }
    }

    pub(crate) fn release(&self) {
        *self.open.lock().expect("gate") = true;
        self.ready.notify_all();
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Answer {
    Body,
    /// A real, but unrepresentable, folded result: two disjoint shells (the
    /// shape a disjoint `UNION` produces).
    MultiShell,
    Unsupported,
}
pub(crate) struct GatedModeler {
    gate: Arc<Gate>,
    answer: Answer,
    ops: Arc<Mutex<Vec<BooleanOp>>>,
}
impl SolidModeler for GatedModeler {
    fn registration(&self) -> cad_domain::Registration {
        cad_domain::Registration {
            type_key: "test.gated-solid".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["booleans".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::all(),
            booleans: true,
            mass_properties: false,
            chamfer: false,
            offset_face: false,
            extrude_profile: false,
            revolve_profile: false,
            fillet: false,
            shell: false,
            nurbs: false,
        }
    }

    fn execute(
        &self,
        request: &SolidRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<SolidResult> {
        let outcome = match request.operation {
            SolidOperation::Primitive { .. } => SolidOutcome::Success(SolidProduct::Body {
                brep: unit_box(),
                diagnostics: Vec::new(),
            }),
            SolidOperation::Boolean { op, .. } => {
                self.ops.lock().expect("op log").push(op);
                // Block until the test has observed `Running`.
                self.gate.wait();
                match self.answer {
                    Answer::Body => SolidOutcome::Success(SolidProduct::Body {
                        brep: unit_box(),
                        diagnostics: vec![Diagnostic {
                            object: None,
                            code: "solid.test_note".into(),
                            message: "the fake kernel folded the operands".into(),
                        }],
                    }),
                    Answer::MultiShell => SolidOutcome::Success(SolidProduct::Body {
                        brep: two_shell_box(),
                        diagnostics: Vec::new(),
                    }),
                    Answer::Unsupported => SolidOutcome::Unsupported {
                        reason: cad_kernel_adapter::SolidUnsupportedReason {
                            code: "solid.lift_requires_planar",
                            operation: request.operation.family(),
                            detail: "the fake kernel only folds planar bodies".into(),
                        },
                    },
                }
            }
            other => panic!("a boolean must not send {other:?}"),
        };
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome,
        })
    }
}
/// A modeler whose boolean call panics immediately: the task seam must report a
/// failure, never a cancel, and never publish a body.
pub(crate) struct PanicModeler;
impl SolidModeler for PanicModeler {
    fn registration(&self) -> cad_domain::Registration {
        cad_domain::Registration {
            type_key: "test.panic-solid".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["booleans".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::all(),
            booleans: true,
            mass_properties: false,
            chamfer: false,
            offset_face: false,
            extrude_profile: false,
            revolve_profile: false,
            fillet: false,
            shell: false,
            nurbs: false,
        }
    }

    fn execute(
        &self,
        request: &SolidRequest<'_>,
        _cancelled: &(dyn Fn() -> bool + Sync),
    ) -> CadResult<SolidResult> {
        match request.operation {
            SolidOperation::Primitive { .. } => Ok(SolidResult {
                stamp: request.stamp.clone(),
                outcome: SolidOutcome::Success(SolidProduct::Body {
                    brep: unit_box(),
                    diagnostics: Vec::new(),
                }),
            }),
            SolidOperation::Boolean { .. } => panic!("the fake kernel exploded"),
            other => panic!("a boolean must not send {other:?}"),
        }
    }
}
pub(crate) fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}
pub(crate) fn controller_with(modeler: Arc<dyn SolidModeler>) -> HostController {
    let mut controller =
        HostController::with_blank_document([800.0, 600.0]).expect("blank document");
    controller.application.set_solid_modeler(Some(modeler));
    controller
}
pub(crate) fn controller(
    answer: Answer,
) -> (HostController, Arc<Gate>, Arc<Mutex<Vec<BooleanOp>>>) {
    let gate = Arc::new(Gate::default());
    let ops = Arc::new(Mutex::new(Vec::new()));
    let modeler: Arc<dyn SolidModeler> = Arc::new(GatedModeler {
        gate: gate.clone(),
        answer,
        ops: ops.clone(),
    });
    (controller_with(modeler), gate, ops)
}
/// `COLOR <aci>`: the session token the create funnel stamps on new rows.
pub(crate) fn set_color(controller: &mut HostController, aci: i16) {
    controller
        .execute(Command {
            schema_version: 1,
            id: CommandId::Extended(ExtendedCommandId::Color),
            document: controller.document_id,
            viewport: controller.viewport_id,
            payload: CommandPayload::CurrentColor(aci),
        })
        .unwrap_or_else(|error| panic!("COLOR {aci} must store: {error:?}"));
}
pub(crate) fn box_command(controller: &HostController, x: f64) -> Command {
    Command {
        schema_version: 1,
        id: CommandId::Extended(ExtendedCommandId::Box),
        document: controller.document_id,
        viewport: controller.viewport_id,
        payload: CommandPayload::Points(vec![p3(x, 0.0, 0.0), p3(x + 1.0, 1.0, 1.0)]),
    }
}
pub(crate) fn create_box(controller: &mut HostController, x: f64) -> EntityId {
    let outcome = controller.execute(box_command(controller, x)).expect("BOX");
    EntityId(outcome.objects[0].0)
}
pub(crate) fn select(controller: &mut HostController, ids: &[EntityId]) {
    controller.session.selection = SelectionSet::from_refs(ids.iter().map(|id| SelectionRef {
        document: controller.document_id,
        entity: *id,
        instance: InstancePath::default(),
        sub_element: None,
    }));
}
pub(crate) fn boolean(controller: &HostController, ext: ExtendedCommandId) -> Command {
    Command {
        schema_version: 1,
        id: CommandId::Extended(ext),
        document: controller.document_id,
        viewport: controller.viewport_id,
        payload: CommandPayload::None,
    }
}
pub(crate) fn entity_count(controller: &HostController) -> usize {
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entities()
        .count()
}
pub(crate) fn revision(controller: &HostController) -> Revision {
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .revision()
}
pub(crate) fn undo_depth(controller: &HostController) -> usize {
    controller
        .application
        .history
        .get(&controller.document_id)
        .map_or(0, |history| history.undo_depth())
}
pub(crate) fn is_solid(controller: &HostController, id: EntityId) -> bool {
    controller.application.workspace.documents[&controller.document_id]
        .drawing
        .entity(id)
        .is_some_and(|entity| {
            entity.object.type_key == "AcDb3dSolid"
                && matches!(
                    &entity.geometry,
                    SemanticGeometry::Body3d(body)
                        if body.kind == BodyKind::Solid
                            && matches!(body.exact, BodyExact::Exact(_))
                )
        })
}
/// Poll until the job leaves `Running` (the gate must already be released).
pub(crate) fn wait_settled(controller: &mut HostController) -> SolidBooleanPoll {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match controller.poll_solid_boolean() {
            SolidBooleanPoll::Running => {
                assert!(Instant::now() < deadline, "the boolean did not settle");
                std::thread::sleep(Duration::from_millis(2));
            }
            poll => return poll,
        }
    }
}

// ---- fixture: a closed planar unit box ------------------------------------
pub(crate) fn vsub(a: Point3, b: Point3) -> Point3 {
    p3(a.x - b.x, a.y - b.y, a.z - b.z)
}
pub(crate) fn vcross(a: Point3, b: Point3) -> Point3 {
    p3(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}
pub(crate) fn vlen(v: Point3) -> f64 {
    (v.x * v.x + v.y * v.y + v.z * v.z).sqrt()
}
pub(crate) fn unit(v: Point3) -> Point3 {
    let length = vlen(v);
    if length > 1e-12 {
        p3(v.x / length, v.y / length, v.z / length)
    } else {
        p3(0.0, 0.0, 0.0)
    }
}
pub(crate) fn plane_face(id: u32, cycle: &[Point3]) -> BrepFace {
    let origin = cycle[0];
    let u_dir = cycle
        .iter()
        .map(|corner| unit(vsub(*corner, origin)))
        .find(|direction| vlen(*direction) > 0.0)
        .unwrap_or(p3(1.0, 0.0, 0.0));
    let normal = unit(vcross(vsub(cycle[1], origin), vsub(cycle[2], origin)));
    let edges = (0..cycle.len())
        .map(|i| BrepCurve::Line {
            start: cycle[i],
            end: cycle[(i + 1) % cycle.len()],
        })
        .collect();
    BrepFace {
        id,
        surface: BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        },
        reversed: false,
        loops: vec![BrepLoop { edges }],
        tolerance: None,
        domain: None,
    }
}
/// A closed planar unit box `[0,1]³` with its minimum corner at `origin`.
pub(crate) fn box_at(origin: Point3) -> BrepData {
    let corners = [
        p3(origin.x, origin.y, origin.z),
        p3(origin.x + 1.0, origin.y, origin.z),
        p3(origin.x + 1.0, origin.y + 1.0, origin.z),
        p3(origin.x, origin.y + 1.0, origin.z),
        p3(origin.x, origin.y, origin.z + 1.0),
        p3(origin.x + 1.0, origin.y, origin.z + 1.0),
        p3(origin.x + 1.0, origin.y + 1.0, origin.z + 1.0),
        p3(origin.x, origin.y + 1.0, origin.z + 1.0),
    ];
    let cycles: [&[usize]; 6] = [
        &[0, 3, 2, 1],
        &[4, 5, 6, 7],
        &[0, 1, 5, 4],
        &[1, 2, 6, 5],
        &[2, 3, 7, 6],
        &[3, 0, 4, 7],
    ];
    let faces = cycles
        .iter()
        .enumerate()
        .map(|(id, cycle)| {
            let points: Vec<Point3> = cycle.iter().map(|&index| corners[index]).collect();
            plane_face(id as u32, &points)
        })
        .collect();
    BrepData {
        shells: vec![BrepShell { id: 0, faces }],
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}
/// A closed planar unit box `[0,1]³`.
pub(crate) fn unit_box() -> BrepData {
    box_at(p3(0.0, 0.0, 0.0))
}
/// The multi-lump shape a disjoint `UNION` answers with: two separated closed
/// shells, i.e. exactly what this build cannot store as one connected body.
pub(crate) fn two_shell_box() -> BrepData {
    let first = box_at(p3(0.0, 0.0, 0.0));
    let mut second = box_at(p3(3.0, 0.0, 0.0));
    second.shells[0].id = 1;
    let mut shells = first.shells;
    shells.extend(second.shells);
    BrepData {
        shells,
        placement: None,
        tolerance: None,
        kernel_record: None,
    }
}

// ---- commit contracts -----------------------------------------------------
