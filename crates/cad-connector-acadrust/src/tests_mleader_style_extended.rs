//! DXF round-trip of the extended MLEADERSTYLE fields (minor 70).
//!
//! The table pass writes every stored row (referenced or not); the entity pass
//! updates only the creation-read values of the record it names, keeping the
//! stored extended columns. The checks are against the ordinary exporter and
//! importer — no second writer or reader.

use super::*;
use acadrust::{CadDocument, DxfWriter};
use cad_db::{DrawingDatabase, MLeaderStyle};
use crate::tests_multileader_fixtures::{export_db, import_bytes, read_dxf};

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn db_with_style(style: MLeaderStyle, entity: Option<MultiLeaderGeometry>) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_style(cad_db::Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder.insert_mleader_style(style).unwrap();
    if let Some(geometry) = entity {
        builder
            .insert_entity(DbEntity {
                object: DbObject {
                    id: ObjectId(1),
                    type_key: "AcDbMultiLeader".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: EntityId(1),
                layer: LayerId(0),
                space: SpaceId::Model,
                geometry: SemanticGeometry::MultiLeader(Box::new(geometry)),
                draw_order: 0,
            })
            .unwrap();
    }
    builder.finish().unwrap()
}

fn extended_style() -> MLeaderStyle {
    let mut style = MLeaderStyle::standard_metric(MLeaderStyleId(1));
    style.name = "Orphan".into();
    style.leader_color = cad_domain::MLeaderColor {
        index: Some(3),
        true_color: Some(0x112233),
    };
    style.leader_lineweight = "0.50".into();
    style.break_size = 0.25;
    style.max_leader_points = 4;
    style.first_segment_angle = 15.0;
    style.second_segment_angle = 30.0;
    style.enable_landing = false;
    style.annotative = true;
    style.scale_factor = 2.0;
    style.default_text = "NOTE".into();
    style.text_color = cad_domain::MLeaderColor {
        index: Some(1),
        true_color: None,
    };
    style.text_always_left = true;
    style.text_frame = true;
    style.right_attachment = 2;
    style.top_attachment = 9;
    style.bottom_attachment = 10;
    style.block_connection = 1;
    style.block_color = cad_domain::MLeaderColor {
        index: Some(256),
        true_color: None,
    };
    style.block_scale = 0.5;
    style
}

fn simple_geometry(style_name: &str) -> MultiLeaderGeometry {
    let (geometry, _) = MultiLeaderGeometry::from_import(MultiLeaderParts {
        style: MLeaderStyleValues {
            path_type: MLeaderPathType::StraightLineSegments,
            enable_landing: true,
            enable_dogleg: true,
            landing_distance: 0.3,
            landing_gap: 0.05,
            arrowhead_size: 0.2,
            text_height: 0.18,
            text_style: StyleId(0),
            text_style_name: "Standard".into(),
            text_font: None,
            scale_factor: 1.0,
            text_angle_type: MLeaderTextAngle::Horizontal,
        },
        style_name: style_name.into(),
        override_mask: 0,
        content: MLeaderContent::Text,
        text: MLeaderText {
            string: "Note".into(),
            location: Point3 {
                x: 10.0,
                y: 2.0,
                z: 0.0,
            },
            rotation: 0.0,
            height: 0.18,
            width: 0.0,
            attachment_point: 1,
            left_attachment: 2,
        },
        roots: vec![MLeaderRoot {
            leader_index: 0,
            landing_point: Point3 {
                x: 10.0,
                y: 2.0,
                z: 0.0,
            },
            dogleg_vector: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
            dogleg_length: 0.3,
        }],
        lines: vec![MLeaderLine {
            root_index: 0,
            index: 0,
            points: vec![
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 5.0,
                    y: 0.0,
                    z: 0.0,
                },
            ],
            path_type: MLeaderPathType::StraightLineSegments,
            override_flags: 0,
            arrowhead_size: 0.2,
            arrowhead_handle: None,
        }],
        reserved: MLeaderReserved::default(),
        plane: PlaneFrame::default(),
    });
    geometry
}

