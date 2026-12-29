//! `TAG` and `SYMBOL`: static annotation contracts.
//!
//! `TAG` annotates one selected top-level BIM component with a TEXT holding its
//! name (or category) and a LINE leader to its XY bounds centre; the TEXT
//! carries the `tag` BIM element. `SYMBOL` draws a circle + crosshair + an
//! optional label with the `symbol` BIM element. Every refusal leaves the
//! document rows, revision and undo stack untouched.

#![allow(unused_imports, unused_macros)]
use super::extrude_profile::with_modeler;
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{BimElement, BimEvidence, BimSource};

fn bim_element(category: Option<&str>, name: Option<&str>) -> BimElement {
    BimElement {
        category: category.map(str::to_string),
        name: name.map(str::to_string),
        source: BimSource {
            connector: "native".into(),
            document_id: None,
            id: None,
            native_id: None,
        },
        level: None,
        element_type: None,
        material: None,
        psets: Vec::new(),
        evidence: BimEvidence::Declared,
    }
}

fn line_entity(id: u128, start: Point3, end: Point3) -> DbEntity {
    ent(id, SemanticGeometry::Line { start, end }, id as i64)
}

fn tag_payload(position: Option<[f64; 2]>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Tag(TagInput { position }))
}

fn symbol_payload(origin: Point3, label: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Symbol(SymbolInput {
        origin,
        label: label.map(str::to_string),
    }))
}

/// A document with layer 0 plus the helpers the `TAG`/`SYMBOL` contracts need.
struct Harness {
    app: Application,
    session: SessionState,
}

impl Harness {
    fn new() -> Self {
        Self::with(Vec::new(), Vec::new())
    }

    fn with(entities: Vec<DbEntity>, bims: Vec<(u128, BimElement)>) -> Self {
        let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
        builder
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        for entity in entities {
            builder.insert_entity(entity).unwrap();
        }
        for (id, element) in bims {
            builder.set_entity_bim(EntityId(id), element).unwrap();
        }
        let (app, session, _) = app_from_builder(builder);
        Self { app, session }
    }

    fn drawing(&self) -> &DrawingDatabase {
        &self.app.workspace.documents[&DocumentId(1)].drawing
    }

    fn select(&mut self, entities: &[u128]) {
        self.session.selection = SelectionSet::from_refs(entities.iter().map(|id| ref_of(*id)));
    }

    fn undo_depth(&self) -> usize {
        self.app
            .history
            .get(&DocumentId(1))
            .map(|history| history.undo_depth())
            .unwrap_or(0)
    }

    fn run(&mut self, id: CommandId, payload: CommandPayload) -> CadResult<CommandOutcome> {
        execute(&mut self.app, &mut self.session, id, payload)
    }

    fn step(&mut self, id: CommandId) {
        self.run(id, CommandPayload::None).expect("history step");
    }

    fn refuse(&mut self, id: CommandId, payload: CommandPayload, marker: &str) {
        let before_revision = revision(&self.app);
        let before_rows = self.drawing().entities().count();
        let before_undo = self.undo_depth();
        let error = self.run(id, payload).expect_err("must refuse");
        let text = format!("{error:?}");
        assert!(text.contains(marker), "expected `{marker}` in {text}");
        assert_eq!(
            revision(&self.app),
            before_revision,
            "refusal writes nothing"
        );
        assert_eq!(
            self.drawing().entities().count(),
            before_rows,
            "no new rows"
        );
        assert_eq!(self.undo_depth(), before_undo, "no undo step");
    }

    fn text(&self, id: EntityId) -> (String, Point3, f64) {
        match &self.drawing().entity(id).expect("text row").geometry {
            SemanticGeometry::Text {
                text,
                position,
                height,
                ..
            } => (text.clone(), *position, *height),
            other => panic!("expected TEXT, got {other:?}"),
        }
    }

    fn line(&self, id: EntityId) -> (Point3, Point3) {
        match &self.drawing().entity(id).expect("line row").geometry {
            SemanticGeometry::Line { start, end } => (*start, *end),
            other => panic!("expected LINE, got {other:?}"),
        }
    }
}

