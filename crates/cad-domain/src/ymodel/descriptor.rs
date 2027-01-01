//! The class registry: which element classes exist and which fields their
//! payload carries (ADR-0037 D4, D10).
//!
//! The format rules this module enforces:
//!
//! 1. **The descriptor decides the on-disk field set.** An element payload in
//!    `elements/<model>-<shard>.json` is a JSON object with a `class` key and
//!    exactly the fields named here. [`super::payload`] is the Rust view of the
//!    same field set, and its tests assert the two agree field by field, so a
//!    field added to one without the other fails.
//! 2. **A class id and a type key are file-format constants.** They are never
//!    renumbered and never reused: an ordinal is assigned once, in
//!    [`crate::SemanticGeometry`] declaration order, and a retired class leaves
//!    its ordinal unused. `type_key` is the human-facing name written into the
//!    payload (`"cad:Line"`, …).
//! 3. **Nested shapes are owned by their codecs, not by this table.** A field of
//!    kind [`FieldKind::Point3`] or [`FieldKind::DimensionDefinition`] is one
//!    JSON value whose internal shape `super::payload` defines; the registry
//!    names the value, it does not expand it. That is why the kind list contains
//!    no `I16`/`I32`: no *top-level* element field is one. `U64` exists for a
//!    point-cloud's `point_count`, which can exceed a `u32`.
//!
//! Two schema ids are in use:
//!
//! * [`GEOMETRY_SCHEMA`] — the semantic geometry classes of
//!   [`crate::SemanticGeometry`] (one class per variant, 21 of them).
//! * [`ELEMENT_SCHEMA`] — the element envelope the database owns
//!   ([`CadElement`]). `cad-db` encodes it; this registry is only the shared
//!   contract, so its field list is exactly what `cad-db`'s entity row plus its
//!   render-attribute carrier hold.
//!
//! `cad:Opaque` is a regular geometry class (it is a [`crate::SemanticGeometry`]
//! variant). It is how a source object this build does not model is preserved
//! verbatim (D10: undeclared classes are a Phase-4 concern, never a silent
//! drop).

