// ---------------------------------------------------------------- refusals ---

#[test]
fn openingslabprofile_refuses_bad_shapes_dimensions_bounds_and_payloads_without_writing() {
    let (mut app, mut session, calls) = app_with_floor();
    session.selection = SelectionSet::from_refs([ref_of(20)]);
    let shape = "openingslabprofile.shape";
    let width = "openingslabprofile.width";
    let depth = "openingslabprofile.depth";
    let offset = "openingslabprofile.offset";
    let host_kind = "openingslabprofile.host_kind";
    // (host_kind, x, y, width, depth, shape, code)
    let cases: Vec<(&str, f64, f64, f64, f64, &str, &str)> = vec![
        ("FLOOR", 1.5, 1.0, 0.6, 0.6, "TRIANGLE", shape),
        ("FLOOR", 1.5, 1.0, 0.6, 0.6, "   ", shape),
        ("FLOOR", 1.5, 1.0, 0.6, 0.4, "CIRCLE", shape),
        ("FLOOR", 1.5, 1.0, 0.4, 0.6, "circle", shape),
        ("FLOOR", 1.5, 1.0, 0.0, 0.6, "ELLIPSE", width),
        ("FLOOR", 1.5, 1.0, -0.6, 0.6, "ELLIPSE", width),
        ("FLOOR", 1.5, 1.0, f64::NAN, 0.6, "ELLIPSE", width),
        ("FLOOR", 1.5, 1.0, 0.6, f64::INFINITY, "ELLIPSE", depth),
        ("FLOOR", 1.5, 1.0, 0.6, 0.0, "ELLIPSE", depth),
        ("FLOOR", 1.5, 1.0, 0.6, -0.6, "ELLIPSE", depth),
        ("FLOOR", 1.5, 1.0, 3.0, 0.6, "ELLIPSE", width),
        ("FLOOR", 1.5, 1.0, 3.5, 0.6, "ELLIPSE", width),
        ("FLOOR", 1.5, 1.0, 0.6, 2.0, "ELLIPSE", depth),
        ("FLOOR", 1.5, 1.0, 0.6, 2.5, "ELLIPSE", depth),
        ("FLOOR", 0.1, 1.0, 0.6, 0.6, "ELLIPSE", offset),
        ("FLOOR", 2.9, 1.0, 0.6, 0.6, "ELLIPSE", offset),
        ("FLOOR", 1.5, 0.2, 0.6, 0.6, "ELLIPSE", offset),
        ("FLOOR", 1.5, 1.8, 0.6, 0.6, "ELLIPSE", offset),
        ("FLOOR", f64::NAN, 1.0, 0.6, 0.6, "ELLIPSE", offset),
        ("FLOOR", 1.5, f64::INFINITY, 0.6, 0.6, "ELLIPSE", offset),
        ("WALL", 1.5, 1.0, 0.6, 0.6, "CIRCLE", host_kind),
        ("", 1.5, 1.0, 0.6, 0.6, "CIRCLE", host_kind),
        ("BALCONY", 1.5, 1.0, 0.6, 0.6, "CIRCLE", host_kind),
    ];
    for (hk, x, y, w, d, sh, code) in cases {
        expect_refusal(
            &mut app,
            &mut session,
            &calls,
            profile_slab_input(hk, x, y, w, d, sh),
            code,
        );
    }
    // The payload must be this command's own architecture input.
    expect_refusal(
        &mut app,
        &mut session,
        &calls,
        CommandPayload::None,
        "openingslabprofile.payload",
    );
    expect_refusal(
        &mut app,
        &mut session,
        &calls,
        CommandPayload::Architecture(ArchCommand::OpeningProfile(OpeningProfileInput {
            offset: 0.5,
            width: 0.2,
            height: 0.2,
            sill: 0.1,
            shape: "CIRCLE".into(),
        })),
        "openingslabprofile.payload",
    );
}

