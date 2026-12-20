#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::{DatabaseId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId};

fn layer(id: u128, name: &str) -> Layer {
    Layer {
        id: LayerId(id),
        name: name.into(),
        visible: true,
    }
}

fn line_entity(id: u128, layer_id: u128, y: f64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(layer_id),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 10.0,
                y,
                z: 0.0,
            },
            end: Point3 {
                x: 40.0,
                y,
                z: 0.0,
            },
        },
        draw_order: id as i64,
    }
}

fn two_layer_database() -> cad_db::DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder.insert_layer(layer(0, "0")).unwrap();
    builder.insert_layer(layer(1, "WALLS")).unwrap();
    builder.insert_layer(layer(2, "GRID")).unwrap();
    builder.insert_entity(line_entity(1, 1, 10.0)).unwrap();
    builder.insert_entity(line_entity(2, 2, 20.0)).unwrap();
    builder.finish().unwrap()
}

#[test]
pub(crate) fn layer_aware_collector_attaches_effective_layer_names() {
    let database = two_layer_database();
    let mut walls = lines(vec![paper(10.0, 10.0), paper(40.0, 10.0)]);
    walls.source.entity = EntityId(1);
    let mut grid = lines(vec![paper(10.0, 20.0), paper(40.0, 20.0)]);
    grid.source.entity = EntityId(2);
    let representation = representation(vec![walls, grid]);

    let document =
        build_vector_document_with_layers(&representation, &simple_page(), &database).unwrap();
    assert_eq!(document.paths.len(), 2);
    assert_eq!(document.paths[0].layer.as_deref(), Some("WALLS"));
    assert_eq!(document.paths[1].layer.as_deref(), Some("GRID"));

    // The same representation without the layer-aware entry point carries no
    // layer information and reproduces the historical layer-free document.
    let plain = build_vector_document(&representation, &simple_page()).unwrap();
    assert!(plain.paths.iter().all(|path| path.layer.is_none()));
}

#[test]
pub(crate) fn pdf_with_layer_information_emits_ocg_objects_and_bdc_wrappers() {
    let database = two_layer_database();
    let mut walls = lines(vec![paper(10.0, 10.0), paper(40.0, 10.0)]);
    walls.source.entity = EntityId(1);
    let mut grid = lines(vec![paper(10.0, 20.0), paper(40.0, 20.0)]);
    grid.source.entity = EntityId(2);
    let representation = representation(vec![walls, grid]);
    let document =
        build_vector_document_with_layers(&representation, &simple_page(), &database).unwrap();
    let text = String::from_utf8_lossy(&render_pdf(&document).unwrap()).into_owned();

    assert!(text.starts_with("%PDF-1.5\n"), "{text}");
    assert!(text.contains("/OCProperties"), "{text}");
    assert!(text.contains("/OCGs ["), "{text}");
    assert!(text.contains("/Type /OCG /Name (WALLS)"), "{text}");
    assert!(text.contains("/Type /OCG /Name (GRID)"), "{text}");
    assert!(
        text.contains("/Properties << /L0 "),
        "the page resources map the property names to the OCGs: {text}"
    );
    assert!(text.contains("/L1 "), "{text}");
    // One BDC/EMC wrapper per layered path, in first-use order: WALLS is first,
    // GRID is second, and the resource names are the same /L0 and /L1.
    assert!(text.contains("/OC /L0 BDC\n"), "{text}");
    assert!(text.contains("/OC /L1 BDC\n"), "{text}");
    assert_eq!(text.matches("/OC /L0 BDC\n").count(), 1, "{text}");
    assert_eq!(text.matches("/OC /L1 BDC\n").count(), 1, "{text}");
    assert_eq!(text.matches("\nEMC\n").count(), 2, "{text}");
    let l0 = text.find("/OC /L0 BDC\n").unwrap();
    let l1 = text.find("/OC /L1 BDC\n").unwrap();
    assert!(l0 < l1, "layers keep their first-use order: {text}");
}