#![allow(unused_imports, unused_macros)]
use crate::ymodel::id::IdKind;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SemanticGeometry;
    use std::collections::BTreeSet;

    /// The class each variant persists as. The exhaustive `match` is the
    /// compile-time guard: adding a `SemanticGeometry` variant without a
    /// descriptor stops this test module from building.
    fn type_key_of(geometry: &SemanticGeometry) -> &'static str {
        match geometry {
            SemanticGeometry::Line { .. } => "cad:Line",
            SemanticGeometry::Polyline { .. } => "cad:Polyline",
            SemanticGeometry::Circle { .. } => "cad:Circle",
            SemanticGeometry::Arc { .. } => "cad:Arc",
            SemanticGeometry::Ellipse { .. } => "cad:Ellipse",
            SemanticGeometry::Spline { .. } => "cad:Spline",
            SemanticGeometry::Point(_) => "cad:Point",
            SemanticGeometry::Mesh(_) => "cad:Mesh",
            SemanticGeometry::Body3d(_) => "cad:Body3d",
            SemanticGeometry::Insert { .. } => "cad:Insert",
            SemanticGeometry::Text { .. } => "cad:Text",
            SemanticGeometry::Shape { .. } => "cad:Shape",
            SemanticGeometry::Opaque { .. } => "cad:Opaque",
            SemanticGeometry::Compound(_) => "cad:Compound",
            SemanticGeometry::Dimension(_) => "cad:Dimension",
            SemanticGeometry::Hatch(_) => "cad:Hatch",
            SemanticGeometry::MultiLeader(_) => "cad:MultiLeader",
            SemanticGeometry::Table(_) => "cad:Table",
            SemanticGeometry::Image { .. } => "cad:Image",
            SemanticGeometry::Mask { .. } => "cad:Mask",
            SemanticGeometry::AttributeDefinition(_) => "cad:AttributeDefinition",
            SemanticGeometry::PointCloud { .. } => "cad:PointCloud",
        }
    }

    fn sample_for(type_key: &'static str) -> SemanticGeometry {
        use crate::{Body3d, BodyDisplay, BodyExact, BodyKind, Mesh, Point3, Precision};
        let p = |x: f64| Point3 { x, y: 0.0, z: 0.0 };
        let mesh = Mesh::default();
        match type_key {
            "cad:Line" => SemanticGeometry::Line {
                start: p(0.0),
                end: p(1.0),
            },
            "cad:Polyline" => SemanticGeometry::Polyline {
                points: vec![p(0.0), p(1.0)],
                bulges: vec![0.0],
                closed: false,
                width: 0.0,
            },
            "cad:Circle" => SemanticGeometry::Circle {
                center: p(0.0),
                normal: p(0.0),
                radius: 1.0,
            },
            "cad:Arc" => SemanticGeometry::Arc {
                center: p(0.0),
                normal: p(0.0),
                radius: 1.0,
                start: 0.0,
                sweep: 1.0,
            },
            "cad:Ellipse" => SemanticGeometry::Ellipse {
                center: p(0.0),
                normal: p(0.0),
                major_axis: p(1.0),
                ratio: 0.5,
                start: 0.0,
                sweep: 1.0,
            },
            "cad:Spline" => SemanticGeometry::Spline {
                degree: 3,
                knots: Vec::new(),
                control_points: vec![p(0.0)],
                weights: Vec::new(),
                closed: false,
            },
            "cad:Point" => SemanticGeometry::Point(p(0.0)),
            "cad:Mesh" => SemanticGeometry::Mesh(mesh),
            "cad:Body3d" => SemanticGeometry::Body3d(Box::new(Body3d {
                kind: BodyKind::Unknown,
                exact: BodyExact::Unavailable {
                    reason: "not modelled".into(),
                },
                display: BodyDisplay {
                    mesh,
                    edges: Vec::new(),
                    tolerance: None,
                    precision: Precision::Unknown,
                    completeness: crate::Completeness::Unverified,
                },
            })),
            "cad:Insert" => SemanticGeometry::Insert {
                block: crate::BlockId(1),
                transform: crate::Transform3::identity(),
                attributes: Vec::new(),
            },
            "cad:Text" => SemanticGeometry::Text {
                text: String::new(),
                position: p(0.0),
                style: crate::StyleId(1),
                height: 1.0,
                rotation: 0.0,
                font: None,
                h_align: crate::TextAlignH::Left,
                v_align: crate::TextAlignV::Baseline,
                wrap_width: None,
                width_factor: 1.0,
                line_spacing: crate::TextLineSpacing::default(),
                mirrored: false,
            },
            "cad:Shape" => SemanticGeometry::Shape {
                shape_name: "BOX".into(),
                code: 1,
                position: p(0.0),
                size: 1.0,
                rotation: 0.0,
                font: None,
            },
            "cad:Opaque" => SemanticGeometry::Opaque {
                type_key: "AcDbOther".into(),
                version: 1,
                payload: vec![0, 1, 255],
            },
            "cad:Compound" => SemanticGeometry::Compound(Vec::new()),
            "cad:Image" => SemanticGeometry::Image {
                origin: p(0.0),
                u: p(1.0),
                v: p(1.0),
                pixels: [1.0, 1.0],
                file: None,
                clip: None,
                visible: true,
                adjust: crate::ImageAdjust::default(),
            },
            "cad:Mask" => SemanticGeometry::Mask {
                boundary: vec![p(0.0), p(1.0), p(2.0)],
                inverted: false,
            },
            "cad:AttributeDefinition" => {
                SemanticGeometry::AttributeDefinition(Box::new(crate::AttributeDefinition {
                    tag: "TAG".into(),
                    prompt: "Prompt".into(),
                    default_value: "Default".into(),
                    flags: crate::AttributeFlags::default(),
                    order: 0,
                    text: crate::AttributeText::default(),
                    single_line_value: None,
                    source_handle: None,
                }))
            }
            "cad:PointCloud" => SemanticGeometry::PointCloud {
                resource: Some("9f3a1c0d5e7b2468ace013579bdf2468.las".to_string()),
                transform: crate::Transform3::identity(),
                bounds_min: p(0.0),
                bounds_max: p(1.0),
                point_count: 42,
                visible: true,
            },
            other => panic!("no sample for {other}"),
        }
    }

    /// One sample per non-recursive variant; the recursive families build their
    /// own samples in `payload::tests`.
    const SAMPLE_KEYS: [&str; 18] = [
        "cad:Line",
        "cad:Polyline",
        "cad:Circle",
        "cad:Arc",
        "cad:Ellipse",
        "cad:Spline",
        "cad:Point",
        "cad:Mesh",
        "cad:Body3d",
        "cad:Insert",
        "cad:Text",
        "cad:Shape",
        "cad:Opaque",
        "cad:Compound",
        "cad:Image",
        "cad:Mask",
        "cad:AttributeDefinition",
        "cad:PointCloud",
    ];

    #[test]
    fn every_variant_has_a_descriptor_in_declaration_order() {
        let geometry_classes: Vec<&ClassDescriptor> = CLASSES
            .iter()
            .filter(|class| class.id.schema() == GEOMETRY_SCHEMA)
            .collect();
        assert_eq!(geometry_classes.len(), 22);
        for (index, class) in geometry_classes.iter().enumerate() {
            assert_eq!(
                class.id.ordinal(),
                index as u32 + 1,
                "{} is out of declaration order",
                class.type_key
            );
        }
        for key in SAMPLE_KEYS {
            let class = by_type_key(key).unwrap_or_else(|| panic!("no descriptor for {key}"));
            assert_eq!(class.id.schema(), GEOMETRY_SCHEMA);
            assert_eq!(type_key_of(&sample_for(key)), key);
        }
        // The four recursive families resolve too (their samples live in
        // `payload::tests`, which needs the restore constructors).
        for key in ["cad:Dimension", "cad:Hatch", "cad:MultiLeader", "cad:Table"] {
            assert!(by_type_key(key).is_some(), "{key}");
        }
    }

    #[test]
    fn class_ids_and_type_keys_are_unique() {
        let ids: BTreeSet<u64> = CLASSES.iter().map(|class| class.id.raw()).collect();
        assert_eq!(ids.len(), CLASSES.len(), "duplicate class id");
        let keys: BTreeSet<&str> = CLASSES.iter().map(|class| class.type_key).collect();
        assert_eq!(keys.len(), CLASSES.len(), "duplicate type key");
    }

    #[test]
    fn field_names_are_unique_per_class() {
        for class in CLASSES {
            let names: BTreeSet<&str> = class.fields.iter().map(|field| field.name).collect();
            assert_eq!(
                names.len(),
                class.fields.len(),
                "{} repeats a field name",
                class.type_key
            );
            assert!(!class.fields.is_empty(), "{} has no fields", class.type_key);
        }
    }

    #[test]
    fn lookups_are_consistent() {
        assert_eq!(all().len(), CLASSES.len());
        for class in CLASSES {
            assert_eq!(by_class_id(class.id), Some(class));
            assert_eq!(by_type_key(class.type_key), Some(class));
        }
        assert_eq!(by_type_key("cad:Nope"), None);
        assert_eq!(by_class_id(ClassId::new(GEOMETRY_SCHEMA, 23)), None);
        assert_eq!(CAD_ELEMENT.id.schema(), ELEMENT_SCHEMA);
        assert_eq!(CAD_ELEMENT.id.ordinal(), 1);
    }

    #[test]
    fn class_ids_encode_schema_and_ordinal() {
        let id = ClassId::new(SchemaId(3), 7);
        assert_eq!(id.schema(), SchemaId(3));
        assert_eq!(id.ordinal(), 7);
        assert_eq!(id.raw(), (3 << 32) | 7);
        // The same ordinal in two schemas is two distinct classes.
        assert_ne!(
            ClassId::new(GEOMETRY_SCHEMA, 1),
            ClassId::new(ELEMENT_SCHEMA, 1)
        );
    }

    #[test]
    fn every_declared_kind_is_used_by_a_field() {
        // Naming every variant here is the exhaustiveness guard: a new kind
        // without a used field fails this test, and a removed kind breaks the
        // compile.
        let all_kinds = |kind: FieldKind| -> FieldKind {
            match kind {
                FieldKind::F64
                | FieldKind::OptF64
                | FieldKind::U32
                | FieldKind::U64
                | FieldKind::Bool
                | FieldKind::String
                | FieldKind::OptString
                | FieldKind::Point3
                | FieldKind::VecPoint3
                | FieldKind::VecF64
                | FieldKind::F64x2
                | FieldKind::VecF64x2
                | FieldKind::VecU32x3
                | FieldKind::U8x3List
                | FieldKind::VecOptSubElement
                | FieldKind::IdRef(_)
                | FieldKind::MeshPbr
                | FieldKind::Geometry
                | FieldKind::VecGeometry
                | FieldKind::Bytes
                | FieldKind::Transform3
                | FieldKind::TextAlignH
                | FieldKind::TextAlignV
                | FieldKind::TextLineSpacing
                | FieldKind::BodyKind
                | FieldKind::BodyExact
                | FieldKind::BodyDisplay
                | FieldKind::DimensionDefinition
                | FieldKind::DimensionStyleValues
                | FieldKind::DisplaySource
                | FieldKind::DimensionAssoc
                | FieldKind::DimensionJog
                | FieldKind::DimensionBreaks
                | FieldKind::HatchLoops
                | FieldKind::HatchPlane
                | FieldKind::HatchStyle
                | FieldKind::HatchFill
                | FieldKind::HatchPatternType
                | FieldKind::HatchAssoc
                | FieldKind::MLeaderStyleValues
                | FieldKind::MLeaderContent
                | FieldKind::MLeaderText
                | FieldKind::MLeaderRoots
                | FieldKind::MLeaderLines
                | FieldKind::MLeaderReserved
                | FieldKind::PlaneFrame
                | FieldKind::TableFrame
                | FieldKind::TableColumns
                | FieldKind::TableRows
                | FieldKind::TableStyleValues
                | FieldKind::TableMargins
                | FieldKind::TableDisplay
                | FieldKind::OptImageClip
                | FieldKind::ImageAdjust
                | FieldKind::Space
                | FieldKind::RenderAttributes
                | FieldKind::Bim
                | FieldKind::Params
                | FieldKind::DynamicBlockParameters
                | FieldKind::ConstructLine
                | FieldKind::AttributeFlags
                | FieldKind::AttributeText
                | FieldKind::AttributeValues => kind,
            }
        };
        let probes: Vec<FieldKind> = vec![
            FieldKind::F64,
            FieldKind::OptF64,
            FieldKind::U32,
            FieldKind::U64,
            FieldKind::Bool,
            FieldKind::String,
            FieldKind::OptString,
            FieldKind::Point3,
            FieldKind::VecPoint3,
            FieldKind::VecF64,
            FieldKind::F64x2,
            FieldKind::VecF64x2,
            FieldKind::VecU32x3,
            FieldKind::U8x3List,
            FieldKind::VecOptSubElement,
            FieldKind::IdRef(IdKind::Block),
            FieldKind::MeshPbr,
            FieldKind::Geometry,
            FieldKind::VecGeometry,
            FieldKind::Bytes,
            FieldKind::Transform3,
            FieldKind::TextAlignH,
            FieldKind::TextAlignV,
            FieldKind::TextLineSpacing,
            FieldKind::BodyKind,
            FieldKind::BodyExact,
            FieldKind::BodyDisplay,
            FieldKind::DimensionDefinition,
            FieldKind::DimensionStyleValues,
            FieldKind::DisplaySource,
            FieldKind::DimensionAssoc,
            FieldKind::DimensionJog,
            FieldKind::DimensionBreaks,
            FieldKind::HatchLoops,
            FieldKind::HatchPlane,
            FieldKind::HatchStyle,
            FieldKind::HatchFill,
            FieldKind::HatchPatternType,
            FieldKind::HatchAssoc,
            FieldKind::MLeaderStyleValues,
            FieldKind::MLeaderContent,
            FieldKind::MLeaderText,
            FieldKind::MLeaderRoots,
            FieldKind::MLeaderLines,
            FieldKind::MLeaderReserved,
            FieldKind::PlaneFrame,
            FieldKind::TableFrame,
            FieldKind::TableColumns,
            FieldKind::TableRows,
            FieldKind::TableStyleValues,
            FieldKind::TableMargins,
            FieldKind::TableDisplay,
            FieldKind::OptImageClip,
            FieldKind::ImageAdjust,
            FieldKind::Space,
            FieldKind::RenderAttributes,
            FieldKind::Bim,
            FieldKind::Params,
            FieldKind::DynamicBlockParameters,
            FieldKind::ConstructLine,
            FieldKind::AttributeFlags,
            FieldKind::AttributeText,
            FieldKind::AttributeValues,
        ];
        for kind in probes {
            let kind = all_kinds(kind);
            let used = CLASSES
                .iter()
                .chain(std::iter::once(&CAD_ELEMENT))
                .flat_map(|class| class.fields.iter())
                .any(|field| dict_has_kind(field.kind, kind));
            assert!(used, "FieldKind::{kind:?} is declared but never used");
        }
    }

    /// `IdRef(_)` compares equal only for the same family, so the coverage check
    /// treats it as one kind.
    fn dict_has_kind(field: FieldKind, probe: FieldKind) -> bool {
        match (field, probe) {
            (FieldKind::IdRef(_), FieldKind::IdRef(_)) => true,
            (field, probe) => field == probe,
        }
    }
}
mod classes;
mod schema_id;
pub use classes::{all, by_class_id, by_type_key, CLASSES};
pub(crate) use schema_id::{field, geometry};
pub use schema_id::{
    ClassDescriptor, ClassId, FieldDescriptor, FieldKind, SchemaId, CAD_ELEMENT, ELEMENT_SCHEMA,
    GEOMETRY_SCHEMA,
};