#[test]
fn openingslabprofile_refuses_wrong_selection_foreign_documents_and_sub_elements() {
    let payload = || profile_slab_input("FLOOR", 1.5, 1.0, 0.6, 0.6, "CIRCLE");
    let (mut app, mut session, calls) = app_with_floor();

    // No selection at all.
    expect_refusal(
        &mut app,
        &mut session,
        &calls,
        payload(),
        "openingslabprofile.selection",
    );
    // More than one selected row.
    expect_selected_refusal(
        &mut app,
        &mut session,
        &calls,
        SelectionSet::from_refs([ref_of(20), ref_of(21)]),
        payload(),
        "openingslabprofile.selection",
    );
    // A selection row referencing another document.
    let mut foreign = ref_of(20);
    foreign.document = DocumentId(2);
    expect_selected_refusal(
        &mut app,
        &mut session,
        &calls,
        SelectionSet::from_refs([foreign]),
        payload(),
        "openingslabprofile.selection",
    );
    // A sub-element of the slab is not a whole-body host.
    let mut sub = ref_of(20);
    sub.sub_element = Some(SubElementId {
        source_key: "face-0".into(),
        topology_revision: Revision(0),
    });
    expect_selected_refusal(
        &mut app,
        &mut session,
        &calls,
        SelectionSet::from_refs([sub]),
        payload(),
        "openingslabprofile.selection",
    );
    // A block instance member is not the top-level body.
    let mut instance = ref_of(20);
    instance.instance = InstancePath(vec![EntityId(77)]);
    expect_selected_refusal(
        &mut app,
        &mut session,
        &calls,
        SelectionSet::from_refs([instance]),
        payload(),
        "openingslabprofile.selection",
    );
    // A missing entity is a named host refusal.
    session.selection = SelectionSet::from_refs([ref_of(999)]);
    let text = expect_refusal(
        &mut app,
        &mut session,
        &calls,
        payload(),
        "openingslabprofile.host",
    );
    assert!(text.contains("no longer exists"), "{text}");
}

#[test]
fn openingslabprofile_refuses_non_slab_and_incomplete_hosts_without_writing() {
    let payload_floor = || profile_slab_input("FLOOR", 1.5, 1.0, 0.6, 0.6, "CIRCLE");
    let payload_roof = || profile_slab_input("ROOF", 1.5, 1.0, 0.6, 0.6, "ELLIPSE");

    // A roof host cannot satisfy a FLOOR request.
    let (mut app, mut session, calls) = app_with_roof();
    let text = expect_selected_refusal(
        &mut app,
        &mut session,
        &calls,
        SelectionSet::from_refs([ref_of(20)]),
        payload_floor(),
        "openingslabprofile.host",
    );
    assert!(text.contains("not a floor"), "{text}");

    // A floor host cannot satisfy a ROOF request.
    let (mut app, mut session, calls) = app_with_floor();
    let text = expect_selected_refusal(
        &mut app,
        &mut session,
        &calls,
        SelectionSet::from_refs([ref_of(20)]),
        payload_roof(),
        "openingslabprofile.host",
    );
    assert!(text.contains("not a roof"), "{text}");

    // A body with no BIM identity.
    let (mut app, mut session, calls) = app_with_slab("floor", None);
    let text = expect_selected_refusal(
        &mut app,
        &mut session,
        &calls,
        SelectionSet::from_refs([ref_of(20)]),
        payload_floor(),
        "openingslabprofile.host",
    );
    assert!(text.contains("no BIM identity"), "{text}");

    // Missing Dimensions pset (no stored Thickness).
    let mut missing = slab_element("floor", "Floor 1");
    missing.psets.retain(|set| set.name != "Dimensions");
    let (mut app, mut session, calls) = app_with_slab("floor", Some(missing));
    let text = expect_selected_refusal(
        &mut app,
        &mut session,
        &calls,
        SelectionSet::from_refs([ref_of(20)]),
        payload_floor(),
        "openingslabprofile.host",
    );
    assert!(text.contains("Dimensions.Thickness"), "{text}");

    // Missing Dimensions.Area.
    let (mut app, mut session, calls) = app_with_slab(
        "floor",
        Some(slab_element_with("floor", "Floor 1", 0.2, None)),
    );
    let text = expect_selected_refusal(
        &mut app,
        &mut session,
        &calls,
        SelectionSet::from_refs([ref_of(20)]),
        payload_floor(),
        "openingslabprofile.host",
    );
    assert!(text.contains("Dimensions.Area"), "{text}");

    // A non-rectangular footprint: stored area differs from the extent area.
    let (mut app, mut session, calls) = app_with_slab(
        "floor",
        Some(slab_element_with("floor", "Floor 1", 0.2, Some(5.0))),
    );
    let text = expect_selected_refusal(
        &mut app,
        &mut session,
        &calls,
        SelectionSet::from_refs([ref_of(20)]),
        payload_floor(),
        "openingslabprofile.host",
    );
    assert!(text.contains("not rectangular"), "{text}");

    // Stored thickness disagrees with the body's z-span.
    let (mut app, mut session, calls) = app_with_slab(
        "floor",
        Some(slab_element_with("floor", "Floor 1", 0.3, Some(6.0))),
    );
    let text = expect_selected_refusal(
        &mut app,
        &mut session,
        &calls,
        SelectionSet::from_refs([ref_of(20)]),
        payload_floor(),
        "openingslabprofile.host",
    );
    assert!(text.contains("does not match"), "{text}");

    // Non-positive stored thickness.
    let (mut app, mut session, calls) = app_with_slab(
        "floor",
        Some(slab_element_with("floor", "Floor 1", 0.0, Some(6.0))),
    );
    let text = expect_selected_refusal(
        &mut app,
        &mut session,
        &calls,
        SelectionSet::from_refs([ref_of(20)]),
        payload_floor(),
        "openingslabprofile.host",
    );
    assert!(text.contains("host slab thickness"), "{text}");

    // A selected entity that is not a 3D body.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(20),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(20),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Line {
                start: p(0.0, 0.0, 0.0),
                end: p(3.0, 0.0, 0.0),
            },
            draw_order: 0,
        })
        .unwrap();
    builder
        .set_entity_bim(EntityId(20), slab_element("floor", "Floor 1"))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(SlabProfileModeler {
        calls: calls.clone(),
    })));
    let text = expect_selected_refusal(
        &mut app,
        &mut session,
        &calls,
        SelectionSet::from_refs([ref_of(20)]),
        payload_floor(),
        "openingslabprofile.host",
    );
    assert!(text.contains("not a 3D body"), "{text}");
}

