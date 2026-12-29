//! `MATERIALTAG` and `COLORFILLLEGEND`: static material tags and room
//! color-fill legends. `MATERIALTAG` resolves the tagged BIM element's material
//! name from its Material definition (or a `Material` text property) and writes
//! a TEXT plus leader with a `material_tag` BIM element; `COLORFILLLEGEND`
//! writes one static room legend (swatch Mesh + name/area TEXT rows) with one
//! `color_fill_legend` BIM element. Refusals write nothing and the legend needs
//! no solid modeler.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{
    BimDefinition, BimDefinitions, BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource,
    BimValue,
};

const PALETTE_FIRST: [u8; 3] = [255, 99, 71];
const PALETTE_SECOND: [u8; 3] = [60, 179, 113];
const MATERIAL_REF: &str = "material:ifc:doc-1:M1";

fn source(connector: &str, document_id: Option<&str>, id: Option<&str>) -> BimSource {
    BimSource {
        connector: connector.into(),
        document_id: document_id.map(str::to_string),
        id: id.map(str::to_string),
        native_id: None,
    }
}

fn bim_element(category: Option<&str>, name: Option<&str>, material: Option<&str>) -> BimElement {
    BimElement {
        category: category.map(str::to_string),
        name: name.map(str::to_string),
        source: source("native", None, None),
        level: None,
        element_type: None,
        material: material.map(str::to_string),
        psets: Vec::new(),
        evidence: BimEvidence::Declared,
    }
}

fn text_property(name: &str, value: &str) -> BimProperty {
    BimProperty {
        name: name.into(),
        value: BimValue::Text(value.into()),
    }
}

fn real_area_pset(area: f64) -> BimPropertySet {
    BimPropertySet {
        name: "Room Data".into(),
        properties: vec![BimProperty {
            name: "Area".into(),
            value: BimValue::Real {
                value: area,
                ifc_type: None,
                unit: None,
            },
        }],
    }
}

fn line_entity(id: u128, start: Point3, end: Point3) -> DbEntity {
    ent(id, SemanticGeometry::Line { start, end }, id as i64)
}

fn tag_payload(position: Option<[f64; 2]>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::MaterialTag(TagInput { position }))
}

fn legend(origin: Point3, title: Option<&str>) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ColorFillLegend(ColorFillLegendInput {
        origin,
        title: title.map(str::to_string),
    }))
}

/// Layer 0 plus the `app_from_builder` document and command helpers.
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
        let mut definitions = BimDefinitions::new();
        definitions
            .insert(BimDefinition::Material {
                id: MATERIAL_REF.into(),
                name: "Concrete".into(),
                source: source("ifc", Some("doc-1"), Some("material-1")),
                evidence: BimEvidence::Declared,
            })
            .expect("material definition");
        builder.set_bim_definitions(definitions).unwrap();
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
        let before_bims = self.drawing().bim_elements().len();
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
        assert_eq!(self.drawing().bim_elements().len(), before_bims);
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

    fn mesh(&self, id: EntityId) -> &cad_domain::Mesh {
        match &self.drawing().entity(id).expect("mesh row").geometry {
            SemanticGeometry::Mesh(mesh) => mesh,
            other => panic!("expected Mesh, got {other:?}"),
        }
    }
}

