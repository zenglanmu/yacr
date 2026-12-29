//! Round-4 read-only BIM report: `MATERIALTAKEOFF`.
//!
//! The report groups every BIM element by its resolved material name and sums
//! the finite `Area`/`Volume` reals its psets declare. These contracts cover the
//! three-step material resolution (material definition, raw reference, psets
//! text, unassigned marker), cross-pset quantity accumulation, finite-value
//! filtering, material-name ordering, the missing-quantity count, truncation
//! above eight materials, empty documents, payload refusal and the read-only
//! guarantee (revision, entity count and undo depth unchanged). One test creates
//! a real `WALL` and reads the psets the command actually wrote; the others
//! attach `BimDefinition::Material` rows through the same builder the
//! `MATERIALTAG` contracts use.

#![allow(unused_imports, unused_macros)]
use super::bim_r1_foundation::{assert_refusal, drawing, entity_count, execute, p, undo_depth};
use super::extrude_profile::{app_with, with_modeler};
use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::{
    BimDefinition, BimDefinitions, BimElement, BimEvidence, BimProperty, BimPropertySet, BimSource,
    BimValue,
};

const CONCRETE_REF: &str = "material:test:concrete";
const STEEL_REF: &str = "material:test:steel";
const COPPER_REF: &str = "material:test:copper";

fn source() -> BimSource {
    BimSource {
        connector: "native".into(),
        document_id: None,
        id: None,
        native_id: None,
    }
}

fn material_definition(id: &str, name: &str) -> BimDefinition {
    BimDefinition::Material {
        id: id.into(),
        name: name.into(),
        source: source(),
        evidence: BimEvidence::Declared,
    }
}

fn real(name: &str, value: f64) -> BimProperty {
    BimProperty {
        name: name.into(),
        value: BimValue::Real {
            value,
            ifc_type: None,
            unit: None,
        },
    }
}

fn text(name: &str, value: &str) -> BimProperty {
    BimProperty {
        name: name.into(),
        value: BimValue::Text(value.into()),
    }
}

fn pset(name: &str, properties: Vec<BimProperty>) -> BimPropertySet {
    BimPropertySet {
        name: name.into(),
        properties,
    }
}

fn element(material: Option<&str>, psets: Vec<BimPropertySet>) -> BimElement {
    BimElement {
        category: Some("wall".into()),
        name: Some("Wall".into()),
        source: source(),
        level: None,
        element_type: None,
        material: material.map(str::to_string),
        psets,
        evidence: BimEvidence::Declared,
    }
}

fn line(id: u128) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
        id as i64,
    )
}

fn fixture(elements: Vec<(u128, BimElement)>) -> (Application, SessionState) {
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
        .insert(material_definition(CONCRETE_REF, "Concrete"))
        .unwrap();
    definitions
        .insert(material_definition(STEEL_REF, "Steel"))
        .unwrap();
    definitions
        .insert(material_definition(COPPER_REF, "Copper"))
        .unwrap();
    builder.set_bim_definitions(definitions).unwrap();
    for (id, element) in elements {
        builder.insert_entity(line(id)).unwrap();
        builder.set_entity_bim(EntityId(id), element).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn wall_payload() -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::Wall(WallInput {
        start: p(0.0, 0.0, 0.0),
        end: p(4.0, 0.0, 0.0),
        thickness: 0.25,
        height: 3.0,
        name: Some("Wall 1".into()),
    }))
}

fn diagnostic_messages<'a>(outcome: &'a CommandOutcome, code: &str) -> Vec<&'a str> {
    outcome
        .diagnostics
        .iter()
        .filter(|row| row.code == code)
        .map(|row| row.message.as_str())
        .collect()
}

