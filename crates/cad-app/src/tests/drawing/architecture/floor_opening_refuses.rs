
impl SolidModeler for BlockingSlabBooleanModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.blocking-slab-boolean".into(),
            version: 1,
            priority: 1,
            entity_types: vec!["3DSOLID".into()],
            capabilities: vec!["booleans".into()],
        }
    }

    fn capabilities(&self) -> ModelerCapabilities {
        ModelerCapabilities {
            primitives: ModelerPrimitives::default(),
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
        while !self.release.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(1));
        }
        Ok(SolidResult {
            stamp: request.stamp.clone(),
            outcome: SolidOutcome::Success(SolidProduct::Body {
                brep: super::super::solids::unit_box(),
                diagnostics: Vec::new(),
            }),
        })
    }
}

#[test]
fn floor_opening_refuses_while_a_solid_boolean_is_running() {
    let (mut app, mut session, _calls) = app_with_box_floor(6.0, false);
    let release = Arc::new(AtomicBool::new(false));
    let floor = drawing(&app).entity(EntityId(20)).expect("floor").clone();
    let brep = match &floor.geometry {
        SemanticGeometry::Body3d(body) => body.exact_brep().cloned().expect("exact floor brep"),
        other => panic!("expected a body, got {other:?}"),
    };
    let operands = (0..2)
        .map(|_| crate::tasks::SolidBooleanOperand {
            id: floor.id,
            revision: floor.object.revision,
            brep: brep.clone(),
            snapshot: floor.clone(),
        })
        .collect();
    app.start_solid_boolean(
        crate::tasks::SolidBooleanPlan {
            document: DocumentId(1),
            op: BooleanOp::Subtract,
            layer: LayerId(0),
            space: SpaceId::Model,
            draw_order: 0,
            operands,
        },
        Arc::new(BlockingSlabBooleanModeler {
            release: release.clone(),
        }),
    )
    .expect("hold the boolean slot");
    assert!(app.solid_boolean_running(), "the kernel slot is held");

    session.selection = SelectionSet::from_refs([ref_of(20)]);
    let before = drawing(&app).revision();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Opening,
        floor_opening_input(1.5, 1.0, 1.0, 0.6),
    )
    .expect_err("boolean busy");
    let text = refusal_text(error);
    assert!(text.starts_with("opening.kernel_busy:"), "{text}");
    assert!(
        text.contains("a solid boolean is running; wait for it to settle"),
        "{text}"
    );
    assert_eq!(drawing(&app).revision(), before);
    assert_eq!(undo_depth(&app), 0);

    release.store(true, Ordering::SeqCst);
    app.abort_solid_boolean();
}