#[test]
fn materialtag_tags_a_bim_component_with_its_material_in_one_undo() {
    let mut h = Harness::with(
        vec![line_entity(20, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0))],
        vec![(
            20,
            bim_element(Some("wall"), Some("Wall M"), Some(MATERIAL_REF)),
        )],
    );
    h.select(&[20]);
    let (before, undo_before) = (revision(&h.app), h.undo_depth());
    let outcome = h
        .run(CommandId::MaterialTag, tag_payload(None))
        .expect("MATERIALTAG");
    assert_eq!(revision(&h.app), Revision(before.0 + 1));
    assert_eq!(h.undo_depth(), undo_before + 1);
    assert_eq!(
        h.drawing().entities().count(),
        3,
        "component + TEXT + leader"
    );
    assert_eq!(outcome.objects.len(), 2);
    let (text_id, leader_id) = (
        EntityId(outcome.objects[0].0),
        EntityId(outcome.objects[1].0),
    );
    let (text, position, height) = h.text(text_id);
    assert_eq!(text, "Concrete");
    assert_eq!(position, p3(5.0, 1.0, 0.0));
    assert!((height - 2.5).abs() < 1e-12);
    assert_eq!(h.line(leader_id), (p3(5.0, 1.0, 0.0), p3(2.0, 0.0, 0.0)));
    let element = h
        .drawing()
        .bim_element(text_id)
        .expect("material tag identity");
    assert_eq!(element.category.as_deref(), Some("material_tag"));
    assert_eq!(element.name.as_deref(), Some("Concrete"));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
    assert_eq!(
        element.pset_text("Identity Data", "Category"),
        Some("material_tag")
    );
    assert_eq!(element.pset_text("Identity Data", "Name"), Some("Concrete"));
    assert_eq!(
        element.pset_text("Identity Data", "TaggedEntity"),
        Some("20")
    );
    assert_eq!(element.pset_text("Identity Data", "Text"), Some("Concrete"));
    assert_eq!(
        element.pset_text("Identity Data", "Material"),
        Some("Concrete")
    );
    assert_eq!(element.pset_real("Dimensions", "TextHeight"), Some(2.5));
    assert!(h.drawing().bim_element(leader_id).is_none());
    assert_eq!(outcome.diagnostics.len(), 1);
    let created = &outcome.diagnostics[0];
    assert_eq!(created.code, "materialtag.created");
    assert!(created.message.contains("Concrete") && created.message.contains("20"));
    h.step(CommandId::Undo);
    assert!(h.drawing().entity(text_id).is_none());
    assert!(h.drawing().entity(leader_id).is_none());
    assert!(h.drawing().bim_element(text_id).is_none());
    assert!(h.drawing().entity(EntityId(20)).is_some());
    assert!(h.drawing().bim_element(EntityId(20)).is_some());
    h.step(CommandId::Redo);
    assert!(h.drawing().entity(text_id).is_some());
    let redo = h.drawing().bim_element(text_id).expect("redone tag");
    assert_eq!(redo.name.as_deref(), Some("Concrete"));
}

