#![allow(unused_imports, unused_macros)]
use super::*;

/// A schema generation. A class id embeds its schema so two schemas can use the
/// same ordinal without colliding.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SchemaId(pub u32);
/// A class inside one schema: `(schema << 32) | ordinal`.
///
/// The composite is a `u64` because ordinals are small and the schema is a
/// generation counter, not a namespace string. Accessors decode the parts;
/// nothing compares a raw id against a literal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ClassId(u64);
impl ClassId {
    /// Build a class id from a schema and its ordinal.
    pub const fn new(schema: SchemaId, ordinal: u32) -> ClassId {
        ClassId(((schema.0 as u64) << 32) | ordinal as u64)
    }

    /// The schema this class belongs to.
    pub const fn schema(self) -> SchemaId {
        SchemaId((self.0 >> 32) as u32)
    }

    /// The ordinal inside the schema.
    pub const fn ordinal(self) -> u32 {
        self.0 as u32
    }

    /// The raw composite, for diagnostics and tests.
    pub const fn raw(self) -> u64 {
        self.0
    }
}
/// The declared type of one payload field.
///
/// Every kind listed here is used by at least one [`CLASSES`] field (a test
/// asserts it), so the enum cannot grow a speculative variant. The payload
/// codec in [`super::super::payload`] is the implementation of each kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    /// A finite-or-escaped `f64` (see [`super::super::json`]).
    F64,
    /// An optional `f64` (`null` or the number codec).
    OptF64,
    /// A `u32` JSON number.
    U32,
    /// A non-negative integer JSON number that may exceed `u32` (a point count).
    U64,
    /// A JSON boolean.
    Bool,
    /// A JSON string.
    String,
    /// A string, or `null`.
    OptString,
    /// A `{"x","y","z"}` object.
    Point3,
    /// An array of [`Self::Point3`] objects.
    VecPoint3,
    /// An array of numbers.
    VecF64,
    /// An array of two numbers.
    F64x2,
    /// An array of two-number arrays (in-plane 2D points).
    VecF64x2,
    /// An array of `[u32; 3]` arrays (triangle indices).
    VecU32x3,
    /// An array of `[r, g, b]` byte triples.
    U8x3List,
    /// An array of per-face source records (`null` when the face has none).
    VecOptSubElement,
    /// A composite identifier of the named family (`PersistentId` number).
    IdRef(IdKind),
    /// `Option<MeshPbr>` (`null`, absent, or the PBR channel object; ADR-0039
    /// D1/D2). The object's shape is owned by [`super::super::payload`], like the other
    /// nested kinds.
    MeshPbr,
    /// One nested semantic geometry object (recursive).
    Geometry,
    /// An array of nested semantic geometry objects (recursive).
    VecGeometry,
    /// A byte string, written as lowercase hexadecimal (two chars per byte).
    ///
    /// Hexadecimal rather than a JSON array of numbers: one character per
    /// nibble keeps an opaque payload roughly half the size of `[0,12,255,…]`
    /// and stays diffable/`jq`-readable. Case is part of the format: the writer
    /// emits lowercase and the reader accepts only lowercase.
    Bytes,
    /// `Transform3` (`{"matrix": [[f64; 4]; 4]}`).
    Transform3,
    /// `TextAlignH` (`"left" | "center" | "right"`).
    TextAlignH,
    /// `TextAlignV` (`"baseline" | "bottom" | "middle" | "top"`).
    TextAlignV,
    /// `TextLineSpacing` (`{"factor", "style"}`).
    TextLineSpacing,
    /// `Body3d::kind` (`"wire" | "sheet" | "solid" | "unknown"`).
    BodyKind,
    /// `BodyExact` (`{"state":"exact","brep":…}` or
    /// `{"state":"unavailable","reason":…}`).
    BodyExact,
    /// `BodyDisplay` (mesh, edges, tolerance, precision, completeness).
    BodyDisplay,
    /// `DimensionDefinition` (subtype, points, text fields, normal).
    DimensionDefinition,
    /// `DimensionStyleValues` (the resolved DIMSTYLE snapshot).
    DimensionStyleValues,
    /// `DisplaySource` (`"synthesized" | "picture"`), the dimension display's
    /// provenance.
    DisplaySource,
    /// `Option<DimensionAssociativity>` (absent or the minor-124 bounded
    /// associative-dimension record: source entity + anchor semantics). The
    /// writer omits the key on a non-associative dimension, so a pre-124 reader
    /// sees the exact pre-124 object.
    DimensionAssoc,
    /// `Option<DimensionJog>` (absent or the minor-127 `DIMJOGLINE` jog record:
    /// position on the dimension line + symbol height). The writer omits the key
    /// when there is no jog, so a pre-127 reader sees the exact earlier object.
    DimensionJog,
    /// `Vec<DimensionBreak>` (absent when empty or the minor-127 `DIMBREAK` gap
    /// list: target line + world-space gap endpoints; minor 131 adds the
    /// optional per-gap `sources` crossing-entity list inside each row). The
    /// writer omits the key when there are no breaks and omits `sources` on a
    /// static gap, so a pre-127 / pre-131 reader sees the exact earlier object.
    DimensionBreaks,
    /// `Vec<HatchLoop>` (boundary loops in hatch-plane 2D).
    HatchLoops,
    /// `HatchPlane` (OCS normal + elevation).
    HatchPlane,
    /// `HatchStyle` (`"normal" | "outer" | "ignore"`).
    HatchStyle,
    /// `HatchFill` (solid / pattern / gradient).
    HatchFill,
    /// `HatchPatternType` (`"user" | "predefined" | "custom"`).
    HatchPatternType,
    /// `Option<HatchAssociativity>` (`null`/absent or the minor-64 boundary
    /// association object `{"paths":[{"loop_index","boundaries"}]}`).
    HatchAssoc,
    /// `MLeaderStyleValues` (the resolved MLEADERSTYLE snapshot).
    MLeaderStyleValues,
    /// `MLeaderContent` (none / block / text / tolerance, with its payload).
    MLeaderContent,
    /// `MLeaderText` (the annotation text and its raw attachment codes).
    MLeaderText,
    /// `Vec<MLeaderRoot>`.
    MLeaderRoots,
    /// `Vec<MLeaderLine>`.
    MLeaderLines,
    /// `MLeaderReserved` (the verbatim source bag).
    MLeaderReserved,
    /// `PlaneFrame` (origin, u, v, normal-reversed).
    PlaneFrame,
    /// `TableFrame` (origin, horizontal, normal).
    TableFrame,
    /// `Vec<TableColumnGeometry>`.
    TableColumns,
    /// `Vec<TableRowGeometry>`.
    TableRows,
    /// `TableStyleValues` (the `TABLESTYLE` snapshot).
    TableStyleValues,
    /// The sparse per-cell margin overrides.
    TableMargins,
    /// The derived display cache (primitives + per-primitive appearance).
    TableDisplay,
    /// `Option<ImageClip>` (`null` or the polygon).
    OptImageClip,
    /// `ImageAdjust` (brightness/contrast/fade/monochrome).
    ImageAdjust,
    /// `SpaceId` (`{"kind":"model"}` / `{"kind":"paper","layout":…}` /
    /// `{"kind":"block","block":…}`).
    Space,
    /// The element's render attributes (colour/lineweight/linetype/opacity,
    /// annotative state, clip). Encoded by `cad-db`, not by this crate.
    RenderAttributes,
    /// The element's optional BIM block (ADR-0042 D2), or **absent** when the
    /// element carries none. Encoded by `cad-db` (`bim.rs`), not by this crate:
    /// the nested shape (source, level/type/material keys, psets, evidence) is
    /// that module's contract, like [`Self::RenderAttributes`].
    ///
    /// This is the second documented absent-means-`None` exception in an
    /// element payload (after the mesh `uvs`/`texture`/`pbr` fields): a
    /// minor-5 row is the same object minus this key. It is never written as
    /// `null`, because a strict minor-5 reader would refuse the extra key.
    Bim,
    /// The element's optional parameter-binding block (ADR-0043 D3), or
    /// **absent** when the element binds no slot. Encoded by `cad-db`
    /// (`snapshot/parameters.rs`), not by this crate: the nested shape is that
    /// module's contract, exactly like [`Self::RenderAttributes`].
    ///
    /// Same absent-means-`None` rule as [`Self::Bim`]: a minor-7 row is the same
    /// object minus this key, and the writer never emits `"params": null`.
    Params,
    /// The element's optional per-`INSERT` read-only dynamic-block parameter
    /// list (`dynamic_parameters`, minor 122), or **absent** when the element
    /// has none. Encoded by `cad-db` (`snapshot/elements`), not by this crate:
    /// the nested descriptor shape is that module's contract, exactly like
    /// [`Self::RenderAttributes`].
    ///
    /// Same absent-means-`None` rule as [`Self::Params`]: an ordinary element
    /// row is the same object minus this key, and the writer never emits
    /// `"dynamic_parameters": null`.
    DynamicBlockParameters,
    /// The element's optional construct-line record (`construct`, minor 132),
    /// or **absent** when the element is not a stored `AcDbXline` / `AcDbRay`
    /// with retained base/direction semantics. Encoded by `cad-db`
    /// (`snapshot/elements`), not by this crate.
    ///
    /// Same absent-means-`None` rule: every ordinary element row is the same
    /// object minus this key, and the writer never emits `"construct": null`.
    ConstructLine,
    /// `AttributeFlags` (the six `ATTDEF` group-70 behaviour booleans plus the
    /// minor-74 `multiple_lines` flag, ADR-0055).
    AttributeFlags,
    /// `AttributeText` (an attribute's placement, the oblique angle and the
    /// DXF group-71 `backwards`/`upside_down` generation flags).
    AttributeText,
    /// `Vec<AttributeValue>` on `cad:Insert`: the values one block reference
    /// carries (ADR-0055).
    ///
    /// This is a **nested** array whose element shape [`super::super::payload`] owns,
    /// like [`Self::HatchLoops`]. It joins the documented absent-means-empty
    /// exception (with the mesh texture trio and the `bim`/`params` blocks): a
    /// minor-13 `cad:Insert` is the same object minus this key, and the writer
    /// omits it entirely when the list is empty so an older reader never sees an
    /// unknown field.
    AttributeValues,
}
/// One field of a class payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FieldDescriptor {
    /// The JSON key, which is also the Rust field name, so the two never drift.
    pub name: &'static str,
    /// The field's declared JSON shape.
    pub kind: FieldKind,
}
/// One element class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDescriptor {
    /// The stable `(schema, ordinal)` id.
    pub id: ClassId,
    /// The name written into the payload's `class` key.
    pub type_key: &'static str,
    /// The payload fields, in declaration order. The JSON object's keys are
    /// sorted by the map, so this order is documentation, not byte order.
    pub fields: &'static [FieldDescriptor],
}
/// The schema of the semantic geometry classes.
pub const GEOMETRY_SCHEMA: SchemaId = SchemaId(1);
/// The schema of the database-owned element envelope.
pub const ELEMENT_SCHEMA: SchemaId = SchemaId(2);
/// Shorthand for a field row.
pub(crate) const fn field(name: &'static str, kind: FieldKind) -> FieldDescriptor {
    FieldDescriptor { name, kind }
}
/// The class id of the n-th semantic geometry variant (1-based).
pub(crate) const fn geometry(ordinal: u32) -> ClassId {
    ClassId::new(GEOMETRY_SCHEMA, ordinal)
}
/// The database-owned element envelope (`cad:Element`).
///
/// The fields are exactly what `cad-db`'s entity row (`type_key`, `space`,
/// `layer`, `source_handle`) plus its render-attribute carrier and the baked
/// hidden flag hold; `geometry` is the semantic payload of the element's own
/// class. The element id is the row's key in the shard, not a field.
pub const CAD_ELEMENT: ClassDescriptor = ClassDescriptor {
    id: ClassId::new(ELEMENT_SCHEMA, 1),
    type_key: "cad:Element",
    fields: &[
        // The element's own persisted identity. It is inside the payload so an
        // entry read with `unzip -p ... | jq` names its rows without consulting
        // the shard filename; `persistent` ids keep it exact in f64 tooling.
        field("id", FieldKind::IdRef(IdKind::Entity)),
        field("type_key", FieldKind::String),
        field("space", FieldKind::Space),
        field("layer", FieldKind::IdRef(IdKind::Layer)),
        field("source_handle", FieldKind::OptString),
        field("invisible", FieldKind::Bool),
        field("render_attributes", FieldKind::RenderAttributes),
        field("geometry", FieldKind::Geometry),
        // ADR-0042 D2: appended last and **omitted** when the element has no
        // BIM data, so a minor-5 row is the same object minus this key. The
        // writer never emits `"bim": null`.
        field("bim", FieldKind::Bim),
        // ADR-0043 D3: the element's closed-slot bindings, appended last and
        // omitted when empty. A minor-7 reader refuses the key, so it is never
        // written as `null`.
        field("params", FieldKind::Params),
        // Minor 122 (ADR-0055-style additive key): the per-INSERT read-only
        // dynamic-block parameter list, appended last and omitted when empty.
        // A pre-122 reader refuses the key, so it is never written as `null`.
        field("dynamic_parameters", FieldKind::DynamicBlockParameters),
        // Minor 132: the retained true semantics of an XLINE/RAY (base, unit
        // direction, ray flag), appended last and omitted for every other
        // element. A pre-132 reader refuses the unknown key, so it is never
        // written as `null`.
        field("construct", FieldKind::ConstructLine),
    ],
};
