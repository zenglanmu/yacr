#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn no_document_answers_zero_identity_and_no_rows() {
    let page = QueryPage {
        request: page_request(0, 100),
        rows: Vec::new(),
        total: 0,
    };
    let value =
        serde_json::to_value(query_response(page, &BimSummary::default(), None)).expect("json");
    assert_eq!(value["databaseId"], 0);
    assert_eq!(value["total"], 0);
    assert_eq!(value["rows"], serde_json::json!([]));
    assert_eq!(value["summary"]["total"], 0);
    assert_eq!(value["summary"]["byCategory"], serde_json::json!([]));
}
#[test]
pub(crate) fn the_summary_block_rides_the_query_response() {
    let page = QueryPage {
        request: page_request(0, 1),
        rows: vec![wall_row()],
        total: 12,
    };
    let response = query_response(page, &component_summary(12), Some(DatabaseId(1)));
    assert_eq!(response.total, 12, "the outer total counts components");
    assert_eq!(
        response.summary.total, response.total,
        "the summary counts the same filtered set"
    );
    let value = serde_json::to_value(&response).expect("json");
    assert_eq!(
        value["summary"],
        serde_json::json!({
            "total": 12,
            "byCategory": [{ "key": "ifcwall", "name": "IfcWall", "count": 12 }],
            "byLevel": [{ "key": "level:ifc:doc:L1", "name": "Level 1", "count": 12 }],
            "byType": [],
            "byMaterial": [{ "key": "material:ifc:doc:M1", "name": "Concrete", "count": 7 }],
        })
    );
}
#[test]
pub(crate) fn a_zero_window_still_answers_the_matched_total_and_its_summary() {
    let page = QueryPage {
        request: page_request(0, 0),
        rows: Vec::new(),
        total: 12,
    };
    let value =
        serde_json::to_value(query_response(page, &component_summary(12), None)).expect("json");
    assert_eq!(value["limit"], 0);
    assert_eq!(value["rows"], serde_json::json!([]));
    assert_eq!(value["total"], 12, "limit=0 requests only the total");
    assert_eq!(value["summary"]["total"], 12);
    assert_eq!(value["summary"]["byCategory"][0]["count"], 12);
}
#[test]
pub(crate) fn the_backend_filter_is_built_without_guessing() {
    let request: BimQueryRequest = serde_json::from_value(serde_json::json!({
        "filter": {
            "categories": ["IfcWall"],
            "levels": ["Level 1"],
            "types": ["Basic Wall"],
            "materials": ["Concrete"],
            "property": {
                "pset": "Pset_WallCommon",
                "property": "IsExternal",
                "op": "eq",
                "value": { "kind": "integer", "value": 3 },
            },
            "evidence": "heuristic",
        },
        "offset": 4,
        "limit": 6,
    }))
    .expect("request");
    let filter = request.filter.to_filter().expect("filter");
    assert_eq!(filter.categories, vec!["IfcWall"]);
    assert_eq!(filter.levels, vec!["Level 1"]);
    assert_eq!(filter.types, vec!["Basic Wall"]);
    assert_eq!(filter.materials, vec!["Concrete"]);
    assert_eq!(filter.evidence, Some(BimEvidence::Heuristic));
    let property = filter.property.expect("property");
    assert_eq!(property.pset, "Pset_WallCommon");
    assert_eq!(property.property, "IsExternal");
    assert_eq!(property.op, BimPropertyOp::Eq);
    assert_eq!(property.value, BimScalar::Integer(3));
    assert_eq!(request.offset, 4);
    assert_eq!(request.limit, 6);
}
#[test]
pub(crate) fn a_property_value_round_trips_through_the_backend_value_types() {
    // The stored types are the source of the four wire kinds; this pins that a
    // value can be carried backend → wire → backend unchanged.
    let stored = [
        BimValue::Bool(true),
        BimValue::Integer(-7),
        BimValue::Real {
            value: 2.5,
            ifc_type: None,
            unit: None,
        },
        BimValue::Text("Concrete".into()),
    ];
    for value in stored {
        let scalar = BimScalar::from_value(&value).expect("a non-null value projects");
        let wire = match &scalar {
            BimScalar::Bool(value) => BimValueWire::Bool { value: *value },
            BimScalar::Integer(value) => BimValueWire::Integer { value: *value },
            BimScalar::Real(value) => BimValueWire::Real { value: value.get() },
            BimScalar::Text(value) => BimValueWire::Text {
                value: value.clone(),
            },
        };
        assert_eq!(wire.to_scalar().expect("scalar"), scalar);
    }
}
#[test]
pub(crate) fn the_property_summary_counts_the_declared_sets() {
    // `BimRow::property_summary` is one entry per set; the wire keeps order.
    let sets = [
        BimPropertySet {
            name: "Pset_WallCommon".into(),
            properties: vec![BimProperty {
                name: "IsExternal".into(),
                value: BimValue::Bool(true),
            }],
        },
        BimPropertySet {
            name: "Pset_Revit_Type".into(),
            properties: vec![],
        },
    ];
    let row = BimRow {
        property_summary: sets
            .iter()
            .map(|set| BimPropertyCount {
                name: set.name.clone(),
                count: set.properties.len(),
            })
            .collect(),
        ..wall_row()
    };
    let wire = BimRowWire::from_row(&row);
    assert_eq!(
        wire.property_summary,
        vec![
            BimPropertyCountWire {
                name: "Pset_WallCommon".into(),
                count: 1
            },
            BimPropertyCountWire {
                name: "Pset_Revit_Type".into(),
                count: 0
            },
        ]
    );
}