#[test]
fn tag_places_auto_text_and_leader_on_a_bim_wall_in_one_undo() {
    let mut h = Harness::new();
    let _calls = with_modeler(&mut h.app);
    let wall_payload = CommandPayload::Architecture(ArchCommand::Wall(WallInput {
        start: p3(0.0, 0.0, 0.0),
        end: p3(2.0, 0.0, 0.0),
        thickness: 0.2,
        height: 3.0,
        name: Some("Wall A".into()),
    }));
    let wall = h.run(CommandId::Wall, wall_payload).expect("WALL");
    let wall_id = EntityId(wall.objects[0].0);
    h.select(&[wall_id.0]);
    let before = revision(&h.app);
    let undo_before = h.undo_depth();
    let outcome = h.run(CommandId::Tag, tag_payload(None)).expect("TAG");
    assert_eq!(revision(&h.app), Revision(before.0 + 1));
    assert_eq!(h.undo_depth(), undo_before + 1);
    assert_eq!(h.drawing().entities().count(), 3, "wall + TEXT + leader");
    assert_eq!(outcome.objects.len(), 2);
    let text_id = EntityId(outcome.objects[0].0);
    let leader_id = EntityId(outcome.objects[1].0);
    // The fake modeler answers the unit box [0,1]^3: anchor (0.5, 0.5), right-top
    // corner (1, 1), auto text anchor (2, 2) on the z=0 annotation plane.
    let (text, position, height) = h.text(text_id);
    assert_eq!(text, "Wall A");
    assert_eq!(position, p3(2.0, 2.0, 0.0));
    assert!((height - 2.5).abs() < 1e-12);
    assert_eq!(h.line(leader_id), (p3(2.0, 2.0, 0.0), p3(0.5, 0.5, 0.0)));
    let element = h.drawing().bim_element(text_id).expect("tag identity");
    assert_eq!(element.category.as_deref(), Some("tag"));
    assert_eq!(element.name.as_deref(), Some("Wall A"));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
    assert_eq!(element.pset_text("Identity Data", "Category"), Some("tag"));
    assert_eq!(element.pset_text("Identity Data", "Name"), Some("Wall A"));
    let tagged = wall_id.0.to_string();
    assert_eq!(
        element.pset_text("Identity Data", "TaggedEntity"),
        Some(tagged.as_str())
    );
    assert_eq!(element.pset_text("Identity Data", "Text"), Some("Wall A"));
    assert_eq!(element.pset_real("Dimensions", "TextHeight"), Some(2.5));
    assert!(h.drawing().bim_element(leader_id).is_none());
    assert_eq!(outcome.diagnostics.len(), 1);
    let created = &outcome.diagnostics[0];
    assert_eq!(created.code, "tag.created");
    assert!(created.message.contains("Wall A"));
    assert!(created.message.contains(&tagged));
    h.step(CommandId::Undo);
    assert!(h.drawing().entity(text_id).is_none());
    assert!(h.drawing().entity(leader_id).is_none());
    assert!(h.drawing().bim_element(text_id).is_none());
    assert!(h.drawing().entity(wall_id).is_some());
    assert!(h.drawing().bim_element(wall_id).is_some());
    h.step(CommandId::Redo);
    assert!(h.drawing().entity(text_id).is_some());
    assert_eq!(
        h.drawing()
            .bim_element(text_id)
            .and_then(|element| element.name.as_deref()),
        Some("Wall A")
    );
}

#[test]
fn tag_uses_an_explicit_position_and_leads_to_the_component_anchor() {
    let mut h = Harness::with(
        vec![line_entity(10, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0))],
        vec![(10, bim_element(Some("wall"), Some("Wall B")))],
    );
    h.select(&[10]);
    let payload = tag_payload(Some([10.0, 20.0]));
    let outcome = h.run(CommandId::Tag, payload).expect("TAG");
    assert_eq!(revision(&h.app), Revision(1));
    assert_eq!(h.undo_depth(), 1);
    assert_eq!(outcome.objects.len(), 2);
    let text_id = EntityId(outcome.objects[0].0);
    let leader_id = EntityId(outcome.objects[1].0);
    let (text, position, _) = h.text(text_id);
    assert_eq!(text, "Wall B");
    assert_eq!(position, p3(10.0, 20.0, 0.0));
    assert_eq!(h.line(leader_id), (p3(10.0, 20.0, 0.0), p3(2.0, 0.0, 0.0)));
    let element = h.drawing().bim_element(text_id).expect("tag identity");
    assert_eq!(
        element.pset_text("Identity Data", "TaggedEntity"),
        Some("10")
    );
}

#[test]
fn tag_falls_back_to_the_category_when_the_name_is_missing() {
    let mut h = Harness::with(
        vec![line_entity(11, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0))],
        vec![(11, bim_element(Some("wall"), None))],
    );
    h.select(&[11]);
    let outcome = h.run(CommandId::Tag, tag_payload(None)).expect("TAG");
    assert_eq!(outcome.objects.len(), 2);
    let text_id = EntityId(outcome.objects[0].0);
    let (text, position, _) = h.text(text_id);
    assert_eq!(text, "wall");
    // Bounds (0,0)-(4,0): auto anchor (5,1), component anchor (2,0).
    assert_eq!(position, p3(5.0, 1.0, 0.0));
    assert_eq!(
        h.line(EntityId(outcome.objects[1].0)),
        (p3(5.0, 1.0, 0.0), p3(2.0, 0.0, 0.0))
    );
    let element = h.drawing().bim_element(text_id).expect("tag identity");
    assert_eq!(element.name.as_deref(), Some("wall"));
    assert_eq!(element.pset_text("Identity Data", "Name"), Some("wall"));
    assert!(outcome.diagnostics[0].message.contains("wall"));
}

