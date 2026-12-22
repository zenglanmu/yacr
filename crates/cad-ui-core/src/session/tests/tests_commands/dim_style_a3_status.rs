//! The stored-only DimStyle Batch A3 fields (Annotative, extension-line
//! linetypes and sub-units, `.ymodel` minor 75) projected verbatim in
//! `cad_status.dimStyles[]`.

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;

#[test]
fn dim_styles_project_the_batch_a3_fields_verbatim() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let mut builder = cad_db::DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(cad_db::Layer {
            id: cad_domain::LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let standard = cad_db::DimStyle::standard_metric(cad_domain::DimStyleId(0));
    let mut detail = standard.clone();
    detail.id = cad_domain::DimStyleId(1);
    detail.name = "Detail".into();
    detail.annotative = true;
    detail.ext_line1_linetype = "DASHED".into();
    detail.ext_line2_linetype = "ByLayer".into();
    detail.sub_units_factor = 10.0;
    detail.sub_unit_suffix = "cm".into();
    detail.alt_sub_units_factor = 25.4;
    detail.alt_sub_unit_suffix = "in".into();
    builder.insert_dim_style(standard).unwrap();
    builder.insert_dim_style(detail).unwrap();
    let drawing = builder.finish().expect("dimstyle fixture builds");
    {
        let mut controller = session.core.controller.borrow_mut();
        let document = controller.document_id;
        controller
            .application
            .workspace
            .documents
            .get_mut(&document)
            .expect("the session's document")
            .drawing = std::sync::Arc::new(drawing);
        controller.session.current_dim_style = "Detail".into();
    }
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.dim_styles.len(), 2, "one row per DIMSTYLE entry");
    let detail = &status.dim_styles[1];
    assert_eq!(detail.name, "Detail");
    assert!(detail.annotative);
    assert_eq!(detail.ext_line_linetype1, "DASHED");
    assert_eq!(detail.ext_line_linetype2, "ByLayer");
    assert_eq!(detail.sub_units_factor, 10.0);
    assert_eq!(detail.sub_unit_suffix, "cm");
    assert_eq!(detail.alt_sub_units_factor, 25.4);
    assert_eq!(detail.alt_sub_unit_suffix, "in");

    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["dimStyles"][1]["annotative"], true);
    assert_eq!(value["dimStyles"][1]["extLineLinetype1"], "DASHED");
    assert_eq!(value["dimStyles"][1]["extLineLinetype2"], "ByLayer");
    assert_eq!(value["dimStyles"][1]["subUnitsFactor"], 10.0);
    assert_eq!(value["dimStyles"][1]["subUnitSuffix"], "cm");
    assert_eq!(value["dimStyles"][1]["altSubUnitsFactor"], 25.4);
    assert_eq!(value["dimStyles"][1]["altSubUnitSuffix"], "in");

    // The untouched Standard row projects its pinned A3 defaults.
    let standard = &status.dim_styles[0];
    assert!(!standard.annotative);
    assert_eq!(standard.ext_line_linetype1, "ByBlock");
    assert_eq!(standard.ext_line_linetype2, "ByBlock");
    assert_eq!(standard.sub_units_factor, 100.0);
    assert_eq!(standard.sub_unit_suffix, "");
    assert_eq!(standard.alt_sub_units_factor, 100.0);
    assert_eq!(standard.alt_sub_unit_suffix, "");
}
