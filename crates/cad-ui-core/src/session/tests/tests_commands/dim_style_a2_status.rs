//! The stored-only DimStyle Batch A2 fields (Alternate Units + Tolerances,
//! `.ymodel` minor 73) projected verbatim in `cad_status.dimStyles[]`.

use std::cell::RefCell;
use std::rc::Rc;

use super::super::super::*;
use super::super::test_support::*;

#[test]
fn dim_styles_project_the_batch_a2_fields_verbatim() {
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
    detail.display_alternate_units = true;
    detail.alt_unit_format = 3;
    detail.alt_decimals = 4;
    detail.alt_multiplier = 25.4;
    detail.alt_round = 0.25;
    detail.alt_post = "[]".into();
    detail.alt_zero_suppression = 12;
    detail.tolerance_generate = true;
    detail.tolerance_limits = false;
    detail.tolerance_decimals = 4;
    detail.tolerance_upper = 0.2;
    detail.tolerance_lower = 0.1;
    detail.tolerance_vertical = 2;
    detail.tolerance_zero_suppression = 15;
    detail.alt_tolerance_decimals = 4;
    detail.alt_tolerance_zero_suppression = 8;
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
    assert!(detail.display_alternate_units);
    assert_eq!(detail.alt_unit_format, 3);
    assert_eq!(detail.alt_decimals, 4);
    assert_eq!(detail.alt_multiplier, 25.4);
    assert_eq!(detail.alt_round, 0.25);
    assert_eq!(detail.alt_post, "[]");
    assert_eq!(detail.alt_zero_suppression, 12);
    assert!(detail.tolerance_generate);
    assert!(!detail.tolerance_limits);
    assert_eq!(detail.tolerance_decimals, 4);
    assert_eq!(detail.tolerance_upper, 0.2);
    assert_eq!(detail.tolerance_lower, 0.1);
    assert_eq!(detail.tolerance_vertical, 2);
    assert_eq!(detail.tolerance_zero_suppression, 15);
    assert_eq!(detail.alt_tolerance_decimals, 4);
    assert_eq!(detail.alt_tolerance_zero_suppression, 8);

    let value = serde_json::to_value(&status).unwrap();
    assert_eq!(value["dimStyles"][1]["displayAlternateUnits"], true);
    assert_eq!(value["dimStyles"][1]["altUnitFormat"], 3);
    assert_eq!(value["dimStyles"][1]["altDecimals"], 4);
    assert_eq!(value["dimStyles"][1]["altMultiplier"], 25.4);
    assert_eq!(value["dimStyles"][1]["altRound"], 0.25);
    assert_eq!(value["dimStyles"][1]["altPost"], "[]");
    assert_eq!(value["dimStyles"][1]["altZeroSuppression"], 12);
    assert_eq!(value["dimStyles"][1]["toleranceGenerate"], true);
    assert_eq!(value["dimStyles"][1]["toleranceLimits"], false);
    assert_eq!(value["dimStyles"][1]["toleranceDecimals"], 4);
    assert_eq!(value["dimStyles"][1]["toleranceUpper"], 0.2);
    assert_eq!(value["dimStyles"][1]["toleranceLower"], 0.1);
    assert_eq!(value["dimStyles"][1]["toleranceVertical"], 2);
    assert_eq!(value["dimStyles"][1]["toleranceZeroSuppression"], 15);
    assert_eq!(value["dimStyles"][1]["altToleranceDecimals"], 4);
    assert_eq!(value["dimStyles"][1]["altToleranceZeroSuppression"], 8);

    // The untouched Standard row projects its pinned metric A2 defaults.
    let standard = &status.dim_styles[0];
    assert!(!standard.display_alternate_units);
    assert_eq!(standard.alt_unit_format, 2);
    assert_eq!(standard.alt_decimals, 3);
    assert!((standard.alt_multiplier - 0.0394).abs() < 1e-12);
    assert_eq!(standard.alt_round, 0.0);
    assert_eq!(standard.alt_post, "");
    assert_eq!(standard.alt_zero_suppression, 0);
    assert!(!standard.tolerance_generate);
    assert!(!standard.tolerance_limits);
    assert_eq!(standard.tolerance_decimals, 2);
    assert_eq!(standard.tolerance_upper, 0.0);
    assert_eq!(standard.tolerance_lower, 0.0);
    assert_eq!(standard.tolerance_vertical, 1);
    assert_eq!(standard.tolerance_zero_suppression, 8);
    assert_eq!(standard.alt_tolerance_decimals, 3);
    assert_eq!(standard.alt_tolerance_zero_suppression, 0);
}