#[test]
fn tag_refuses_bad_selections_payloads_and_non_bim_rows_without_writing() {
    let mut h = Harness::with(
        vec![
            line_entity(10, p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
            line_entity(11, p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        ],
        vec![(11, bim_element(Some("wall"), Some("Wall C")))],
    );
    h.refuse(CommandId::Tag, tag_payload(None), "tag.selection");
    h.select(&[10, 11]);
    h.refuse(CommandId::Tag, tag_payload(None), "tag.selection");
    h.select(&[10]);
    h.refuse(CommandId::Tag, tag_payload(None), "tag.not_bim");
    h.session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(11),
        instance: InstancePath(vec![EntityId(10)]),
        sub_element: None,
    }]);
    h.refuse(CommandId::Tag, tag_payload(None), "tag.selection");
    h.session.selection = SelectionSet::from_refs([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(11),
        instance: InstancePath::default(),
        sub_element: Some(cad_domain::SubElementId {
            source_key: "brep:face:0/0".into(),
            topology_revision: Revision(0),
        }),
    }]);
    h.refuse(CommandId::Tag, tag_payload(None), "tag.selection");
    h.select(&[11]);
    let payload = CommandPayload::None;
    h.refuse(CommandId::Tag, payload, "tag.payload");
}

#[test]
fn tag_refuses_missing_identity_missing_bounds_and_bad_positions() {
    let mut h = Harness::with(
        vec![
            line_entity(12, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
            ent(
                13,
                SemanticGeometry::Opaque {
                    type_key: "ACAD_PROXY_ENTITY".into(),
                    version: 1,
                    payload: vec![1, 2, 3],
                },
                13,
            ),
            line_entity(14, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
        ],
        vec![
            (12, bim_element(None, None)),
            (13, bim_element(Some("wall"), Some("Wall D"))),
            (14, bim_element(Some("wall"), Some("Wall E"))),
        ],
    );
    h.select(&[12]);
    h.refuse(CommandId::Tag, tag_payload(None), "tag.no_identity");
    h.select(&[13]);
    h.refuse(CommandId::Tag, tag_payload(None), "tag.bounds");
    h.select(&[14]);
    for position in [[f64::NAN, 0.0], [f64::INFINITY, 0.0], [1.0e7, 0.0]] {
        let payload = tag_payload(Some(position));
        h.refuse(CommandId::Tag, payload, "tag.position");
    }
}

#[test]
fn tag_omits_a_zero_length_leader_and_reports_it() {
    let mut h = Harness::with(
        vec![line_entity(15, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0))],
        vec![(15, bim_element(Some("wall"), Some("Wall F")))],
    );
    h.select(&[15]);
    let payload = tag_payload(Some([2.0, 0.0]));
    let outcome = h.run(CommandId::Tag, payload).expect("TAG");
    assert_eq!(outcome.objects.len(), 1, "only the TEXT; no leader");
    assert_eq!(h.drawing().entities().count(), 2, "component + TEXT");
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "tag.created");
    assert_eq!(outcome.diagnostics[1].code, "tag.leader_omitted");
    let (text, position, _) = h.text(EntityId(outcome.objects[0].0));
    assert_eq!(text, "Wall F");
    assert_eq!(position, p3(2.0, 0.0, 0.0));
}

