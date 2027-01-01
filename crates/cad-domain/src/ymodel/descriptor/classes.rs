#![allow(unused_imports, unused_macros)]
use super::*;

/// Every element class this build understands, in format order.
///
/// Ordinals `1..=22` are the [`crate::SemanticGeometry`] variants **in
/// declaration order**; [`CAD_ELEMENT`] belongs to [`ELEMENT_SCHEMA`] and is
/// last because it is a different generation, not a 23rd geometry.
pub const CLASSES: &[ClassDescriptor] = &[
    ClassDescriptor {
        id: geometry(1),
        type_key: "cad:Line",
        fields: &[
            field("start", FieldKind::Point3),
            field("end", FieldKind::Point3),
        ],
    },
    ClassDescriptor {
        id: geometry(2),
        type_key: "cad:Polyline",
        fields: &[
            field("points", FieldKind::VecPoint3),
            field("bulges", FieldKind::VecF64),
            field("closed", FieldKind::Bool),
            field("width", FieldKind::F64),
        ],
    },
    ClassDescriptor {
        id: geometry(3),
        type_key: "cad:Circle",
        fields: &[
            field("center", FieldKind::Point3),
            field("normal", FieldKind::Point3),
            field("radius", FieldKind::F64),
        ],
    },
    ClassDescriptor {
        id: geometry(4),
        type_key: "cad:Arc",
        fields: &[
            field("center", FieldKind::Point3),
            field("normal", FieldKind::Point3),
            field("radius", FieldKind::F64),
            field("start", FieldKind::F64),
            field("sweep", FieldKind::F64),
        ],
    },
    ClassDescriptor {
        id: geometry(5),
        type_key: "cad:Ellipse",
        fields: &[
            field("center", FieldKind::Point3),
            field("normal", FieldKind::Point3),
            field("major_axis", FieldKind::Point3),
            field("ratio", FieldKind::F64),
            field("start", FieldKind::F64),
            field("sweep", FieldKind::F64),
        ],
    },
    ClassDescriptor {
        id: geometry(6),
        type_key: "cad:Spline",
        fields: &[
            field("degree", FieldKind::U32),
            field("knots", FieldKind::VecF64),
            field("control_points", FieldKind::VecPoint3),
            field("weights", FieldKind::VecF64),
            field("closed", FieldKind::Bool),
        ],
    },
    ClassDescriptor {
        id: geometry(7),
        type_key: "cad:Point",
        fields: &[field("point", FieldKind::Point3)],
    },
    ClassDescriptor {
        id: geometry(8),
        type_key: "cad:Mesh",
        fields: &[
            field("vertices", FieldKind::VecPoint3),
            field("triangles", FieldKind::VecU32x3),
            field("normals", FieldKind::VecPoint3),
            field("face_sources", FieldKind::VecOptSubElement),
            field("colors", FieldKind::U8x3List),
            // ADR-0038 D4: appended last so a minor-2 payload is the same object
            // minus these two keys, and the reader may treat them as absent.
            field("uvs", FieldKind::VecF64x2),
            field("texture", FieldKind::OptString),
            // ADR-0039 D2: `null` or the PBR channel object. A minor-3 payload
            // is the same object minus this key, so the reader treats it as
            // absent (`pbr: None`).
            field("pbr", FieldKind::MeshPbr),
        ],
    },
    ClassDescriptor {
        id: geometry(9),
        type_key: "cad:Body3d",
        fields: &[
            field("kind", FieldKind::BodyKind),
            field("exact", FieldKind::BodyExact),
            field("display", FieldKind::BodyDisplay),
        ],
    },
    ClassDescriptor {
        id: geometry(10),
        type_key: "cad:Insert",
        fields: &[
            field("block", FieldKind::IdRef(IdKind::Block)),
            field("transform", FieldKind::Transform3),
            // ADR-0055: appended last and omitted when the list is empty, so a
            // minor-13 reader sees exactly the two-field object it models.
            field("attributes", FieldKind::AttributeValues),
        ],
    },
    ClassDescriptor {
        id: geometry(11),
        type_key: "cad:Text",
        fields: &[
            field("text", FieldKind::String),
            field("position", FieldKind::Point3),
            field("style", FieldKind::IdRef(IdKind::Style)),
            field("height", FieldKind::F64),
            field("rotation", FieldKind::F64),
            field("font", FieldKind::OptString),
            field("h_align", FieldKind::TextAlignH),
            field("v_align", FieldKind::TextAlignV),
            field("wrap_width", FieldKind::OptF64),
            field("width_factor", FieldKind::F64),
            field("line_spacing", FieldKind::TextLineSpacing),
            // Minor 15: appended last and omitted when false, so a minor-14
            // reader sees exactly the eleven-field object it models.
            field("mirrored", FieldKind::Bool),
        ],
    },
    ClassDescriptor {
        id: geometry(12),
        type_key: "cad:Shape",
        fields: &[
            field("shape_name", FieldKind::String),
            field("code", FieldKind::U32),
            field("position", FieldKind::Point3),
            field("size", FieldKind::F64),
            field("rotation", FieldKind::F64),
            field("font", FieldKind::OptString),
        ],
    },
    ClassDescriptor {
        id: geometry(13),
        type_key: "cad:Opaque",
        fields: &[
            field("type_key", FieldKind::String),
            field("version", FieldKind::U32),
            field("payload", FieldKind::Bytes),
        ],
    },
    ClassDescriptor {
        id: geometry(14),
        type_key: "cad:Compound",
        fields: &[field("children", FieldKind::VecGeometry)],
    },
    ClassDescriptor {
        id: geometry(15),
        type_key: "cad:Dimension",
        fields: &[
            field("definition", FieldKind::DimensionDefinition),
            field("style_name", FieldKind::String),
            field("style", FieldKind::DimensionStyleValues),
            field("measurement", FieldKind::F64),
            field("text_override", FieldKind::OptString),
            field("display", FieldKind::VecGeometry),
            field("text_h_align", FieldKind::TextAlignH),
            field("source", FieldKind::DisplaySource),
            // Minor 124: appended last and omitted when non-associative, so a
            // pre-124 reader sees the exact eight-field object it models.
            field("assoc", FieldKind::DimensionAssoc),
            // Minor 127: appended after `assoc` and omitted when there is no
            // jog / no break, so a dimension without decorations keeps its
            // exact earlier object. Minor 131 adds only the optional per-row
            // `sources` key inside a `breaks` row (no new top-level field).
            field("jog", FieldKind::DimensionJog),
            field("breaks", FieldKind::DimensionBreaks),
        ],
    },
    ClassDescriptor {
        id: geometry(16),
        type_key: "cad:Hatch",
        fields: &[
            field("loops", FieldKind::HatchLoops),
            field("plane", FieldKind::HatchPlane),
            field("style", FieldKind::HatchStyle),
            field("fill", FieldKind::HatchFill),
            field("seeds", FieldKind::VecF64x2),
            field("pixel_size", FieldKind::OptF64),
            field("pattern_type", FieldKind::HatchPatternType),
            field("pattern_origin", FieldKind::F64x2),
            field("assoc", FieldKind::HatchAssoc),
            field("display", FieldKind::VecGeometry),
        ],
    },
    ClassDescriptor {
        id: geometry(17),
        type_key: "cad:MultiLeader",
        fields: &[
            field("style", FieldKind::MLeaderStyleValues),
            field("style_name", FieldKind::String),
            field("override_mask", FieldKind::U32),
            field("content", FieldKind::MLeaderContent),
            field("text", FieldKind::MLeaderText),
            field("roots", FieldKind::MLeaderRoots),
            field("lines", FieldKind::MLeaderLines),
            field("reserved", FieldKind::MLeaderReserved),
            field("plane", FieldKind::PlaneFrame),
            field("display", FieldKind::VecGeometry),
        ],
    },
    ClassDescriptor {
        id: geometry(18),
        type_key: "cad:Table",
        fields: &[
            field("frame", FieldKind::TableFrame),
            field("columns", FieldKind::TableColumns),
            field("rows", FieldKind::TableRows),
            field("style", FieldKind::TableStyleValues),
            field("margins", FieldKind::TableMargins),
            field("name", FieldKind::String),
            field("description", FieldKind::String),
            field("display", FieldKind::TableDisplay),
        ],
    },
    ClassDescriptor {
        id: geometry(19),
        type_key: "cad:Image",
        fields: &[
            field("origin", FieldKind::Point3),
            field("u", FieldKind::Point3),
            field("v", FieldKind::Point3),
            field("pixels", FieldKind::F64x2),
            field("file", FieldKind::OptString),
            field("clip", FieldKind::OptImageClip),
            field("visible", FieldKind::Bool),
            field("adjust", FieldKind::ImageAdjust),
        ],
    },
    ClassDescriptor {
        id: geometry(20),
        type_key: "cad:Mask",
        fields: &[
            field("boundary", FieldKind::VecPoint3),
            field("inverted", FieldKind::Bool),
        ],
    },
    ClassDescriptor {
        id: geometry(21),
        type_key: "cad:AttributeDefinition",
        fields: &[
            field("tag", FieldKind::String),
            field("prompt", FieldKind::String),
            field("default_value", FieldKind::String),
            field("flags", FieldKind::AttributeFlags),
            field("order", FieldKind::U32),
            field("text", FieldKind::AttributeText),
            field("single_line_value", FieldKind::OptString),
            field("source_handle", FieldKind::OptString),
        ],
    },
    ClassDescriptor {
        id: geometry(22),
        type_key: "cad:PointCloud",
        fields: &[
            field("transform", FieldKind::Transform3),
            field("resource", FieldKind::OptString),
            field("bounds_min", FieldKind::Point3),
            field("bounds_max", FieldKind::Point3),
            field("point_count", FieldKind::U64),
            field("visible", FieldKind::Bool),
        ],
    },
    CAD_ELEMENT,
];
/// The class with this id, if this build knows it.
pub fn by_class_id(id: ClassId) -> Option<&'static ClassDescriptor> {
    CLASSES.iter().find(|class| class.id == id)
}
/// The class with this type key, if this build knows it.
pub fn by_type_key(type_key: &str) -> Option<&'static ClassDescriptor> {
    CLASSES.iter().find(|class| class.type_key == type_key)
}
/// Every class, in format order.
pub fn all() -> &'static [ClassDescriptor] {
    CLASSES
}
