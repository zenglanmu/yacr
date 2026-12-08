//! Read-only SQL tables for the non-`entities` application domains.
//!
//! The drawing itself is the authority; these schemas project BIM, parametric,
//! concept (materials/scenes/groups/guides/views/section) and mechanical
//! (constraints/mates/features/BOM/weldment) document state. They are read-only
//! in v1: a write needs the domain's own validated write path (see ADR 0117),
//! and is refused by name rather than applied through a second path.

use super::catalog::{ColumnSchema, SqlType, TableSchema, Writability};

const fn ro(name: &'static str, ty: SqlType, nullable: bool) -> ColumnSchema {
    ColumnSchema::read_only(name, ty, nullable, false)
}

const fn key(name: &'static str) -> ColumnSchema {
    ColumnSchema::read_only(name, SqlType::Integer, false, true)
}

const fn text(name: &'static str) -> ColumnSchema {
    ro(name, SqlType::Text, false)
}

const fn textn(name: &'static str) -> ColumnSchema {
    ro(name, SqlType::Text, true)
}

const fn int(name: &'static str) -> ColumnSchema {
    ro(name, SqlType::Integer, false)
}

const fn real(name: &'static str) -> ColumnSchema {
    ro(name, SqlType::Real, false)
}

const fn realn(name: &'static str) -> ColumnSchema {
    ro(name, SqlType::Real, true)
}

const fn boolean(name: &'static str) -> ColumnSchema {
    ro(name, SqlType::Boolean, false)
}

const BIM_ELEMENT_COLUMNS: &[ColumnSchema] = &[
    key("entity"),
    textn("category"),
    textn("name"),
    text("connector"),
    textn("source_document"),
    textn("source_id"),
    textn("native_id"),
    textn("level"),
    textn("element_type"),
    textn("material"),
    text("evidence"),
    text("psets"),
];

const BIM_DEFINITION_COLUMNS: &[ColumnSchema] = &[
    text("id"),
    text("kind"),
    text("name"),
    realn("elevation"),
    textn("class"),
    textn("category"),
    text("connector"),
    textn("source_document"),
    textn("source_id"),
    textn("native_id"),
    text("evidence"),
    text("psets"),
];

const BIM_RELATION_COLUMNS: &[ColumnSchema] = &[
    text("kind"),
    text("parent_kind"),
    text("parent"),
    text("child_kind"),
    text("child"),
    textn("source_kind"),
    textn("source"),
    textn("label"),
];

const PARAM_COLUMNS: &[ColumnSchema] = &[
    key("seq"),
    text("name"),
    text("kind"),
    textn("unit"),
    real("value"),
];

const MATERIAL_COLUMNS: &[ColumnSchema] = &[
    key("seq"),
    text("name"),
    text("color"),
    real("transparency"),
    textn("texture"),
];

const SCENE_COLUMNS: &[ColumnSchema] = &[
    text("name"),
    text("style"),
    text("space"),
    boolean("is_3d"),
    int("tags"),
    int("hidden"),
    int("soften"),
    boolean("section_active"),
    realn("section_origin_x"),
    realn("section_origin_y"),
    realn("section_origin_z"),
    realn("section_normal_x"),
    realn("section_normal_y"),
    realn("section_normal_z"),
];

const GROUP_COLUMNS: &[ColumnSchema] = &[
    key("seq"),
    text("name"),
    text("description"),
    boolean("selectable"),
    text("members"),
];

const NAMED_VIEW_COLUMNS: &[ColumnSchema] = &[
    text("name"),
    text("space"),
    boolean("is_3d"),
    text("projection"),
    real("eye_x"),
    real("eye_y"),
    real("eye_z"),
    real("target_x"),
    real("target_y"),
    real("target_z"),
    real("up_x"),
    real("up_y"),
    real("up_z"),
];

const GUIDE_COLUMNS: &[ColumnSchema] = &[
    key("index"),
    text("kind"),
    real("point_x"),
    real("point_y"),
    real("point_z"),
    realn("direction_x"),
    realn("direction_y"),
    realn("direction_z"),
    text("color"),
    boolean("dashed"),
];

const SECTION_COLUMNS: &[ColumnSchema] = &[
    real("origin_x"),
    real("origin_y"),
    real("origin_z"),
    real("normal_x"),
    real("normal_y"),
    real("normal_z"),
    boolean("active"),
];

const CONSTRAINT_COLUMNS: &[ColumnSchema] =
    &[key("index"), text("kind"), text("entities"), realn("value")];

const MATE_COLUMNS: &[ColumnSchema] = &[
    key("index"),
    text("kind"),
    text("components"),
    realn("value"),
    text("sub_elements"),
];

const FEATURE_COLUMNS: &[ColumnSchema] = &[
    key("order"),
    text("operation"),
    int("target"),
    text("inputs"),
    realn("value"),
    boolean("suppressed"),
];

const BOM_COLUMNS: &[ColumnSchema] = &[
    int("sheet"),
    boolean("rollup"),
    int("item"),
    text("part"),
    int("quantity"),
    text("values"),
];

const WELDMENT_MEMBER_COLUMNS: &[ColumnSchema] = &[
    key("entity"),
    int("line"),
    real("size"),
    textn("profile"),
    realn("end_trim"),
];

const WELDMENT_CAP_COLUMNS: &[ColumnSchema] = &[key("entity"), int("member"), real("thickness")];