#[test]
fn symbol_draws_circle_crosshair_and_label_with_bim_identity_in_one_undo() {
    let mut h = Harness::new();
    let before = revision(&h.app);
    let payload = symbol_payload(p3(1.0, 2.0, 0.0), Some("门符号"));
    let outcome = h.run(CommandId::Symbol, payload).expect("SYMBOL");
    assert_eq!(revision(&h.app), Revision(before.0 + 1));
    assert_eq!(h.undo_depth(), 1);
    assert_eq!(h.drawing().entities().count(), 4);
    assert_eq!(outcome.objects.len(), 4);
    let circle_id = EntityId(outcome.objects[0].0);
    let horizontal_id = EntityId(outcome.objects[1].0);
    let vertical_id = EntityId(outcome.objects[2].0);
    let text_id = EntityId(outcome.objects[3].0);
    match &h.drawing().entity(circle_id).unwrap().geometry {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            assert_eq!(*center, p3(1.0, 2.0, 0.0));
            assert_eq!(*normal, p3(0.0, 0.0, 1.0));
            assert!((*radius - 2.0).abs() < 1e-12);
        }
        other => panic!("expected CIRCLE, got {other:?}"),
    }
    assert_eq!(
        h.line(horizontal_id),
        (p3(-1.0, 2.0, 0.0), p3(3.0, 2.0, 0.0))
    );
    assert_eq!(h.line(vertical_id), (p3(1.0, 0.0, 0.0), p3(1.0, 4.0, 0.0)));
    let (text, position, height) = h.text(text_id);
    assert_eq!(text, "门符号");
    assert_eq!(position, p3(1.0, -1.0, 0.0));
    assert!((height - 2.5).abs() < 1e-12);
    let element = h.drawing().bim_element(circle_id).expect("symbol identity");
    assert_eq!(element.category.as_deref(), Some("symbol"));
    assert_eq!(element.name.as_deref(), Some("门符号"));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
    assert_eq!(
        element.pset_text("Identity Data", "Category"),
        Some("symbol")
    );
    assert_eq!(element.pset_text("Identity Data", "Name"), Some("门符号"));
    assert_eq!(element.pset_text("Identity Data", "Text"), Some("门符号"));
    assert_eq!(element.pset_real("Dimensions", "Radius"), Some(2.0));
    assert!(h.drawing().bim_element(horizontal_id).is_none());
    assert!(h.drawing().bim_element(vertical_id).is_none());
    assert!(h.drawing().bim_element(text_id).is_none());
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "symbol.created");
    assert!(outcome.diagnostics[0].message.contains("门符号"));
    h.step(CommandId::Undo);
    assert_eq!(h.drawing().entities().count(), 0);
    assert!(h.drawing().bim_element(circle_id).is_none());
    h.step(CommandId::Redo);
    assert_eq!(h.drawing().entities().count(), 4);
    assert_eq!(
        h.drawing()
            .bim_element(circle_id)
            .and_then(|element| element.name.as_deref()),
        Some("门符号")
    );
}

#[test]
fn symbol_without_a_label_has_three_rows_and_a_plain_name() {
    let mut h = Harness::new();
    let payload = symbol_payload(p3(3.0, 4.0, 0.0), None);
    let outcome = h.run(CommandId::Symbol, payload).expect("SYMBOL");
    assert_eq!(outcome.objects.len(), 3);
    assert_eq!(h.drawing().entities().count(), 3);
    assert!(h
        .drawing()
        .entities()
        .all(|entity| !matches!(entity.geometry, SemanticGeometry::Text { .. })));
    let circle_id = EntityId(outcome.objects[0].0);
    let element = h.drawing().bim_element(circle_id).expect("symbol identity");
    assert_eq!(element.name.as_deref(), Some("Symbol"));
    assert_eq!(element.pset_text("Identity Data", "Name"), Some("Symbol"));
    assert_eq!(element.pset_text("Identity Data", "Text"), None);
    assert_eq!(element.pset_real("Dimensions", "Radius"), Some(2.0));
    assert_eq!(outcome.diagnostics[0].code, "symbol.created");
    // A whitespace-only label is treated as absent too.
    let payload = symbol_payload(p3(5.0, 6.0, 0.0), Some("   "));
    let blank = h.run(CommandId::Symbol, payload).expect("SYMBOL");
    assert_eq!(blank.objects.len(), 3);
    assert_eq!(h.drawing().entities().count(), 6);
    let blank_element = h
        .drawing()
        .bim_element(EntityId(blank.objects[0].0))
        .expect("blank symbol identity");
    assert_eq!(blank_element.name.as_deref(), Some("Symbol"));
    assert_eq!(blank_element.pset_text("Identity Data", "Text"), None);
}

#[test]
fn symbol_refuses_invalid_origins_labels_and_payloads_without_writing() {
    let mut h = Harness::new();
    for origin in [
        p3(f64::NAN, 0.0, 0.0),
        p3(0.0, f64::INFINITY, 0.0),
        p3(0.0, 0.0, 1.0),
    ] {
        let payload = symbol_payload(origin, None);
        h.refuse(CommandId::Symbol, payload, "symbol.origin");
    }
    let long_label = "x".repeat(crate::MAX_TOOL_TEXT_CHARS + 1);
    for label in [long_label.as_str(), "two\nlines"] {
        let payload = symbol_payload(p3(0.0, 0.0, 0.0), Some(label));
        h.refuse(CommandId::Symbol, payload, "symbol.label");
    }
    let payload = CommandPayload::None;
    h.refuse(CommandId::Symbol, payload, "symbol.payload");
}
