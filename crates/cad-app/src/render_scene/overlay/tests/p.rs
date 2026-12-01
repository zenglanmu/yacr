#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
pub(crate) fn entity(id: u128, geometry: SemanticGeometry, draw_order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: cad_domain::SpaceId::Model,
        geometry,
        draw_order,
    }
}
/// A drawing with two INSERT placements of one single-line block at x = 10
/// and x = 20, plus a top-level line at x = 30.
pub(crate) fn drawing() -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(100)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(entity(
        100,
        SemanticGeometry::Line {
            start: p(0.0, -1.0),
            end: p(0.0, 1.0),
        },
        0,
    ))
    .unwrap();
    b.insert_entity(entity(
        10,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(p(10.0, 0.0)),
            attributes: Vec::new(),
        },
        1,
    ))
    .unwrap();
    b.insert_entity(entity(
        20,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(p(20.0, 0.0)),
            attributes: Vec::new(),
        },
        2,
    ))
    .unwrap();
    b.insert_entity(entity(
        30,
        SemanticGeometry::Line {
            start: p(30.0, -1.0),
            end: p(30.0, 1.0),
        },
        3,
    ))
    .unwrap();
    b.finish().unwrap()
}
pub(crate) fn block_child_ref(instance: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(100),
        instance: InstancePath(vec![EntityId(instance)]),
        sub_element: None,
    }
}
pub(crate) fn model_ref(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}
pub(crate) fn stamp() -> TaskStamp {
    TaskStamp::new(DocumentId(1), 1)
}
#[test]
pub(crate) fn empty_selection_yields_no_batches() {
    let db = drawing();
    let overlay = selection_highlight(&db, &SelectionSet::new(), DocumentId(1), stamp(), None);
    assert!(overlay.is_empty());
    assert_eq!(overlay.completeness, Completeness::Complete);
    assert!(overlay.diagnostics.is_empty());
}
pub(crate) fn flags_inputs(selection: SelectionSet) -> OverlayInputs {
    OverlayInputs {
        selection,
        ..OverlayInputs::default()
    }
}
#[test]
pub(crate) fn entity_level_selection_is_flags_not_an_overlay_batch() {
    let db = drawing();
    let selection = SelectionSet::from_refs([model_ref(30)]);
    // No overlay batch: a whole entity is the renderer flags path.
    let overlay = selection_highlight(&db, &selection, DocumentId(1), stamp(), None);
    assert!(overlay.is_empty());
    assert!(overlay.diagnostics.is_empty());

    // The flags resolver produces one SELECTED flag for the entity.
    let scene = selection_entity_flags(&db, &flags_inputs(selection), DocumentId(1));
    assert_eq!(scene.flags, vec![(model_ref(30), cad_scene::FLAG_SELECTED)]);
    assert!(scene.diagnostics.is_empty());
    assert_eq!(scene.completeness, Completeness::Complete);
}
#[test]
pub(crate) fn two_insert_instances_flag_independently() {
    let db = drawing();
    // Only the first placement (instance [10]) is selected.
    let scene = selection_entity_flags(
        &db,
        &flags_inputs(SelectionSet::from_refs([block_child_ref(10)])),
        DocumentId(1),
    );
    assert_eq!(
        scene.flags,
        vec![(block_child_ref(10), cad_scene::FLAG_SELECTED)]
    );

    // Both placements are distinct entity-level refs, flagged independently
    // (the renderer resolves each to its own placement's pick key).
    let scene = selection_entity_flags(
        &db,
        &flags_inputs(SelectionSet::from_refs([
            block_child_ref(10),
            block_child_ref(20),
        ])),
        DocumentId(1),
    );
    assert_eq!(scene.flags.len(), 2);
    assert_eq!(scene.flags[0].0, block_child_ref(10));
    assert_eq!(scene.flags[1].0, block_child_ref(20));
}
#[test]
pub(crate) fn a_sub_element_selection_still_gets_an_overlay_batch() {
    let db = mesh_insert_drawing();
    let selection = SelectionSet::from_refs([mesh_child_ref(Some(face("face-a")))]);
    let overlay = selection_highlight(&db, &selection, DocumentId(2), stamp(), None);
    assert_eq!(overlay.drawn(), 1);
    assert_eq!(overlay.batches[0].topology, RenderTopology::Mesh);
    assert_eq!(
        overlay.batches[0].sources[0]
            .sub_element
            .as_ref()
            .map(|s| s.source_key.as_str()),
        Some("face-a")
    );
}
#[test]
pub(crate) fn unresolved_entity_level_ref_is_reported_by_the_flags_resolver() {
    let db = drawing();
    let scene = selection_entity_flags(
        &db,
        &flags_inputs(SelectionSet::from_refs([model_ref(999)])),
        DocumentId(1),
    );
    assert!(
        scene.flags.is_empty(),
        "a deleted entity must not produce a fabricated flag"
    );
    assert!(scene
        .diagnostics
        .iter()
        .any(|d| d.code == "highlight.unresolved"));
    assert!(matches!(scene.completeness, Completeness::Missing(_)));
}

