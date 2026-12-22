//! The selected-hatch status block (`cad_status.hatchEdit`).
//!
//! The block is additive and optional: it is serialized only when the selection
//! is exactly one directly addressable `HATCH`, and every field is a copy of the
//! authoritative database state (the Hatch Edit dialog's seed values). These
//! contracts pin the wire shape (camelCase, the `HATCHEDIT` token spelling), the
//! units the command grammar takes (degrees, percent transparent, ACI index) and
//! the omission for every other selection — a document with no hatch, a
//! two-object selection and a document-less status all leave the key out instead
//! of sending a half-filled block.

use super::super::*;
use super::test_support::*;
use cad_db::{
    DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, EntityColor,
    EntityRenderAttributes, EntityTransparency, Layer,
};
use cad_domain::hatch::GradientStop;
use cad_domain::{DatabaseId, LayerId, ObjectId, Revision, SpaceId};
use cad_domain::{
    HatchAssocPath, HatchAssociativity, HatchFill, HatchGeometry, HatchGradient, HatchLoop,
    HatchLoopFlags, HatchPattern, HatchPatternLine, HatchPatternType, HatchPlane, HatchStyle,
};

const HATCH_ID: u128 = 41;
const LINE_ID: u128 = 42;

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn square_loop() -> HatchLoop {
    HatchLoop::new(
        vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]],
        vec![0.0; 4],
        HatchLoopFlags(HatchLoopFlags::POLYLINE),
    )
}

fn pattern_fill() -> HatchFill {
    HatchFill::Pattern(HatchPattern {
        name: "ANSI31".into(),
        angle: std::f64::consts::FRAC_PI_4,
        scale: 2.5,
        double: false,
        lines: vec![HatchPatternLine {
            angle: 0.0,
            base_x: 0.0,
            base_y: 0.0,
            offset_x: 0.0,
            offset_y: 0.25,
            dashes: Vec::new(),
        }],
    })
}

fn gradient_fill() -> HatchFill {
    HatchFill::Gradient(HatchGradient::TwoColor {
        name: "LINEAR".into(),
        reserved: 0,
        angle_raw: 0.0,
        shift: 0.0,
        stops: vec![
            GradientStop {
                value: 0.0,
                rgb: [255, 0, 0],
            },
            GradientStop {
                value: 1.0,
                rgb: [0, 0, 255],
            },
        ],
    })
}

fn entity(id: u128, geometry: SemanticGeometry, layer: LayerId) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbEntity".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Model,
        geometry,
        draw_order: 0,
    }
}

fn hatch_entity(id: u128, layer: LayerId, fill: HatchFill) -> DbEntity {
    let geometry = HatchGeometry::new(
        vec![square_loop()],
        HatchPlane::new(p3(0.0, 0.0, 1.0), 0.0),
        HatchStyle::Normal,
        fill,
        Vec::new(),
        None,
        HatchPatternType::Predefined,
    )
    .map(|hatch| SemanticGeometry::Hatch(Box::new(hatch)))
    .expect("fixture hatch");
    entity(id, geometry, layer)
}

fn associative_hatch_entity(id: u128, layer: LayerId) -> DbEntity {
    let geometry = HatchGeometry::new(
        vec![square_loop()],
        HatchPlane::new(p3(0.0, 0.0, 1.0), 0.0),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Predefined,
    )
    .expect("fixture hatch")
    .with_associativity(Some(HatchAssociativity::new(vec![HatchAssocPath::new(
        0,
        vec![EntityId(LINE_ID)],
    )])))
    .expect("valid association");
    entity(id, SemanticGeometry::Hatch(Box::new(geometry)), layer)
}

fn drawing_with_hatches() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(7), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_entity(hatch_entity(HATCH_ID, LayerId(7), pattern_fill()))
        .unwrap();
    builder
        .insert_entity(hatch_entity(43, LayerId(0), gradient_fill()))
        .unwrap();
    builder
        .insert_entity(associative_hatch_entity(44, LayerId(0)))
        .unwrap();
    builder
        .insert_entity(entity(
            LINE_ID,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(1.0, 0.0, 0.0),
            },
            LayerId(0),
        ))
        .unwrap();
    builder
        .set_entity_render_attributes(
            EntityId(HATCH_ID),
            EntityRenderAttributes {
                // ACI 1 is exactly this sRGB triple.
                color: EntityColor::Explicit([255, 0, 0]),
                transparency: EntityTransparency::Explicit(0.25),
                ..EntityRenderAttributes::default()
            },
        )
        .unwrap();
    builder.finish().expect("hatch fixture builds")
}

/// A session whose document holds two hatches and one line.
fn session_with_hatches() -> CadSession {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let database = drawing_with_hatches();
    let mut controller = session.core.controller.borrow_mut();
    let document = controller.document_id;
    controller
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("the session's document")
        .drawing = std::sync::Arc::new(database);
    controller.set_selection(Vec::new()).expect("clear");
    drop(controller);
    session
}

fn select(session: &CadSession, entities: &[u128]) {
    let document = session.core.controller.borrow().document_id;
    let references = entities
        .iter()
        .map(|entity| SelectionRef {
            document,
            entity: EntityId(*entity),
            instance: InstancePath::default(),
            sub_element: None,
        })
        .collect();
    session
        .core
        .controller
        .borrow_mut()
        .set_selection(references)
        .expect("the selection");
}