#[test]
fn materialtag_uses_explicit_positions_material_fallbacks_and_omits_degenerate_leaders() {
    let mut declared = bim_element(Some("wall"), Some("Wall P"), Some(MATERIAL_REF));
    declared.psets = vec![BimPropertySet {
        name: "Info".into(),
        properties: vec![text_property("Material", "Timber")],
    }];
    let mut fallback = bim_element(Some("wall"), Some("Wall T"), None);
    fallback.psets = vec![BimPropertySet {
        name: "Info".into(),
        properties: vec![text_property("Material", "Timber")],
    }];
    let mut h = Harness::with(
        vec![
            line_entity(21, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
            line_entity(22, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
            line_entity(23, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
        ],
        vec![
            (21, declared),
            (22, fallback),
            (
                23,
                bim_element(Some("wall"), Some("Wall G"), Some(MATERIAL_REF)),
            ),
        ],
    );
    h.select(&[21]);
    let outcome = h
        .run(CommandId::MaterialTag, tag_payload(Some([10.0, 20.0])))
        .expect("explicit position");
    assert_eq!(revision(&h.app), Revision(1));
    assert_eq!(h.undo_depth(), 1);
    assert_eq!(outcome.objects.len(), 2);
    let text_id = EntityId(outcome.objects[0].0);
    let (text, position, _) = h.text(text_id);
    assert_eq!(text, "Concrete", "declared material wins over the property");
    assert_eq!(position, p3(10.0, 20.0, 0.0));
    assert_eq!(
        h.line(EntityId(outcome.objects[1].0)),
        (p3(10.0, 20.0, 0.0), p3(2.0, 0.0, 0.0))
    );
    let element = h.drawing().bim_element(text_id).expect("tag identity");
    assert_eq!(
        element.pset_text("Identity Data", "TaggedEntity"),
        Some("21")
    );
    assert_eq!(
        element.pset_text("Identity Data", "Material"),
        Some("Concrete")
    );

    h.select(&[22]);
    let outcome = h
        .run(CommandId::MaterialTag, tag_payload(None))
        .expect("pset fallback");
    let text_id = EntityId(outcome.objects[0].0);
    let (text, position, _) = h.text(text_id);
    assert_eq!(text, "Timber");
    assert_eq!(position, p3(5.0, 1.0, 0.0));
    assert_eq!(
        h.line(EntityId(outcome.objects[1].0)),
        (p3(5.0, 1.0, 0.0), p3(2.0, 0.0, 0.0))
    );
    let element = h.drawing().bim_element(text_id).expect("fallback identity");
    assert_eq!(element.name.as_deref(), Some("Timber"));
    assert_eq!(element.pset_text("Identity Data", "Text"), Some("Timber"));
    assert_eq!(
        element.pset_text("Identity Data", "Material"),
        Some("Timber")
    );
    assert_eq!(
        element.pset_text("Identity Data", "TaggedEntity"),
        Some("22")
    );
    assert!(outcome.diagnostics[0].message.contains("Timber"));

    h.select(&[23]);
    let outcome = h
        .run(CommandId::MaterialTag, tag_payload(Some([2.0, 0.0])))
        .expect("coincident placement");
    assert_eq!(outcome.objects.len(), 1, "only the TEXT; no leader");
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "materialtag.created");
    assert_eq!(outcome.diagnostics[1].code, "materialtag.leader_omitted");
    let (text, position, _) = h.text(EntityId(outcome.objects[0].0));
    assert_eq!(text, "Concrete");
    assert_eq!(position, p3(2.0, 0.0, 0.0));
}

#[test]
fn materialtag_refuses_bad_inputs_without_writing() {
    let mut h = Harness::with(
        vec![
            line_entity(30, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
            line_entity(31, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
            line_entity(32, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
            ent(
                33,
                SemanticGeometry::Opaque {
                    type_key: "ACAD_PROXY_ENTITY".into(),
                    version: 1,
                    payload: vec![1, 2, 3],
                },
                33,
            ),
        ],
        vec![
            (
                30,
                bim_element(Some("wall"), Some("Wall S"), Some(MATERIAL_REF)),
            ),
            (32, bim_element(Some("wall"), Some("Wall N"), None)),
            (
                33,
                bim_element(Some("wall"), Some("Wall B"), Some(MATERIAL_REF)),
            ),
        ],
    );
    let cases = [
        (vec![], tag_payload(None), "materialtag.selection"),
        (vec![30, 31], tag_payload(None), "materialtag.selection"),
        (vec![31], tag_payload(None), "materialtag.not_bim"),
        (vec![32], tag_payload(None), "materialtag.no_material"),
        (vec![33], tag_payload(None), "materialtag.bounds"),
        (
            vec![30],
            tag_payload(Some([f64::NAN, 0.0])),
            "materialtag.position",
        ),
        (vec![30], CommandPayload::None, "materialtag.payload"),
    ];
    for (selection, payload, marker) in cases {
        h.select(&selection);
        h.refuse(CommandId::MaterialTag, payload, marker);
    }
}

#[test]
fn colorfilllegend_lists_rooms_with_swatches_texts_and_one_bim_element() {
    let entities = vec![
        line_entity(101, p3(0.0, 0.0, 0.0), p3(4.0, 0.0, 0.0)),
        line_entity(102, p3(4.0, 0.0, 0.0), p3(4.0, 3.0, 0.0)),
        line_entity(103, p3(4.0, 3.0, 0.0), p3(0.0, 3.0, 0.0)),
        line_entity(104, p3(0.0, 3.0, 0.0), p3(0.0, 0.0, 0.0)),
        line_entity(111, p3(0.0, 0.0, 0.0), p3(2.0, 0.0, 0.0)),
        line_entity(112, p3(2.0, 0.0, 0.0), p3(2.0, 5.0, 0.0)),
        line_entity(113, p3(2.0, 5.0, 0.0), p3(0.0, 5.0, 0.0)),
        line_entity(114, p3(0.0, 5.0, 0.0), p3(0.0, 0.0, 0.0)),
        line_entity(120, p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
    ];
    let mut h = Harness::with(
        entities,
        vec![(120, bim_element(Some("room"), Some("No Area"), None))],
    );
    let room = |name: &str| {
        CommandPayload::Architecture(ArchCommand::Room(RoomInput { name: name.into() }))
    };
    h.select(&[101, 102, 103, 104]);
    h.run(CommandId::Room, room("Office")).expect("ROOM Office");
    h.select(&[111, 112, 113, 114]);
    h.run(CommandId::Room, room("Lobby")).expect("ROOM Lobby");
    let (before, undo_before) = (revision(&h.app), h.undo_depth());
    let rows_before = h.drawing().entities().count();
    assert_eq!(
        rows_before, 13,
        "8 lines + 1 skipped row + 2 rooms x 2 rows"
    );
    let outcome = h
        .run(
            CommandId::ColorFillLegend,
            legend(p3(20.0, 10.0, 0.0), Some("Room Legend")),
        )
        .expect("COLORFILLLEGEND");
    assert_eq!(revision(&h.app), Revision(before.0 + 1));
    assert_eq!(h.undo_depth(), undo_before + 1);
    assert_eq!(h.drawing().entities().count(), rows_before + 7);
    assert_eq!(outcome.objects.len(), 7, "title + 2 rows x 3 rows");
    let ids: Vec<EntityId> = outcome.objects.iter().map(|id| EntityId(id.0)).collect();
    let (title, title_pos, title_height) = h.text(ids[0]);
    assert_eq!(title, "Room Legend");
    assert_eq!(title_pos, p3(20.0, 10.5, 0.0));
    assert!((title_height - 0.8).abs() < 1e-12);
    let mesh0 = h.mesh(ids[1]);
    assert_eq!(
        mesh0.vertices,
        vec![
            p3(20.0, 10.0, 0.0),
            p3(20.9, 10.0, 0.0),
            p3(20.9, 9.1, 0.0),
            p3(20.0, 9.1, 0.0),
        ]
    );
    assert_eq!(mesh0.triangles, vec![[0, 1, 2], [0, 2, 3]]);
    assert_eq!(mesh0.colors, vec![PALETTE_FIRST; 4]);
    assert!(mesh0.normals.is_empty() && mesh0.face_sources.is_empty());
    assert!(mesh0.uvs.is_empty() && mesh0.texture.is_none() && mesh0.pbr.is_none());
    let mesh1 = h.mesh(ids[4]);
    assert_eq!(mesh1.colors, vec![PALETTE_SECOND; 4]);
    assert_eq!(mesh1.vertices[0], p3(20.0, 8.5, 0.0));
    let (name0, name0_pos, name0_height) = h.text(ids[2]);
    assert_eq!(name0, "Lobby");
    assert_eq!(name0_pos, p3(21.2, 9.25, 0.0));
    assert!((name0_height - 0.6).abs() < 1e-12);
    let (area0, area0_pos, _) = h.text(ids[3]);
    assert_eq!(area0, "10.00");
    assert_eq!(area0_pos, p3(25.0, 9.25, 0.0));
    assert_eq!(h.text(ids[5]).0, "Office");
    assert_eq!(h.text(ids[6]).0, "12.00");
    for swatch in [ids[1], ids[4]] {
        let entity = h.drawing().entity(swatch).expect("mesh row");
        assert_eq!(entity.object.type_key, crate::app_drawing::MESH_TYPE_KEY);
    }
    let element = h.drawing().bim_element(ids[0]).expect("legend identity");
    assert_eq!(element.category.as_deref(), Some("color_fill_legend"));
    assert_eq!(element.name.as_deref(), Some("Room Legend"));
    assert_eq!(element.source.connector, "native");
    assert_eq!(element.evidence, BimEvidence::Declared);
    assert_eq!(
        element.pset_text("Identity Data", "Category"),
        Some("color_fill_legend")
    );
    assert_eq!(
        element.pset_text("Identity Data", "Name"),
        Some("Room Legend")
    );
    assert_eq!(
        element.pset_value("Dimensions", "RowCount"),
        Some(&BimValue::Integer(2))
    );
    assert_eq!(element.pset_real("Dimensions", "TotalArea"), Some(22.0));
    for other in &ids[1..] {
        assert!(h.drawing().bim_element(*other).is_none());
    }
    assert_eq!(outcome.diagnostics.len(), 1);
    let created = &outcome.diagnostics[0];
    assert_eq!(created.code, "colorfilllegend.created");
    assert_eq!(created.object, outcome.objects.first().copied());
    assert!(created.message.contains("2 row(s)"));
    assert!(created.message.contains("22"));
    assert!(created.message.contains("1 room(s) skipped"));
    h.step(CommandId::Undo);
    assert_eq!(h.drawing().entities().count(), rows_before);
    for id in &ids {
        assert!(h.drawing().entity(*id).is_none());
        assert!(h.drawing().bim_element(*id).is_none());
    }
    let rooms = h
        .drawing()
        .bim_elements()
        .values()
        .filter(|element| element.category.as_deref() == Some("room"))
        .count();
    assert_eq!(rooms, 3, "two real rooms and the skipped row stay");
    h.step(CommandId::Redo);
    assert_eq!(h.drawing().entities().count(), rows_before + 7);
}

#[test]
fn colorfilllegend_without_title_starts_with_the_first_swatch_and_auto_names() {
    let mut unnamed = bim_element(Some("room"), None, None);
    unnamed.psets = vec![real_area_pset(9.0)];
    let mut alpha = bim_element(Some("room"), Some("Alpha"), None);
    alpha.psets = vec![real_area_pset(4.5)];
    let mut h = Harness::with(
        vec![
            line_entity(201, p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
            line_entity(202, p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0)),
        ],
        vec![(201, unnamed), (202, alpha)],
    );
    let outcome = h
        .run(CommandId::ColorFillLegend, legend(p3(0.0, 0.0, 0.0), None))
        .expect("COLORFILLLEGEND");
    assert_eq!(outcome.objects.len(), 6, "2 rows x 3; no title");
    let ids: Vec<EntityId> = outcome.objects.iter().map(|id| EntityId(id.0)).collect();
    assert_eq!(h.text(ids[1]).0, "Alpha");
    assert_eq!(h.text(ids[1]).1, p3(1.2, -0.75, 0.0));
    let (area0, area0_pos, _) = h.text(ids[2]);
    assert_eq!(area0, "4.50");
    assert_eq!(area0_pos, p3(5.0, -0.75, 0.0));
    assert_eq!(h.text(ids[4]).0, "Room 201");
    assert_eq!(h.text(ids[4]).1, p3(1.2, -2.25, 0.0));
    assert_eq!(h.text(ids[5]).0, "9.00");
    assert_eq!(h.mesh(ids[0]).colors, vec![PALETTE_FIRST; 4]);
    assert_eq!(h.mesh(ids[3]).colors, vec![PALETTE_SECOND; 4]);
    let element = h.drawing().bim_element(ids[0]).expect("legend identity");
    assert_eq!(element.category.as_deref(), Some("color_fill_legend"));
    assert_eq!(element.name.as_deref(), Some("ColorFillLegend 1"));
    assert_eq!(
        element.pset_text("Identity Data", "Name"),
        Some("ColorFillLegend 1")
    );
    assert_eq!(
        element.pset_value("Dimensions", "RowCount"),
        Some(&BimValue::Integer(2))
    );
    assert_eq!(element.pset_real("Dimensions", "TotalArea"), Some(13.5));
}

#[test]
fn colorfilllegend_refuses_empty_rooms_bad_origins_and_payloads_without_writing() {
    let mut empty = Harness::new();
    let cases = [
        (legend(p3(0.0, 0.0, 0.0), None), "colorfilllegend.empty"),
        (
            legend(p3(f64::NAN, 0.0, 0.0), None),
            "colorfilllegend.origin",
        ),
        (
            legend(p3(0.0, f64::INFINITY, 0.0), None),
            "colorfilllegend.origin",
        ),
        (legend(p3(1.0e7, 0.0, 0.0), None), "colorfilllegend.origin"),
        (legend(p3(0.0, 0.0, 1.0), None), "colorfilllegend.origin"),
        (CommandPayload::None, "colorfilllegend.payload"),
    ];
    for (payload, marker) in cases {
        empty.refuse(CommandId::ColorFillLegend, payload, marker);
    }
    let mut skipped = Harness::with(
        vec![line_entity(301, p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0))],
        vec![(301, bim_element(Some("room"), Some("No Area"), None))],
    );
    let payload = legend(p3(0.0, 0.0, 0.0), None);
    skipped.refuse(CommandId::ColorFillLegend, payload, "colorfilllegend.empty");
}
