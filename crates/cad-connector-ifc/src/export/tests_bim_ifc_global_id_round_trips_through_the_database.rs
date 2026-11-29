#![allow(unused_imports, unused_macros)]
use super::*;

/// The element's GlobalId is the source's, not a derived one: IFC → ymodel →
/// IFC keeps the identity (ADR-0042 D10).
#[test]
pub(crate) fn ifc_global_id_round_trips_through_the_database() {
    let output = export(&default_bim_database(), &exporter());
    let text = text(&output);
    assert!(
        text.contains(&format!("IFCWALL('{FIXTURE_WALL_GLOBAL_ID}'")),
        "the wall is written with the source GlobalId:\n{text}"
    );
    assert!(!output
        .report
        .entries
        .iter()
        .any(|entry| entry.code == GLOBAL_ID_INVALID || entry.code == GLOBAL_ID_COLLISION));
    // The two storeys keep theirs too.
    assert!(text.contains("IFCBUILDINGSTOREY('2O2Fr$t4X7Zf8NOew3FLSH'"));
    assert!(text.contains("IFCBUILDINGSTOREY('2O2Fr$t4X7Zf8NOew3FLSI'"));

    // And the pinned reader puts the same GlobalId back into `bim.source.id`,
    // so a second export would write it again unchanged (self-consistency
    // only: no vendor checker ran).
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(2),
        bytes: Arc::from(output.bytes.clone().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    let drawing = crate::IfcImporter::new()
        .import(&request, &|| false)
        .expect("the written IFC4 bytes are readable by the pinned reader");
    assert!(
        drawing
            .database
            .bim_elements()
            .values()
            .any(|element| element.source.id.as_deref() == Some(FIXTURE_WALL_GLOBAL_ID)),
        "the reader recovers the wall's GlobalId as its BIM source id"
    );
}
/// An invalid source GlobalId is never written; the deterministic mesh id is,
/// and the fallback is reported.
#[test]
pub(crate) fn an_invalid_source_global_id_falls_back_and_reports() {
    let mut element = wall();
    element.source.id = Some("not-a-global-id".into());
    let database = bim_database(definitions(), element, slab());
    let out = export(&database, &exporter());
    let text = text(&out);
    assert!(!text.contains("not-a-global-id"));
    let derived = mesh_global_id(ObjectId(1));
    assert!(
        text.contains(&format!("IFCWALL('{}'", derived.encode())),
        "the derived GlobalId is written instead"
    );
    let entry = out
        .report
        .entries
        .iter()
        .find(|entry| entry.code == GLOBAL_ID_INVALID)
        .expect("the invalid source id is reported");
    assert_eq!(entry.status, SupportStatus::Partial);
    assert!(matches!(out.report.completeness, Completeness::Partial(_)));
}
/// Two rows claiming one source GlobalId cannot both write it: the second
/// falls back and the collision is reported.
#[test]
pub(crate) fn a_duplicate_source_global_id_falls_back_and_reports() {
    let mut element = wall();
    let mut other = slab();
    element.source.id = Some(FIXTURE_WALL_GLOBAL_ID.into());
    other.source.id = Some(FIXTURE_WALL_GLOBAL_ID.into());
    let database = bim_database(definitions(), element, other);

    let out = export(&database, &exporter());
    let text = text(&out);
    assert_eq!(
        text.matches(FIXTURE_WALL_GLOBAL_ID).count(),
        1,
        "one record keeps the source id"
    );
    let entry = out
        .report
        .entries
        .iter()
        .find(|entry| entry.code == GLOBAL_ID_COLLISION)
        .expect("the collision is reported");
    assert_eq!(entry.status, SupportStatus::Partial);
    assert_eq!(out.report.counts.exact, 2, "both meshes are still written");
}
/// Heuristic property sets are not written by default (an IFC file cannot say
/// "unverified"); the explicit policy includes them.
#[test]
pub(crate) fn a_heuristic_pset_is_skipped_by_default_and_included_on_request() {
    let mut element = wall();
    element.evidence = BimEvidence::Heuristic;
    let database = bim_database(definitions(), element, slab());

    let default = export(&database, &exporter());
    let default_text = text(&default);
    assert!(
        !default_text.contains("IFCPROPERTYSET"),
        "a heuristic set must not be written by default"
    );
    let entry = default
        .report
        .entries
        .iter()
        .find(|entry| entry.code == UNVERIFIED_SKIPPED)
        .expect("the skip is reported");
    assert_eq!(entry.status, SupportStatus::Partial);

    let included = export(
        &database,
        &exporter().with_bim_policy(BimExportPolicy {
            include_unverified: true,
        }),
    );
    let included_text = text(&included);
    assert!(included_text.contains("IFCPROPERTYSET"));
    assert!(!included
        .report
        .entries
        .iter()
        .any(|entry| entry.code == UNVERIFIED_SKIPPED));
}
/// A type whose category is outside the derived-type table is skipped, never
/// given an invented class: the element is still written exactly.
#[test]
pub(crate) fn a_derived_type_class_outside_the_whitelist_is_skipped_not_faked() {
    let mut types = BimDefinitions::new();
    for row in &definitions() {
        match row {
            BimDefinition::Type { .. } => {}
            other => types.insert(other.clone()).unwrap(),
        }
    }
    types
        .insert(BimDefinition::Type {
            id: "type:ifc:doc:1".into(),
            name: "Proxy type".into(),
            class: None,
            category: Some("IfcBuildingElementProxy".into()),
            psets: Vec::new(),
            source: bim_source(Some(FIXTURE_DOCUMENT_ID), None),
            evidence: BimEvidence::Declared,
        })
        .unwrap();

    let database = bim_database(types, wall(), slab());
    let output = export(&database, &exporter());
    let text = text(&output);
    assert!(text.contains("IFCWALL("), "the element keeps its category");
    assert!(
        !text.contains("IFCTYPE") && !text.contains("IFCRELDEFINESBYTYPE"),
        "no type may be invented for an out-of-table category"
    );
    let entry = output
        .report
        .entries
        .iter()
        .find(|entry| entry.code == TYPE_NOT_WRITTEN)
        .expect("the skipped type is reported");
    assert_eq!(entry.status, SupportStatus::Partial);
}
/// A declared class that does not match the category is a skip, not a
/// substitution.
#[test]
pub(crate) fn an_inconsistent_declared_type_class_is_skipped_not_replaced() {
    let mut types = BimDefinitions::new();
    for row in &definitions() {
        match row {
            BimDefinition::Type { .. } => {}
            other => types.insert(other.clone()).unwrap(),
        }
    }
    types
        .insert(BimDefinition::Type {
            id: "type:ifc:doc:1".into(),
            name: "Slab typed as a wall".into(),
            class: Some("IfcWallType".into()),
            category: Some("IfcSlab".into()),
            psets: Vec::new(),
            source: bim_source(Some(FIXTURE_DOCUMENT_ID), None),
            evidence: BimEvidence::Declared,
        })
        .unwrap();

    let database = bim_database(types, wall(), slab());
    let output = export(&database, &exporter());
    let text = text(&output);
    assert!(text.contains("IFCWALL("));
    assert!(!text.contains("IFCSLABTYPE"));
    assert!(!text.contains("IFCWALLTYPE"));
    assert_eq!(
        output
            .report
            .entries
            .iter()
            .filter(|entry| entry.code == TYPE_NOT_WRITTEN)
            .count(),
        1
    );
}
/// An element naming a storey that is not a level definition stays in the
/// building, reported, never in a storey that was not written. (A validated
/// database cannot hold a dangling reference, so this pins the resolution
/// branch directly.)
#[test]
pub(crate) fn an_unresolved_storey_leaves_the_element_in_the_building() {
    let building = stable_global_id("yacr/building", 0);
    let storeys = Storeys::new();
    let mut counts = Counts::default();
    let container = storey_container(
        Some("level:ifc:doc:missing"),
        &storeys,
        &building,
        &mut counts,
    );
    assert_eq!(container, ObjectRef::Guid(building.encode()));
    assert_eq!(counts.storeys, 1);
    let entries = counts.entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].code, STOREY_NOT_WRITTEN);

    // A resolved level is used, and nothing is reported.
    let mut storeys = Storeys::new();
    let storey = stable_global_id("yacr/bim/storey", 1);
    storeys.insert("level:ifc:doc:0".into(), storey);
    let mut counts = Counts::default();
    let container = storey_container(Some("level:ifc:doc:0"), &storeys, &building, &mut counts);
    assert_eq!(container, ObjectRef::Guid(storey.encode()));
    assert!(counts.entries().is_empty());

    // An element with no level at all is in the building without a report.
    let mut counts = Counts::default();
    let container = storey_container(None, &storeys, &building, &mut counts);
    assert_eq!(container, ObjectRef::Guid(building.encode()));
    assert!(counts.entries().is_empty());
}
/// A category outside the declared table falls back to the proxy and says so.
#[test]
pub(crate) fn an_unknown_category_falls_back_to_proxy_and_reports() {
    let mut element = wall();
    element.category = Some("IfcNotARealClass".into());
    let database = bim_database(definitions(), element, slab());
    let out = export(&database, &exporter());
    let text = text(&out);
    assert!(text.contains("IFCBUILDINGELEMENTPROXY"));
    assert!(!text.contains("IFCNOTAREALCLASS"));
    let entry = out
        .report
        .entries
        .iter()
        .find(|entry| entry.code == CATEGORY_NOT_WRITTEN)
        .expect("the fallback is reported");
    assert_eq!(entry.status, SupportStatus::Partial);
}
/// Units are converted, never relabelled: 10 ft is 3.048 m; a unit this
/// writer cannot convert is not written at all.
#[test]
pub(crate) fn a_real_value_converts_its_unit_and_refuses_an_unknown_one() {
    let mut counts = Counts::default();
    let converted = real_value(10.0, Some("IfcLengthMeasure"), Some("ft"), &mut counts)
        .expect("feet are convertible");
    match converted {
        PropertyValue::Measure {
            measure_type,
            value,
            ..
        } => {
            assert_eq!(measure_type, "IfcLengthMeasure");
            assert!((value - 3.048).abs() < 1e-12, "{value}");
        }
        other => panic!("expected a length measure, got {other:?}"),
    }
    assert_eq!(counts.properties, 0);

    let unknown = real_value(5.0, Some("IfcForceMeasure"), Some("kN"), &mut counts);
    assert!(unknown.is_none(), "an unconvertible unit is not written");
    assert_eq!(counts.properties, 1);

    // A positive measure with a non-positive value keeps the number but loses
    // the measure type, and says so.
    let negative = real_value(-2.0, Some("IfcPositiveLengthMeasure"), None, &mut counts);
    assert!(matches!(negative, Some(PropertyValue::Real(value)) if value == -2.0));
    assert_eq!(counts.properties, 2);
}
/// A null property is not invented into `$`: it is skipped and counted, and a
/// set left empty is not written.
#[test]
pub(crate) fn a_null_property_is_skipped_and_reported() {
    let mut counts = Counts::default();
    let sets = convert_psets(
        &[BimPropertySet {
            name: "Pset_NullOnly".into(),
            properties: vec![BimProperty {
                name: "Empty".into(),
                value: BimValue::Null,
            }],
        }],
        BimEvidence::Declared,
        BimExportPolicy::default(),
        &mut counts,
    );
    assert!(sets.is_empty(), "an empty property set is not written");
    assert_eq!(counts.properties, 1);
    let entries = counts.entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].code, PROPERTY_NOT_WRITTEN);
}
/// The writable tables are internally consistent: every category is a canonical
/// `Ifc*` token, every type row points at a declared category, and the type
/// derivation is one-to-one for a category.
#[test]
pub(crate) fn every_writable_category_is_canonical_and_has_a_known_shape() {
    for category in BIM_CATEGORIES {
        assert!(category.starts_with("Ifc"), "{category}");
        assert_eq!(
            category_token(&category.to_ascii_uppercase()),
            Some(*category)
        );
    }
    for (type_class, category) in BIM_TYPE_CLASSES {
        assert!(category_token(category).is_some(), "{category}");
        assert_eq!(type_class_for(category), Some(*type_class));
    }
    assert!(BIM_CATEGORIES.contains(&"IfcSpace"));
}