#[test]
fn materialtakeoff_resolves_materials_and_sums_area_and_volume_across_psets() {
    let (mut app, mut session) = fixture(vec![
        // Concrete via the Material definition, both quantities in one pset.
        (
            1,
            element(
                Some(CONCRETE_REF),
                vec![pset(
                    "Dimensions",
                    vec![real("Area", 12.0), real("Volume", 4.5)],
                )],
            ),
        ),
        // Concrete again; Area and Volume live in different psets.
        (
            2,
            element(
                Some(CONCRETE_REF),
                vec![
                    pset("Dimensions", vec![real("Area", 8.0)]),
                    pset("Extra Quantities", vec![real("Volume", 3.0)]),
                ],
            ),
        ),
        // Steel via its definition.
        (
            3,
            element(
                Some(STEEL_REF),
                vec![pset(
                    "Dimensions",
                    vec![real("Area", 6.5), real("Volume", 1.25)],
                )],
            ),
        ),
        // Copper via its definition; it declares Area only.
        (
            4,
            element(
                Some(COPPER_REF),
                vec![pset("Dimensions", vec![real("Area", 2.0)])],
            ),
        ),
        // No material reference: the first non-blank `Material` text property
        // in any pset wins (`Identity Data`).
        (
            5,
            element(
                None,
                vec![pset(
                    "Identity Data",
                    vec![
                        text("Material", "Wood"),
                        real("Area", 3.0),
                        real("Volume", 0.75),
                    ],
                )],
            ),
        ),
        // No material reference, no Material text, no quantities either:
        // unassigned and counted as missing quantity.
        (6, element(None, vec![pset("Identity Data", vec![])])),
        // A blank Material text is skipped; the next non-blank text wins, in a
        // pset with an arbitrary name.
        (
            7,
            element(
                None,
                vec![
                    pset("Identity Data", vec![text("Material", "   ")]),
                    pset(
                        "Custom Data",
                        vec![
                            text("Material", "Wood"),
                            real("Area", 1.0),
                            real("Volume", 0.25),
                        ],
                    ),
                ],
            ),
        ),
        // No material reference falls through to the `Material` text
        // property (`Steel`).
        (
            8,
            element(
                None,
                vec![pset(
                    "Other",
                    vec![
                        text("Material", "Steel"),
                        real("Area", 1.0),
                        real("Volume", 0.5),
                    ],
                )],
            ),
        ),
        // A third Concrete element; its Volume is declared in another pset.
        (
            9,
            element(
                Some(CONCRETE_REF),
                vec![
                    pset("Dimensions", vec![real("Area", 4.0)]),
                    pset("Extra Quantities", vec![real("Volume", 1.0)]),
                ],
            ),
        ),
    ]);

    let revision = drawing(&app).revision();
    let entities = entity_count(&app);
    let undo = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MaterialTakeoff,
        CommandPayload::None,
    )
    .expect("MATERIALTAKEOFF");

    // Read-only: no revision bump, no new entity and no undo step.
    assert_eq!(drawing(&app).revision(), revision, "read-only command");
    assert_eq!(entity_count(&app), entities, "read-only command");
    assert_eq!(undo_depth(&app), undo, "read-only command");

    // Every summarized element id, in ascending id order.
    assert_eq!(
        outcome.objects,
        (1..=9).map(ObjectId).collect::<Vec<_>>(),
        "outcome.objects lists every BIM element id ascending"
    );

    let codes: Vec<&str> = outcome
        .diagnostics
        .iter()
        .map(|row| row.code.as_str())
        .collect();
    assert_eq!(
        codes,
        vec![
            "materialtakeoff.report",
            "materialtakeoff.material",
            "materialtakeoff.material",
            "materialtakeoff.material",
            "materialtakeoff.material",
            "materialtakeoff.material",
        ]
    );

    let report = diagnostic_messages(&outcome, "materialtakeoff.report")[0];
    assert!(report.contains("5 material(s)"), "{report}");
    assert!(report.contains("8 measured element(s)"), "{report}");
    assert!(
        report.contains("1 element(s) without Area/Volume"),
        "{report}"
    );
    assert!(report.contains("total area 37.5"), "{report}");
    assert!(report.contains("total volume 11.25"), "{report}");

    // Material rows are sorted by name; `(unassigned)` sorts before letters.
    let rows = diagnostic_messages(&outcome, "materialtakeoff.material");
    assert_eq!(
        rows,
        vec![
            "MATERIALTAKEOFF (unassigned): 1 element(s), area 0, volume 0",
            "MATERIALTAKEOFF Concrete: 3 element(s), area 24, volume 8.5",
            "MATERIALTAKEOFF Copper: 1 element(s), area 2, volume 0",
            "MATERIALTAKEOFF Steel: 2 element(s), area 7.5, volume 1.75",
            "MATERIALTAKEOFF Wood: 2 element(s), area 4, volume 1",
        ]
    );
}