const WELDMENT_GUSSET_COLUMNS: &[ColumnSchema] = &[
    key("entity"),
    int("member_a"),
    int("member_b"),
    real("height"),
    real("thickness"),
];

const WELDMENT_WELD_COLUMNS: &[ColumnSchema] = &[
    key("entity"),
    int("member_a"),
    int("member_b"),
    real("leg"),
    real("length"),
];

const WELD_PROFILE_COLUMNS: &[ColumnSchema] =
    &[text("name"), real("width"), real("height"), realn("wall")];

const WELD_SYMBOL_COLUMNS: &[ColumnSchema] =
    &[int("member"), text("kind"), real("length"), real("angle")];

const SQL_TABLE_COLUMNS: &[ColumnSchema] = &[
    text("name"),
    text("domain"),
    boolean("writable"),
    int("columns"),
];

const SQL_COLUMN_COLUMNS: &[ColumnSchema] = &[
    text("table_name"),
    text("column"),
    text("type"),
    boolean("nullable"),
    boolean("update"),
    boolean("insert"),
    boolean("generated"),
    boolean("primary_key"),
];

/// Per-entity model/paper/block geometry AABB. `entity` is the foreign key
/// into `entities.id`; `bounded = FALSE` means the entity's own geometry has
/// no provable box (an INSERT/Opaque row, or non-finite input), not an empty
/// box at the origin.
const ENTITY_BOUND_COLUMNS: &[ColumnSchema] = &[
    key("entity"),
    text("space"),
    boolean("bounded"),
    realn("min_x"),
    realn("min_y"),
    realn("min_z"),
    realn("max_x"),
    realn("max_y"),
    realn("max_z"),
];

/// The document's model-space AABB and the state of its revision-tagged memo.
/// There is exactly one row (even when the drawing has no finite geometry).
const DRAWING_BOUND_COLUMNS: &[ColumnSchema] = &[
    boolean("bounded"),
    boolean("cached"),
    int("revision"),
    realn("min_x"),
    realn("min_y"),
    realn("min_z"),
    realn("max_x"),
    realn("max_y"),
    realn("max_z"),
];

macro_rules! domain_table {
    ($name:ident, $sql:literal, $domain:literal, $columns:ident) => {
        pub const $name: TableSchema = TableSchema {
            name: $sql,
            domain: $domain,
            columns: $columns,
            primary_key: 0,
            writability: Writability::ReadOnly,
        };
    };
}

domain_table!(BIM_ELEMENTS, "bim_elements", "bim", BIM_ELEMENT_COLUMNS);
domain_table!(
    BIM_DEFINITIONS,
    "bim_definitions",
    "bim",
    BIM_DEFINITION_COLUMNS
);
domain_table!(BIM_RELATIONS, "bim_relations", "bim", BIM_RELATION_COLUMNS);
domain_table!(PARAMS, "params", "mechanical", PARAM_COLUMNS);
domain_table!(MATERIALS, "materials", "concept", MATERIAL_COLUMNS);
domain_table!(SCENES, "scenes", "concept", SCENE_COLUMNS);
domain_table!(GROUPS, "groups", "concept", GROUP_COLUMNS);
domain_table!(NAMED_VIEWS, "named_views", "concept", NAMED_VIEW_COLUMNS);
domain_table!(GUIDES, "guides", "concept", GUIDE_COLUMNS);
domain_table!(SECTIONS, "sections", "concept", SECTION_COLUMNS);
domain_table!(CONSTRAINTS, "constraints", "mechanical", CONSTRAINT_COLUMNS);
domain_table!(MATES, "mates", "mechanical", MATE_COLUMNS);
domain_table!(FEATURES, "features", "mechanical", FEATURE_COLUMNS);
domain_table!(DRAWING_BOM, "drawing_bom", "mechanical", BOM_COLUMNS);
domain_table!(
    WELDMENT_MEMBERS,
    "weldment_members",
    "mechanical",
    WELDMENT_MEMBER_COLUMNS
);
domain_table!(
    WELDMENT_CAPS,
    "weldment_caps",
    "mechanical",
    WELDMENT_CAP_COLUMNS
);
domain_table!(
    WELDMENT_GUSSETS,
    "weldment_gussets",
    "mechanical",
    WELDMENT_GUSSET_COLUMNS
);
domain_table!(
    WELDMENT_WELDS,
    "weldment_welds",
    "mechanical",
    WELDMENT_WELD_COLUMNS
);
domain_table!(
    WELD_PROFILES,
    "weld_profiles",
    "mechanical",
    WELD_PROFILE_COLUMNS
);
domain_table!(
    WELD_SYMBOLS,
    "weld_symbols",
    "mechanical",
    WELD_SYMBOL_COLUMNS
);
domain_table!(SQL_TABLES, "sql_tables", "system", SQL_TABLE_COLUMNS);
domain_table!(SQL_COLUMNS, "sql_columns", "system", SQL_COLUMN_COLUMNS);
domain_table!(
    ENTITY_BOUNDS,
    "entity_bounds",
    "common",
    ENTITY_BOUND_COLUMNS
);

pub const DRAWING_BOUNDS: TableSchema = TableSchema {
    name: "drawing_bounds",
    domain: "common",
    columns: DRAWING_BOUND_COLUMNS,
    primary_key: usize::MAX,
    writability: Writability::ReadOnly,
};