#[test]
fn one_selected_pattern_hatch_projects_its_stored_state_on_the_wire() {
    let session = session_with_hatches();
    select(&session, &[HATCH_ID]);
    let status = session.snapshot(None, None, 0);
    let edit = status.hatch_edit.as_ref().expect("one hatch selected");
    assert_eq!(edit.entity_id, "41");
    assert_eq!(edit.layer, "WALLS");
    assert_eq!(edit.fill, crate::session::CadHatchEditFill::Pattern);
    assert_eq!(edit.pattern_type, "PREDEFINED");
    assert_eq!(edit.pattern.as_deref(), Some("ANSI31"));
    assert_eq!(edit.scale, Some(2.5));
    assert_eq!(edit.angle, Some(45.0), "degrees, the HATCHEDIT ANGLE unit");
    assert_eq!(edit.style, "NORMAL");
    assert_eq!(edit.color.rgb, Some([255, 0, 0]));
    assert_eq!(edit.color.aci, Some(1), "the canonical ACI of that triple");
    assert_eq!(edit.transparency.percent, Some(75));
    assert!(edit.gradient.is_none());
    assert_eq!(
        edit.pattern_origin,
        Some([0.0, 0.0]),
        "a fresh pattern hatch stores the rows' own origin"
    );
    assert_eq!(edit.loop_count, 1);
    assert!(!edit.associative, "no association record is stored");

    // Wire shape: camelCase keys, the token spellings, the nested rows.
    let wire = serde_json::to_value(&status).unwrap();
    let block = &wire["hatchEdit"];
    assert_eq!(block["entityId"], "41");
    assert_eq!(block["patternType"], "PREDEFINED");
    assert_eq!(block["fill"], "pattern");
    assert_eq!(block["angle"], 45.0);
    assert_eq!(block["color"]["mode"], "explicit");
    assert_eq!(block["color"]["aci"], 1);
    assert_eq!(block["transparency"]["percent"], 75);
    assert_eq!(block["patternOrigin"], serde_json::json!([0.0, 0.0]));
    assert_eq!(block["loopCount"], 1);
    assert_eq!(block["associative"], false);
    assert!(block
        .get("gradient")
        .is_some_and(serde_json::Value::is_null));
}

#[test]
fn an_associative_hatch_projects_associative_true_on_the_wire() {
    let session = session_with_hatches();
    select(&session, &[44]);
    let status = session.snapshot(None, None, 0);
    let edit = status.hatch_edit.as_ref().expect("one hatch selected");
    assert!(
        edit.associative,
        "the recorded boundary association is projected"
    );
    let wire = serde_json::to_value(&status).unwrap();
    assert_eq!(wire["hatchEdit"]["associative"], true);
}

#[test]
fn a_selected_gradient_hatch_projects_its_gradient_block() {
    let session = session_with_hatches();
    select(&session, &[43]);
    let status = session.snapshot(None, None, 0);
    let edit = status.hatch_edit.as_ref().expect("one hatch selected");
    assert_eq!(edit.fill, crate::session::CadHatchEditFill::Gradient);
    assert!(edit.pattern.is_none());
    assert!(edit.scale.is_none());
    assert!(edit.angle.is_none());
    assert!(
        edit.pattern_origin.is_none(),
        "a gradient fill has no pattern origin to report"
    );
    let gradient = edit.gradient.as_ref().expect("the stored gradient");
    assert_eq!(gradient.name, "LINEAR");
    assert!(gradient.two_color);
    let wire = serde_json::to_value(&status).unwrap();
    assert_eq!(wire["hatchEdit"]["gradient"]["name"], "LINEAR");
    assert_eq!(wire["hatchEdit"]["gradient"]["twoColor"], true);
    assert!(wire["hatchEdit"]["pattern"].is_null());
    assert!(wire["hatchEdit"]["patternOrigin"].is_null());
}

#[test]
fn any_other_selection_omits_the_block_entirely() {
    let session = session_with_hatches();
    // No selection.
    let none = session.snapshot(None, None, 0);
    assert!(none.hatch_edit.is_none());
    assert!(serde_json::to_value(&none)
        .unwrap()
        .get("hatchEdit")
        .is_none());
    // A non-hatch entity.
    select(&session, &[LINE_ID]);
    let line = session.snapshot(None, None, 0);
    assert!(line.hatch_edit.is_none());
    assert!(serde_json::to_value(&line)
        .unwrap()
        .get("hatchEdit")
        .is_none());
    // Two hatches: the dialog edits one hatch, so nothing is projected.
    select(&session, &[HATCH_ID, 43]);
    let two = session.snapshot(None, None, 0);
    assert!(two.hatch_edit.is_none());
    assert!(serde_json::to_value(&two)
        .unwrap()
        .get("hatchEdit")
        .is_none());
    // A document-less status never invents one.
    let document_less = unsupported_status(None);
    assert!(document_less.hatch_edit.is_none());
    assert!(serde_json::to_value(&document_less)
        .unwrap()
        .get("hatchEdit")
        .is_none());
}