#[test]
fn materialtakeoff_reads_the_dimensions_pset_a_real_wall_writes() {
    let (mut app, mut session) = app_with(Vec::new());
    with_modeler(&mut app);
    execute(&mut app, &mut session, CommandId::Wall, wall_payload()).expect("WALL");
    let revision = drawing(&app).revision();
    let entities = entity_count(&app);
    let undo = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MaterialTakeoff,
        CommandPayload::None,
    )
    .expect("MATERIALTAKEOFF");
    assert_eq!(drawing(&app).revision(), revision, "read-only command");
    assert_eq!(entity_count(&app), entities, "read-only command");
    assert_eq!(undo_depth(&app), undo, "read-only command");
    assert_eq!(outcome.objects.len(), 1, "the wall is the only BIM element");
    let report = diagnostic_messages(&outcome, "materialtakeoff.report")[0];
    assert!(report.contains("1 material(s)"), "{report}");
    assert!(report.contains("1 measured element(s)"), "{report}");
    assert!(
        report.contains("0 element(s) without Area/Volume"),
        "{report}"
    );
    // 4 x 3 wall, 0.25 thick: area 12, volume 3 from the command's own
    // `Dimensions` pset; no material reference, so `(unassigned)`.
    let rows = diagnostic_messages(&outcome, "materialtakeoff.material");
    assert_eq!(
        rows,
        vec!["MATERIALTAKEOFF (unassigned): 1 element(s), area 12, volume 3"]
    );
}

#[test]
fn materialtakeoff_reports_an_empty_document_and_refuses_a_payload_without_writing() {
    let (mut app, mut session) = app_with(Vec::new());
    let revision = drawing(&app).revision();
    let entities = entity_count(&app);
    let undo = undo_depth(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MaterialTakeoff,
        CommandPayload::None,
    )
    .expect("empty MATERIALTAKEOFF");
    assert_eq!(drawing(&app).revision(), revision);
    assert_eq!(entity_count(&app), entities);
    assert_eq!(undo_depth(&app), undo);
    assert!(outcome.objects.is_empty());
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "materialtakeoff.empty");
    assert!(outcome.diagnostics[0]
        .message
        .contains("no BIM elements in this document"));

    // A non-None payload is refused by name, zero writes.
    let (mut app, mut session) = fixture(vec![(
        1,
        element(
            Some(CONCRETE_REF),
            vec![pset(
                "Dimensions",
                vec![real("Area", 12.0), real("Volume", 4.5)],
            )],
        ),
    )]);
    let before_objects = drawing(&app).bim_elements().len();
    assert_refusal(
        &mut app,
        &mut session,
        CommandId::MaterialTakeoff,
        wall_payload(),
        "materialtakeoff.payload",
    );
    assert_eq!(
        drawing(&app).bim_elements().len(),
        before_objects,
        "refusal writes no BIM row"
    );
}

#[test]
fn materialtakeoff_lists_eight_material_rows_and_summarises_the_rest() {
    let elements: Vec<(u128, BimElement)> = (1..=10)
        .map(|index| {
            (
                index as u128,
                element(
                    Some(&format!("material:test:m{index:02}")),
                    vec![pset("Dimensions", vec![real("Area", 1.0)])],
                ),
            )
        })
        .collect();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let mut definitions = BimDefinitions::new();
    for index in 1..=10 {
        definitions
            .insert(material_definition(
                &format!("material:test:m{index:02}"),
                &format!("M{index:02}"),
            ))
            .unwrap();
    }
    builder.set_bim_definitions(definitions).unwrap();
    for (id, element) in elements {
        builder.insert_entity(line(id)).unwrap();
        builder.set_entity_bim(EntityId(id), element).unwrap();
    }
    let (mut app, mut session, _) = app_from_builder(builder);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::MaterialTakeoff,
        CommandPayload::None,
    )
    .expect("MATERIALTAKEOFF");
    assert_eq!(outcome.objects.len(), 10);
    let rows = diagnostic_messages(&outcome, "materialtakeoff.material");
    assert_eq!(rows.len(), 8, "at most eight material rows");
    for (position, row) in rows.iter().enumerate() {
        let expected = format!(
            "MATERIALTAKEOFF M{:02}: 1 element(s), area 1, volume 0",
            position + 1
        );
        assert_eq!(*row, expected);
    }
    let truncated = diagnostic_messages(&outcome, "materialtakeoff.truncated");
    assert_eq!(truncated.len(), 1);
    assert!(
        truncated[0].contains("2 more material(s) not listed; first 8 of 10 shown"),
        "{}",
        truncated[0]
    );
    let report = diagnostic_messages(&outcome, "materialtakeoff.report")[0];
    assert!(report.contains("10 material(s)"), "{report}");
    assert!(report.contains("total area 10"), "{report}");
}