#[test]
fn an_unreferenced_extended_style_is_written_and_reimported() {
    let database = db_with_style(extended_style(), None);
    let (bytes, report) = export_db(&database);
    let parsed = read_dxf(&bytes);
    let exported = parsed
        .objects
        .values()
        .find_map(|object| match object {
            acadrust::objects::ObjectType::MultiLeaderStyle(style) if style.name == "Orphan" => {
                Some(style)
            }
            _ => None,
        })
        .expect("the unreferenced style is written to the ACAD_MLEADERSTYLE dictionary");
    // The fixture stores the canonical 0.50 mm lineweight token, which is DXF
    // code 50 hundredths of a millimetre — not ByBlock.
    assert_eq!(exported.line_weight, acadrust::types::LineWeight::Value(50));
    let by_block = parsed
        .line_types
        .get("ByBlock")
        .expect("ByBlock linetype entry");
    assert_eq!(exported.line_type_handle, Some(by_block.handle));
    // The default `Standard` row keeps the declared ByBlock lineweight and the
    // explicit ByBlock linetype handle.
    let standard = parsed
        .objects
        .values()
        .find_map(|object| match object {
            acadrust::objects::ObjectType::MultiLeaderStyle(style)
                if style.name == "Standard" =>
            {
                Some(style)
            }
            _ => None,
        })
        .expect("the default Standard style is written");
    assert_eq!(standard.line_weight, acadrust::types::LineWeight::ByBlock);
    assert_eq!(standard.line_type_handle, Some(by_block.handle));
    assert!(approx(exported.break_gap_size, 0.25));
    assert_eq!(exported.max_leader_points, 4);
    assert_eq!(exported.text_top_attachment as i16, 9);
    assert_eq!(exported.text_bottom_attachment as i16, 10);
    assert!(approx(exported.block_content_scale_x, 0.5));
    assert_eq!(exported.default_text, "NOTE");

    let reimported = import_bytes(&bytes);
    let style = reimported.mleader_style_by_name("Orphan").expect("Orphan");
    // acadrust's DXF colour word stores one method: the fixture row carries
    // both ACI 3 and true colour 0x112233, so the true colour round-trips and
    // the ACI index is reported as dropped (never silently lost).
    assert_eq!(style.leader_color.index, None);
    assert_eq!(style.leader_color.true_color, Some(0x112233));
    assert!(
        report.notes.iter().any(|note| {
            note.code == "export.mleader_style_color_index_dropped"
                && note.message.contains("Orphan")
                && note.message.contains("leader-line")
        }),
        "the dropped leader-line ACI index is reported"
    );
    assert_eq!(style.leader_lineweight, "0.50");
    assert!((style.break_size - 0.25).abs() < 1e-9);
    assert_eq!(style.max_leader_points, 4);
    assert!((style.first_segment_angle - 15.0).abs() < 1e-9);
    assert!((style.second_segment_angle - 30.0).abs() < 1e-9);
    assert!(!style.enable_landing);
    assert!(style.annotative);
    assert!((style.scale_factor - 2.0).abs() < 1e-9);
    assert_eq!(style.default_text, "NOTE");
    assert_eq!(style.text_color.index, Some(1));
    assert!(style.text_always_left);
    assert!(style.text_frame);
    assert_eq!(style.right_attachment, 2);
    assert_eq!(style.top_attachment, 9);
    assert_eq!(style.bottom_attachment, 10);
    assert_eq!(style.block_connection, 1);
    assert_eq!(style.block_color.index, Some(256));
    assert!((style.block_scale - 0.5).abs() < 1e-9);
}

#[test]
fn an_entity_reference_keeps_the_stored_extended_fields() {
    let mut style = extended_style();
    style.name = "Fancy".into();
    style.text_color = cad_domain::MLeaderColor {
        index: Some(5),
        true_color: None,
    };
    let database = db_with_style(style.clone(), Some(simple_geometry("Fancy")));
    let (bytes, _) = export_db(&database);
    // One style object per name: the table pass wrote it and the entity pass
    // updated only the creation-read values.
    let parsed = read_dxf(&bytes);
    let count = parsed
        .objects
        .values()
        .filter(|object| {
            matches!(object, acadrust::objects::ObjectType::MultiLeaderStyle(s) if s.name == "Fancy")
        })
        .count();
    assert_eq!(count, 1);

    let reimported = import_bytes(&bytes);
    let row = reimported.mleader_style_by_name("Fancy").expect("Fancy");
    assert_eq!(row.text_color.index, Some(5), "extended column preserved");
    assert!(row.annotative);
    assert_eq!(row.default_text, "NOTE");
    assert_eq!(row.top_attachment, 9);
    assert_eq!(row.block_connection, 1);
    assert!((row.block_scale - 0.5).abs() < 1e-9);
    // The entity snapshot drove the creation-read values (the geometry has
    // landing gap 0.05, landing distance 0.3 and text height 0.18).
    assert!((row.landing_gap - 0.05).abs() < 1e-9);
    assert!((row.dogleg_length - 0.3).abs() < 1e-9);
    assert!((row.text_height - 0.18).abs() < 1e-9);
}

#[test]
fn source_style_handles_resolve_to_table_names_on_import() {
    let mut doc = CadDocument::new();
    let dashed = doc.line_types.get("ByLayer").expect("ByLayer").handle;
    let mut linetype = acadrust::tables::LineType::new("DASHED");
    linetype.handle = doc.allocate_handle();
    doc.line_types.add_or_replace(linetype);
    let dashed_handle = doc.line_types.get("DASHED").expect("DASHED").handle;
    assert_ne!(dashed, dashed_handle);
    let mut block = acadrust::tables::BlockRecord::new("ARROW");
    block.handle = doc.allocate_handle();
    doc.block_records.add_or_replace(block);
    let block_handle = doc.block_records.get("ARROW").expect("ARROW").handle;
    let style_handle = doc.allocate_handle();
    let mut style = acadrust::objects::MultiLeaderStyle::new("Source");
    style.handle = style_handle;
    // The source has no ACAD_MLEADERSTYLE dictionary entry; the reader takes
    // the name from group 3 (the description) when the dictionary omits it.
    style.description = "Source".into();
    style.line_type_handle = Some(dashed_handle);
    style.arrowhead_handle = Some(block_handle);
    style.block_content_handle = Some(block_handle);
    style.text_top_attachment = acadrust::objects::TextAttachmentType::CenterOfText;
    style.text_bottom_attachment = acadrust::objects::TextAttachmentType::CenterOfTextOverline;
    style.default_text = "SOURCE".into();
    doc.objects.insert(
        style_handle,
        acadrust::objects::ObjectType::MultiLeaderStyle(style),
    );
    let bytes = DxfWriter::new(&doc).write_to_vec().expect("write source");
    let imported = import_bytes(&bytes);
    let row = imported.mleader_style_by_name("Source").expect("Source");
    assert_eq!(row.leader_linetype, "DASHED");
    assert_eq!(row.arrowhead_block, "ARROW");
    assert_eq!(row.block_name, "ARROW");
    assert_eq!(row.top_attachment, 9);
    assert_eq!(row.bottom_attachment, 10);
    assert_eq!(row.default_text, "SOURCE");
}
