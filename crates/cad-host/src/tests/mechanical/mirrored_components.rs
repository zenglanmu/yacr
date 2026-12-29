
#[test]
pub(crate) fn mirrored_components_are_derived_from_the_insert_transform_determinant() {
    use cad_db::BlockDefinition;
    use cad_domain::{BlockId, Transform3, WorldAxis};

    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".to_string(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_block(BlockDefinition {
            id: BlockId(20),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .expect("block");
    builder
        .set_block_metadata(BlockId(20), "Bracket", Point3::default())
        .expect("metadata");
    let placements = [
        (10u128, Transform3::identity()),
        (11, Transform3::reflection_axis(WorldAxis::X)),
        (
            12,
            Transform3::rotation_axis(WorldAxis::Z, std::f64::consts::FRAC_PI_2, Point3::default()),
        ),
        (
            13,
            Transform3::reflection_axis(WorldAxis::Y).matrix_mul(&Transform3::translation(
                Point3 {
                    x: 2.0,
                    y: -3.0,
                    z: 1.0,
                },
            )),
        ),
        (
            14,
            Transform3::scale(2.0).matrix_mul(&Transform3::translation(Point3 {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            })),
        ),
    ];
    for (id, transform) in placements {
        assert_eq!(
            transform.matrix[3],
            [0.0, 0.0, 0.0, 1.0],
            "fixture transforms are affine"
        );
        builder
            .insert_entity(DbEntity {
                space: SpaceId::Model,
                geometry: SemanticGeometry::Insert {
                    block: BlockId(20),
                    transform,
                    attributes: Vec::new(),
                },
                ..line_entity(id)
            })
            .expect("insert");
    }
    let database = builder.finish().expect("assembly database");
    let core = core();
    {
        let mut controller = core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("document")
            .drawing = Arc::new(database);
    }
    let tree = core.mechanical_tree();
    assert_eq!(tree.total, 5, "five model-space components");
    let components: Vec<_> = tree
        .rows
        .iter()
        .map(|row| {
            assert_eq!(row.kind, "component");
            assert_eq!(row.token, "Bracket");
            assert_eq!(row.status, "ready");
            (row.id, row.mirrored)
        })
        .collect();
    assert_eq!(
        components,
        vec![
            (10, false),
            (11, true),
            (12, false),
            (13, true),
            (14, false),
        ],
        "only orientation-reversing placements are mirrored"
    );
}