#[test]
pub(crate) fn pdf_without_layer_information_stays_pdf_1_4_and_has_no_ocg() {
    // The normal documented plot path: collector without layer info, even when
    // the drawing really has layers. No `/OCProperties`, no OCG object, no BDC.
    let database = two_layer_database();
    let mut walls = lines(vec![paper(10.0, 10.0), paper(40.0, 10.0)]);
    walls.source.entity = EntityId(1);
    let representation = representation(vec![walls]);
    let document = build_vector_document(&representation, &simple_page()).unwrap();
    assert!(document.paths.iter().all(|path| path.layer.is_none()));
    let text = String::from_utf8_lossy(&render_pdf(&document).unwrap()).into_owned();
    assert!(text.starts_with("%PDF-1.4\n"), "{text}");
    assert!(!text.contains("/OCProperties"), "{text}");
    assert!(!text.contains("/Type /OCG"), "{text}");
    assert!(!text.contains(" BDC\n"), "{text}");

    // And with no file-layer preference in play the SVG ignores layer names
    // entirely: a layered document renders the same SVG as its plain twin.
    let layered =
        build_vector_document_with_layers(&representation, &simple_page(), &database).unwrap();
    assert_eq!(render_svg(&document).unwrap(), render_svg(&layered).unwrap());
}

#[test]
pub(crate) fn pdf_layer_names_are_escaped_and_non_ascii_names_use_utf16be() {
    let page = VectorPage::from_plot_page(&simple_page()).unwrap();
    let mut document = VectorDocument::empty(&page);
    document
        .paths
        .push(
            VectorPath::polyline(vec![[0.0, 0.0], [10.0, 0.0]], [0.0, 0.0, 0.0], 0.25, 1.0)
                .with_layer("A (B)\\C"),
        );
    document
        .paths
        .push(
            VectorPath::polyline(vec![[0.0, 5.0], [10.0, 5.0]], [0.0, 0.0, 0.0], 0.25, 1.0)
                .with_layer("墙体"),
        );
    let text = String::from_utf8_lossy(&render_pdf(&document).unwrap()).into_owned();
    assert!(text.contains("/Type /OCG /Name (A \\(B\\)\\\\C)"), "{text}");
    assert!(
        text.contains("/Type /OCG /Name <FEFF58994F53>"),
        "non-ASCII layer names are UTF-16BE text strings: {text}"
    );
    assert!(text.contains("/OC /L0 BDC\n"), "{text}");
    assert!(text.contains("/OC /L1 BDC\n"), "{text}");
}

#[test]
pub(crate) fn repeated_layer_paths_share_one_ocg_and_an_empty_layer_name_is_refused() {
    let page = VectorPage::from_plot_page(&simple_page()).unwrap();
    let mut document = VectorDocument::empty(&page);
    for y in [0.0, 5.0, 10.0] {
        document.paths.push(
            VectorPath::polyline(vec![[0.0, y], [10.0, y]], [0.0, 0.0, 0.0], 0.25, 1.0)
                .with_layer("WALLS"),
        );
    }
    let text = String::from_utf8_lossy(&render_pdf(&document).unwrap()).into_owned();
    assert_eq!(
        text.matches("/Type /OCG /Name (WALLS)").count(),
        1,
        "one OCG per distinct layer name: {text}"
    );
    assert_eq!(text.matches("/OC /L0 BDC\n").count(), 3, "{text}");
    assert_eq!(text.matches("\nEMC\n").count(), 3, "{text}");

    let mut invalid = VectorDocument::empty(&page);
    invalid
        .paths
        .push(VectorPath::polyline(vec![[0.0, 0.0], [1.0, 0.0]], [0.0, 0.0, 0.0], 0.25, 1.0));
    invalid.paths[0].layer = Some(String::new());
    let error = render_pdf(&invalid).unwrap_err();
    assert!(
        error.to_string().contains("empty layer name"),
        "an empty layer name is an invalid document: {error}"
    );
}
