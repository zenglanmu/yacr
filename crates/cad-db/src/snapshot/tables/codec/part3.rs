#![allow(unused_imports, unused_macros)]
use super::*;

    #[cfg(test)]
    mod tests {
        use super::super::*;
        use crate::entity::{DbEntity, DbObject};
        use crate::DrawingDatabaseBuilder;
        use cad_domain::ymodel::{IdKind, SEQ_BITS};
        use cad_domain::{DatabaseId, ObjectId, Revision, SemanticGeometry, SpaceId};

        fn point(x: f64, y: f64) -> Point3 { Point3 { x, y, z: 0.0 } }

        fn fixture() -> DrawingDatabase {
            let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
            b.insert_layer(Layer { id: LayerId(1), name: "Walls".into(), visible: false })
                .unwrap();
            b.set_layer_attributes(LayerId(1), LayerAttributes {
                off: true, frozen: true,
                color: LayerColor { aci: Some(1), rgb: [255, 0, 0] },
                linetype: "DASHED".into(), lineweight: LayerLineWeight::Hundredths(35),
                opacity: 0.5, ..LayerAttributes::default() }).unwrap();
            b.insert_entity(DbEntity {
                object: DbObject { id: ObjectId(1), type_key: "AcDbLine".into(),
                                   revision: Revision(0), source_handle: None },
                id: EntityId(1), layer: LayerId(1), space: SpaceId::Block(BlockId(1)),
                geometry: SemanticGeometry::Line {
                    start: point(0.0, 0.0), end: point(10.0, 0.0) },
                draw_order: 0 }).unwrap();
            for id in [BlockId(1), BlockId(2)] {
                b.insert_block(BlockDefinition {
                    id, entities: vec![EntityId(1)], dynamic_visibility: None }).unwrap();
            }
            // Registered out of id order: last-duplicate-wins depends on it.
            b.set_block_metadata(BlockId(2), "Window", point(0.0, 0.0)).unwrap();
            b.set_block_metadata(BlockId(1), "Door", point(1.5, 2.5)).unwrap();
            b.set_block_source_handle(BlockId(1), 42);
            b.insert_layout(Layout {
                id: LayoutId(0), name: "Model".into(), viewports: vec![] }).unwrap();
            let viewport = |overrides: BTreeMap<LayerId, bool>| PaperViewport {
                clip: vec![point(0.0, 0.0), point(100.0, 0.0),
                           point(100.0, 50.0), point(0.0, 50.0)],
                model_to_paper: Transform3::translation(point(5.0, 7.0)),
                completeness: Completeness::Partial(vec!["viewport.clip_partial".into()]),
                layer_overrides: overrides };
            b.insert_layout(Layout { id: LayoutId(1), name: "Sheet".into(),
                viewports: vec![viewport(BTreeMap::new()),
                                viewport(BTreeMap::from([(LayerId(1), true)]))] }).unwrap();
            b.set_plot_settings(PlotSettingsRecord {
                layout: LayoutId(1), paper_size_name: "ISO_A3".into(),
                paper_width: 297.0, paper_height: 420.0,
                margins: PlotMargins::uniform(12.0), rotation: PlotRotation::Degrees90,
                scale_numerator: 1.0, scale_denominator: 100.0,
                plot_type: PlotType::Layout, paper_units: PlotPaperUnits::Millimeters,
                provenance: PlotProvenance::DefaultPage {
                    reason: "plot.default_page".into() } }).unwrap();
            b.insert_style(Style { id: StyleId(1), name: "Notes".into(),
                resource_keys: vec!["arial.ttf".into()] }).unwrap();
            let mut dim = DimStyle::standard_metric(DimStyleId(3));
            dim.name = "Fancy".into(); dim.text_height = 3.5;
            b.insert_dim_style(dim).unwrap();
            let mut mleader = MLeaderStyle::standard_metric(MLeaderStyleId(4));
            mleader.name = "Callout".into(); mleader.left_attachment = 3;
            b.insert_mleader_style(mleader).unwrap();
            b.insert_linetype(LineType { id: LinetypeId(1), name: "DASHED".into(),
                pattern: LinetypePattern::from_elements([0.5, -0.25]), complex: false })
                .unwrap();
            b.insert_scale(Scale { id: ScaleId(1), name: "1:100".into(),
                paper_units: 1.0, drawing_units: 100.0 }).unwrap();
            b.insert_external_reference(ExternalReference {
                name: "Site".into(), raw_path: "site.dwg".into(),
                resolved_path: Some("site.dwg".into()), block: Some(BlockId(2)),
                overlay: false, depth: 0, status: ExternalReferenceStatus::Missing,
                reason: Some("xref.missing".into()) }).unwrap();
            b.finish().unwrap()
        }

        #[test]
        fn round_trip_preserves_every_table_row() {
            let db = fixture();
            let decoded = decode(&encode(&db).unwrap()).unwrap();
            assert_eq!(decoded.layers, db.layers);
            assert_eq!(decoded.layer_attributes, db.layer_attributes);
            assert_eq!(decoded.blocks, db.blocks);
            assert_eq!(decoded.block_metadata, db.block_metadata);
            assert_eq!(decoded.block_source_handles, db.block_source_handles);
            assert_eq!(decoded.block_name_order,
                       vec![("Window".into(), BlockId(2)), ("Door".into(), BlockId(1))]);
            let mut layouts = db.layouts.clone();
            layouts.remove(&LayoutId(0));
            assert_eq!(decoded.layouts, layouts, "id 0 is synthetic model space");
            assert_eq!(decoded.plot_settings, db.plot_settings);
            assert_eq!(decoded.styles, db.styles);
            assert_eq!(decoded.dim_styles, db.dim_styles);
            assert_eq!(decoded.mleader_styles, db.mleader_styles);
            assert_eq!(decoded.linetypes, db.linetypes);
            assert_eq!(decoded.scales, db.scales);
            assert_eq!(decoded.external_references, db.external_references);
        }

        #[test]
        fn non_finite_f64_survives_bit_exactly() {
            let mut b = DrawingDatabaseBuilder::new(DatabaseId(9));
            b.insert_layout(Layout {
                id: LayoutId(1), name: "S".into(), viewports: vec![] }).unwrap();
            b.set_plot_settings(PlotSettingsRecord {
                layout: LayoutId(1), paper_size_name: "CUSTOM".into(),
                paper_width: f64::NAN, paper_height: 1.0,
                margins: PlotMargins { left: f64::NEG_INFINITY, ..PlotMargins::default() },
                rotation: PlotRotation::None, scale_numerator: 1.0,
                scale_denominator: f64::NAN, plot_type: PlotType::Window,
                paper_units: PlotPaperUnits::Millimeters,
                provenance: PlotProvenance::Authored }).unwrap();
            let tables = encode(&b.finish().unwrap()).unwrap();
            let text = serde_json::to_string(
                tables.get(TableKind::PlotSettings).unwrap()).unwrap();
            assert!(text.contains("$f64") && !text.contains("null"), "{text}");
            let decoded = decode(&tables).unwrap();
            let plot = &decoded.plot_settings[&LayoutId(1)];
            assert_eq!(plot.paper_width.to_bits(), f64::NAN.to_bits());
            assert_eq!(plot.margins.left.to_bits(), f64::NEG_INFINITY.to_bits());
            assert_eq!(plot.scale_denominator.to_bits(), f64::NAN.to_bits());
        }

        #[test]
        fn malformed_rows_are_refused_with_table_and_id() {
            let mutate = |kind: TableKind, edit: &dyn Fn(&mut Map<String, Value>)| {
                let mut tables = encode(&fixture()).unwrap();
                let mut rows = tables.get(kind).expect("the table is written").to_vec();
                edit(rows[0].as_object_mut().expect("a row object"));
                tables.set(kind, rows);
                decode(&tables).expect_err("the row must be refused")
            };
            let extra = mutate(TableKind::Layers,
                &|row| { row.insert("visible".into(), Value::Bool(true)); });
            assert_eq!(extra.marker, cad_domain::ymodel::markers::INVALID_DOCUMENT);
            assert!(extra.detail.contains("tables/layers.json"), "{}", extra.detail);
            assert!(extra.detail.contains("unknown field"), "{}", extra.detail);
            let missing = mutate(TableKind::Styles, &|row| { row.remove("id"); });
            assert!(missing.detail.contains("tables/styles.json"), "{}", missing.detail);
            assert!(missing.detail.contains("required field `id`"), "{}", missing.detail);
            let wrong = mutate(TableKind::Layers, &|row| {
                row.insert("id".into(), Value::from(EntityId(1).persistent().raw())); });
            assert!(wrong.detail.contains("expected a Layer id"), "{}", wrong.detail);
            let tag = mutate(TableKind::PlotSettings, &|row| {
                row.insert("rotation".into(), serde_json::json!({ "kind": "sideways" })); });
            assert!(tag.detail.contains("rotation") && tag.detail.contains("sideways"),
                    "{}", tag.detail);
        }

        fn assert_id(row: &Value, field: &str, kind: IdKind) {
            let raw = row[field].as_i64().expect("a JSON integer id");
            assert!(raw >= 1i64 << SEQ_BITS, "{field} is a bare sequence: {raw}");
            assert_eq!(PersistentId::from_raw(raw).expect("a persistent id").kind(), kind);
        }

        #[test]
        fn every_encoded_identifier_is_a_persistent_composite() {
            let tables = encode(&fixture()).unwrap();
            let rows_of = |kind| tables.get(kind).expect("the table is written");
            rows_of(TableKind::Layers).iter().for_each(|r| assert_id(r, "id", IdKind::Layer));
            for row in rows_of(TableKind::Blocks) {
                assert_id(row, "id", IdKind::Block);
                for entity in row["entities"].as_array().expect("member ids") {
                    let raw = entity.as_i64().expect("a JSON integer id");
                    assert_eq!(PersistentId::from_raw(raw).expect("an id").kind(), IdKind::Entity);
                }
            }
            for row in rows_of(TableKind::Layouts) {
                assert_id(row, "id", IdKind::Layout);
                for viewport in row["viewports"].as_array().expect("viewports") {
                    let overrides = viewport["layer_overrides"].as_array().expect("overrides");
                    overrides.iter().for_each(|e| assert_id(e, "layer", IdKind::Layer));
                }
            }
            rows_of(TableKind::PlotSettings).iter()
                .for_each(|r| assert_id(r, "layout", IdKind::Layout));
            for (kind, family) in [(TableKind::Styles, IdKind::Style),
                                   (TableKind::DimStyles, IdKind::DimStyle),
                                   (TableKind::MLeaderStyles, IdKind::MLeaderStyle),
                                   (TableKind::Linetypes, IdKind::Linetype),
                                   (TableKind::Scales, IdKind::Scale)] {
                rows_of(kind).iter().for_each(|row| assert_id(row, "id", family));
            }
            for row in rows_of(TableKind::ExternalReferences) {
                if !row["block"].is_null() { assert_id(row, "block", IdKind::Block) }
            }
        }

        #[test]
        fn absent_tables_decode_to_empty_maps() {
            assert_eq!(decode(&TableSnapshot::default()).unwrap(), DecodedTables::default());
        }
    }