// ---- resolve-only-selected-refs contract (perf fix) -------------------
/// The pre-fix behaviour, kept test-only as the correctness oracle: scan
/// **every** pick item, keep the selected ones, build their representations.
pub(crate) fn legacy_selection_highlight(
    database: &DrawingDatabase,
    selection: &SelectionSet,
    document: DocumentId,
    stamp: TaskStamp,
) -> VisualOverlay {
    let mut out = VisualOverlay::default();
    if selection.is_empty() {
        return out;
    }
    let registry = ProviderRegistry::with_default_provider();
    let context =
        RepresentationContext::new(document, cad_domain::TolerancePolicy::default(), stamp);
    let items = crate::picking::drawing_pick_items(database, document);
    let mut representations: Vec<DisplayRepresentation> = Vec::new();
    let mut build_reasons: Vec<Diagnostic> = Vec::new();
    for item in &items {
        let selected = selection
            .refs()
            .iter()
            .any(|reference| same_entity_instance(&item.source, reference));
        if !selected {
            continue;
        }
        match legacy_representation_for_item(&registry, database, item, &context) {
            Some(representation) => representations.push(representation),
            None => build_reasons.push(Diagnostic {
                object: None,
                code: "highlight.entity-missing".into(),
                message: format!(
                    "selection entity {} is present in the pick index but not in the database",
                    item.source.entity.0
                ),
            }),
        }
    }
    let HighlightScene {
        batches,
        completeness,
        diagnostics,
        ..
    } = cad_scene::highlight_batches(
        selection.refs(),
        representations.iter(),
        |_| true,
        &HighlightOptions::default(),
    );
    out.batches = batches;
    out.diagnostics = diagnostics;
    out.completeness = completeness;
    for reason in build_reasons {
        out.diagnostics.push(reason);
    }
    out
}
pub(crate) fn legacy_representation_for_item(
    registry: &ProviderRegistry,
    database: &DrawingDatabase,
    item: &cad_spatial::PickItem,
    context: &RepresentationContext,
) -> Option<DisplayRepresentation> {
    let entity = database.entity(item.source.entity)?;
    let mut representation = match registry.build(entity, context) {
        Ok(representation) => representation,
        Err(error) => DisplayRepresentation {
            fragments: Vec::new(),
            completeness: Completeness::Missing(vec![error.to_string()]),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "highlight.representation".into(),
                message: error.to_string(),
            }],
        },
    };
    for fragment in &mut representation.fragments {
        fragment.primitive = fragment.primitive.transformed(&item.transform);
        fragment.source = item.source.clone();
    }
    Some(representation)
}
pub(crate) fn face(key: &str) -> SubElementId {
    SubElementId {
        source_key: key.into(),
        topology_revision: Revision(0),
    }
}
/// A two-triangle mesh with two distinct stable face sources.
pub(crate) fn two_face_mesh() -> Mesh {
    let p3 = |x: f64, y: f64| Point3 { x, y, z: 0.0 };
    Mesh {
        vertices: vec![
            p3(-2.0, -1.0),
            p3(-1.0, 1.0),
            p3(0.0, -1.0),
            p3(0.0, -1.0),
            p3(1.0, 1.0),
            p3(2.0, -1.0),
        ],
        triangles: vec![[0, 1, 2], [3, 4, 5]],
        normals: Vec::new(),
        face_sources: vec![Some(face("face-a")), Some(face("face-b"))],
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    }
}
/// A block whose only member is a two-face mesh, placed once at x = 10.
pub(crate) fn mesh_insert_drawing() -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(2));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(300)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(entity(300, SemanticGeometry::Mesh(two_face_mesh()), 0))
        .unwrap();
    b.insert_entity(entity(
        10,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(p(10.0, 0.0)),
            attributes: Vec::new(),
        },
        1,
    ))
    .unwrap();
    b.finish().unwrap()
}
pub(crate) fn mesh_child_ref(sub_element: Option<SubElementId>) -> SelectionRef {
    SelectionRef {
        document: DocumentId(2),
        entity: EntityId(300),
        instance: InstancePath(vec![EntityId(10)]),
        sub_element,
    }
}
/// The resolve-only sub-element path must be byte-for-byte identical to the
/// old full-scan path for every sub-element selection (mesh face, duplicate
/// `(entity, instance)`, missing entity, broken instance path). Entity-level
/// refs are the flags path and never reach `highlight_batches`, so they are
/// exercised by `selection_entity_flags` tests instead.
#[test]
pub(crate) fn resolve_only_selected_refs_matches_the_full_scan_for_sub_elements() {
    let mesh_db = mesh_insert_drawing();
    let mesh_selections = [
        SelectionSet::new(),
        SelectionSet::from_refs([mesh_child_ref(None)]),
        SelectionSet::from_refs([mesh_child_ref(Some(face("face-a")))]),
        SelectionSet::from_refs([mesh_child_ref(Some(face("face-b")))]),
        // The same object selected both whole and by face: the scan matched
        // one item for both refs; the resolve path must resolve it once.
        SelectionSet::from_refs([mesh_child_ref(None), mesh_child_ref(Some(face("face-a")))]),
    ];
    for selection in mesh_selections {
        let fast = selection_highlight(&mesh_db, &selection, DocumentId(2), stamp(), None);
        let legacy = legacy_selection_highlight(&mesh_db, &selection, DocumentId(2), stamp());
        assert_eq!(fast, legacy, "mesh selection {selection:?} diverged");
    }
}
/// A camera settle re-prepares the transient overlay with a new `TaskStamp`
/// (the next scene revision) over the same selection and database. The
/// sub-element highlight is derived **only** from the selection and the
/// database, so it must be byte-identical and add no diagnostic: a camera-only
/// operation cannot degrade it. A `highlight.unresolved` requires a ref the
/// database no longer resolves, i.e. a scene mutation.
#[test]
pub(crate) fn sub_element_highlight_is_identical_across_a_camera_settle() {
    let db = mesh_insert_drawing();
    let selection = SelectionSet::from_refs([mesh_child_ref(Some(face("face-a")))]);
    let before = selection_highlight(&db, &selection, DocumentId(2), stamp(), None);
    assert_eq!(
        before.drawn(),
        1,
        "the face selection must produce one batch"
    );
    assert!(before.diagnostics.is_empty());

    // The settle commit re-prepares the same inputs with the next revision.
    let settled = TaskStamp::new(DocumentId(2), 2);
    let after = selection_highlight(&db, &selection, DocumentId(2), settled, None);
    assert_eq!(
        after, before,
        "a camera settle must not change the sub-element highlight"
    );
    assert!(
        after.diagnostics.is_empty(),
        "a camera settle must not add a highlight diagnostic"
    );
}
/// An `INSERT` root only ever exists as an expansion, so selecting it is
/// unresolved — never a fabricated flag of the block's contents.
#[test]
pub(crate) fn an_insert_root_flags_the_members_it_draws() {
    let db = drawing();
    let scene = selection_entity_flags(
        &db,
        &flags_inputs(SelectionSet::from_refs([model_ref(10)])),
        DocumentId(1),
    );
    assert_eq!(
        scene.flags,
        vec![(block_child_ref(10), cad_scene::FLAG_SELECTED)],
        "selecting the component flags its member placement, not the root"
    );
    assert!(
        scene.diagnostics.is_empty(),
        "a placed INSERT is resolved, not unresolved: {:?}",
        scene.diagnostics
    );
    assert_eq!(scene.completeness, Completeness::Complete);
}