#[test]
fn openingslabprofile_refuses_without_a_modeler_and_writes_nothing() {
    let (mut app, mut session, calls) = app_with_floor();
    app.set_solid_modeler(None);
    session.selection = SelectionSet::from_refs([ref_of(20)]);
    let before_revision = drawing(&app).revision();
    let before_entities = drawing(&app).entity_count();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::OpeningProfileSlab,
        profile_slab_input("FLOOR", 1.5, 1.0, 0.6, 0.6, "CIRCLE"),
    )
    .expect_err("no modeler");
    let text = refusal_text(error);
    assert!(
        text.contains("unsupported-runtime: solid-modeler"),
        "the stable capability marker: {text}"
    );
    assert_eq!(drawing(&app).revision(), before_revision);
    assert_eq!(drawing(&app).entity_count(), before_entities);
    assert_eq!(undo_depth(&app), 0);
    assert!(calls.lock().unwrap().is_empty());
    assert!(drawing(&app)
        .bim_elements()
        .values()
        .all(|element| element.category.as_deref() != Some("opening")));
}

struct BlockingSlabBooleanModeler {
    release: Arc<AtomicBool>,
}

impl SolidModeler for BlockingSlabBooleanModeler {
    fn registration(&self) -> Registration {
        Registration {
            type_key: "test.blocking-slab-profile-boolean".into(),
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
                brep: unit_box(),
                diagnostics: Vec::new(),
            }),
        })
    }
}

#[test]
fn openingslabprofile_refuses_while_a_solid_boolean_is_running() {
    let (mut app, mut session, calls) = app_with_floor();
    let release = Arc::new(AtomicBool::new(false));
    let slab = drawing(&app).entity(EntityId(20)).expect("slab").clone();
    let brep = match &slab.geometry {
        SemanticGeometry::Body3d(body) => body.exact_brep().cloned().expect("exact slab brep"),
        other => panic!("expected a body, got {other:?}"),
    };
    let operands = (0..2)
        .map(|_| crate::tasks::SolidBooleanOperand {
            id: slab.id,
            revision: slab.object.revision,
            brep: brep.clone(),
            snapshot: slab.clone(),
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
        CommandId::OpeningProfileSlab,
        profile_slab_input("FLOOR", 1.5, 1.0, 0.6, 0.6, "CIRCLE"),
    )
    .expect_err("boolean busy");
    let text = refusal_text(error);
    assert!(
        text.starts_with("openingslabprofile.kernel_busy:"),
        "{text}"
    );
    assert!(
        text.contains("a solid boolean is running; wait for it to settle"),
        "{text}"
    );
    assert_eq!(drawing(&app).revision(), before);
    assert_eq!(undo_depth(&app), 0);
    assert!(calls.lock().unwrap().is_empty());

    release.store(true, Ordering::SeqCst);
    app.abort_solid_boolean();
}
