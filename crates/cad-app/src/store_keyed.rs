
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{VendorRecord, VendorSource, VendorXData};

    fn record(handle: u64) -> VendorRecord {
        VendorRecord {
            class_name: "TCH_WALL".to_string(),
            handle,
            dwg_version: 1027,
            source: VendorSource::UnknownEntity,
            main: vec![0x06],
            main_bits: 8,
            text: Vec::new(),
            text_bits: 0,
            handle_stream: Vec::new(),
            handle_bits: 0,
            main_skip_bits: 0,
            text_skip_bits: 0,
            handle_skip_bits: 0,
            references: Vec::new(),
            xdata: Vec::new(),
        }
    }

    #[test]
    fn the_store_is_keyed_by_source_handle_and_keeps_the_pass_revision() {
        let store = VendorRepresentationStore::new(
            7,
            vec![VendorEntityPrimitives {
                handle: 0x2c,
                primitives: vec![VendorPrimitive::Lines(vec![
                    Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    Point3 {
                        x: 1.0,
                        y: 0.0,
                        z: 0.0,
                    },
                ])],
            }],
        );
        assert_eq!(store.revision(), 7);
        assert_eq!(store.primitive_count(), 1);
        assert_eq!(store.for_source_handle("2C").map(|p| p.len()), Some(1));
        assert_eq!(store.for_source_handle("0x2c").map(|p| p.len()), Some(1));
        assert_eq!(store.for_source_handle("2D"), None);
    }

    #[test]
    #[ignore]
    fn write_real_fixture_records_frame() {
        let Ok(path) = std::env::var("YACR_TEST_DWG") else {
            return;
        };
        use cad_connector_acadrust::Importer as _;
        let bytes = std::fs::read(path).expect("read fixture");
        let request = cad_connector_acadrust::ImportRequest {
            document: cad_domain::DocumentId(1),
            database: cad_domain::DatabaseId(1),
            bytes: std::sync::Arc::from(bytes),
            limits: cad_connector_acadrust::ImportLimits::default(),
            generation: 0,
            xref: None,
        };
        let drawing = cad_connector_acadrust::AcadrustImporter::new()
            .import(&request, &|| false)
            .expect("import");
        let frame = encode_records_frame(1, 1, &drawing.vendor_records).expect("frame");
        let candidates = [
            std::path::PathBuf::from("/tmp/yacr-vendor-frame.bin"),
            std::env::temp_dir().join("yacr-vendor-frame.bin"),
        ];
        let written = candidates
            .iter()
            .find(|candidate| std::fs::write(candidate, &frame).is_ok());
        eprintln!(
            "vendor records={} frame_bytes={} written={:?}",
            drawing.vendor_records.len(),
            frame.len(),
            written
        );
    }

    #[test]
    fn a_records_frame_is_the_stable_v3_header() {
        let frame = encode_records_frame(3, 3, &[record(0x2c)]).expect("encodes");
        assert_eq!(&frame[0..4], &RECORDS_MAGIC.to_le_bytes());
        assert_eq!(&frame[4..8], &VENDOR_ABI_VERSION.to_le_bytes());
        assert_eq!(&frame[8..16], &3u64.to_le_bytes());
        assert_eq!(&frame[16..24], &3u64.to_le_bytes());
        assert_eq!(&frame[24..28], &1u32.to_le_bytes());
    }

    #[test]
    fn xdata_is_an_optional_trailer_after_the_records() {
        let plain = record(0x2c);
        let plain_frame =
            encode_records_frame(3, 3, std::slice::from_ref(&plain)).expect("plain frame");
        assert!(!plain_frame
            .windows(4)
            .any(|window| window == RECORDS_XDATA_MAGIC.to_le_bytes()));

        let mut tagged = plain;
        tagged.xdata = vec![VendorXData {
            application: "PIPE-SERIAL".to_string(),
            strings: vec!["7".to_string()],
        }];
        let frame = encode_records_frame(3, 3, &[tagged]).expect("tagged frame");
        assert_eq!(&frame[..plain_frame.len()], &plain_frame[..]);
        assert_eq!(&frame[4..8], &VENDOR_ABI_VERSION.to_le_bytes());
        let trailer = &frame[plain_frame.len()..];
        assert_eq!(&trailer[0..4], &RECORDS_XDATA_MAGIC.to_le_bytes());
        assert_eq!(&trailer[4..8], &VENDOR_ABI_VERSION.to_le_bytes());
        assert_eq!(&trailer[8..12], &1u32.to_le_bytes());
        assert_eq!(&trailer[12..20], &0x2cu64.to_le_bytes());
        assert_eq!(&trailer[20..24], &1u32.to_le_bytes());
        assert_eq!(&trailer[24..28], &11u32.to_le_bytes());
        assert_eq!(&trailer[28..39], b"PIPE-SERIAL");
        assert_eq!(&trailer[39..43], &1u32.to_le_bytes());
        assert_eq!(&trailer[43..47], &1u32.to_le_bytes());
        assert_eq!(&trailer[47..48], b"7");
        assert_eq!(trailer.len(), 48);
    }

    /// The host publishes the mode-selected snapshot (`plan` in 2D, the
    /// high-revision `spatial` store in 3D) and picking reads that same
    /// snapshot. A ray at the spatial wall's world height hits through the
    /// spatial geometry and misses through the flat plan geometry — proving 3D
    /// picking follows the selected 3D snapshot instead of the plan cache.
    #[test]
    fn spatial_snapshot_drives_picking_at_world_height() {
        use crate::picking::pick_ray_with_vendor;
        use crate::vendor::{VendorEntityPrimitives, VendorPrimitive, VendorRepresentationStore};
        use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
        use cad_domain::{
            DatabaseId, DocumentId, EntityId, LayerId, ObjectId, Revision, SemanticGeometry,
            SpaceId,
        };

        let mut building = DrawingDatabaseBuilder::new(DatabaseId(1));
        building
            .insert_layer(Layer {
                id: LayerId(0),
                name: "0".into(),
                visible: true,
            })
            .unwrap();
        building
            .insert_entity(DbEntity {
                object: DbObject {
                    id: ObjectId(1),
                    type_key: "AcDbEntity".into(),
                    revision: Revision(0),
                    source_handle: Some("2C".into()),
                },
                id: EntityId(1),
                layer: LayerId(0),
                space: SpaceId::Model,
                geometry: SemanticGeometry::Opaque {
                    type_key: "TCH_WALL".into(),
                    version: 0,
                    payload: Vec::new(),
                },
                draw_order: 0,
            })
            .unwrap();
        let database = building.finish().unwrap();
        let document = DocumentId(1);
        let options = cad_spatial::PickOptions::new(0.05).unwrap();
        let vertical = |z: f64| {
            VendorPrimitive::Lines(vec![
                Point3 { x: 0.0, y: -1.0, z },
                Point3 { x: 0.0, y: 1.0, z },
            ])
        };
        let store = |revision: u64, z: f64| {
            VendorRepresentationStore::new(
                revision,
                vec![VendorEntityPrimitives {
                    handle: 0x2c,
                    primitives: vec![vertical(z)],
                }],
            )
        };
        let plan = store(7, 0.0);
        let spatial = store(7 | (1u64 << 63), 3000.0);
        let ray = |z: f64| cad_domain::Ray3 {
            origin: Point3 { x: 0.0, y: 0.0, z },
            direction: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        };
        let plan_ray = ray(0.0);
        let spatial_ray = ray(3000.0);
        let hit = |store: &VendorRepresentationStore, ray: &cad_domain::Ray3| {
            pick_ray_with_vendor(&database, document, ray, &options, Some(store))
                .unwrap()
                .hit
                .map(|hit| hit.source.entity)
        };

        assert_eq!(
            hit(&plan, &plan_ray),
            Some(EntityId(1)),
            "2D picks the plan snapshot"
        );
        assert_eq!(
            hit(&plan, &spatial_ray),
            None,
            "the plan primitive is flat at z=0 and does not reach the 3D height"
        );
        assert_eq!(
            hit(&spatial, &spatial_ray),
            Some(EntityId(1)),
            "3D picks through the spatial snapshot at the wall's world height"
        );
        assert_eq!(
            hit(&spatial, &plan_ray),
            None,
            "the spatial snapshot does not fall back to the flat plan primitive"
        );
    }
}
