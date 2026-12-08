//! The schema catalog the binder resolves against.
//!
//! This is the single schema fact for the SQL surface. Adding a table or a
//! writable column is a change here, not a change in the parser or executor.

use super::ast::TypeName;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SqlType {
    Null,
    Integer,
    Real,
    Text,
    Boolean,
}

impl SqlType {
    pub fn wire(self) -> &'static str {
        match self {
            SqlType::Null => "null",
            SqlType::Integer => "integer",
            SqlType::Real => "real",
            SqlType::Text => "text",
            SqlType::Boolean => "boolean",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Writability {
    ReadOnly,
    InsertUpdateDelete,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColumnSchema {
    pub name: &'static str,
    pub ty: SqlType,
    pub nullable: bool,
    /// The column may appear on the right of `SET`.
    pub update: bool,
    /// The column may appear in an `INSERT` column list.
    pub insert: bool,
    /// A derived column (`id`, `type`, `class`, `handle`, …).
    pub generated: bool,
}

impl ColumnSchema {
    pub(crate) const fn read_only(
        name: &'static str,
        ty: SqlType,
        nullable: bool,
        generated: bool,
    ) -> ColumnSchema {
        ColumnSchema {
            name,
            ty,
            nullable,
            update: false,
            insert: false,
            generated,
        }
    }

    const fn writable(name: &'static str, ty: SqlType, update: bool, insert: bool) -> ColumnSchema {
        ColumnSchema {
            name,
            ty,
            nullable: true,
            update,
            insert,
            generated: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableSchema {
    pub name: &'static str,
    /// Application domain this table belongs to (`cad2d`, `bim`, `concept`,
    /// `mechanical`, `common`, `system`). SQL itself does not filter on it;
    /// `sql_tables` exposes it for discovery.
    pub domain: &'static str,
    pub columns: &'static [ColumnSchema],
    pub primary_key: usize,
    pub writability: Writability,
}

const fn const_str_eq(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    if left.len() != right.len() {
        return false;
    }
    let mut index = 0;
    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }
        index += 1;
    }
    true
}

impl TableSchema {
    pub fn column_index(&self, name: &str) -> Option<usize> {
        let exact = self.columns.iter().position(|column| column.name == name);
        if exact.is_some() {
            return exact;
        }
        self.columns
            .iter()
            .position(|column| column.name.eq_ignore_ascii_case(name))
    }

    /// The exact index of `name`, resolved at compile time.
    ///
    /// Hot projections write into a column vector by position; this keeps the
    /// index tied to the schema instead of a hand-written offset. A missing
    /// column is a compile-time failure, not a runtime `Null`.
    pub const fn column_index_const(&self, name: &str) -> usize {
        let mut index = 0;
        while index < self.columns.len() {
            if const_str_eq(self.columns[index].name, name) {
                return index;
            }
            index += 1;
        }
        panic!("SQL column is not in the table schema")
    }

    pub fn column(&self, index: usize) -> Option<&'static ColumnSchema> {
        self.columns.get(index)
    }

    pub fn writable_table(&self) -> bool {
        self.writability == Writability::InsertUpdateDelete
    }
}

const ENTITY_COLUMNS: &[ColumnSchema] = &[
    ColumnSchema::read_only("id", SqlType::Integer, false, true),
    ColumnSchema {
        name: "type",
        ty: SqlType::Text,
        nullable: false,
        update: false,
        insert: true,
        generated: true,
    },
    ColumnSchema::read_only("class", SqlType::Text, true, true),
    ColumnSchema::writable("layer", SqlType::Text, true, true),
    ColumnSchema::read_only("layer_id", SqlType::Integer, false, true),
    ColumnSchema::writable("space", SqlType::Text, true, true),
    ColumnSchema::writable("draw_order", SqlType::Integer, true, true),
    ColumnSchema::writable("color", SqlType::Text, true, true),
    ColumnSchema::writable("linetype", SqlType::Text, true, true),
    ColumnSchema::writable("lineweight", SqlType::Text, true, true),
    ColumnSchema::writable("transparency", SqlType::Text, true, true),
    ColumnSchema::read_only("handle", SqlType::Text, true, true),
    ColumnSchema::read_only("block", SqlType::Text, true, true),
    ColumnSchema::writable("start_x", SqlType::Real, true, true),
    ColumnSchema::writable("start_y", SqlType::Real, true, true),
    ColumnSchema::writable("start_z", SqlType::Real, true, true),
    ColumnSchema::writable("end_x", SqlType::Real, true, true),
    ColumnSchema::writable("end_y", SqlType::Real, true, true),
    ColumnSchema::writable("end_z", SqlType::Real, true, true),
    ColumnSchema::writable("center_x", SqlType::Real, true, true),
    ColumnSchema::writable("center_y", SqlType::Real, true, true),
    ColumnSchema::writable("center_z", SqlType::Real, true, true),
    ColumnSchema::writable("x", SqlType::Real, true, true),
    ColumnSchema::writable("y", SqlType::Real, true, true),
    ColumnSchema::writable("z", SqlType::Real, true, true),
    ColumnSchema::writable("normal_x", SqlType::Real, true, true),
    ColumnSchema::writable("normal_y", SqlType::Real, true, true),
    ColumnSchema::writable("normal_z", SqlType::Real, true, true),
    ColumnSchema::writable("radius", SqlType::Real, true, true),
    ColumnSchema::writable("arc_start", SqlType::Real, true, true),
    ColumnSchema::writable("arc_sweep", SqlType::Real, true, true),
    ColumnSchema::writable("ellipse_ratio", SqlType::Real, true, true),
    ColumnSchema::writable("text", SqlType::Text, true, true),
    ColumnSchema::writable("height", SqlType::Real, true, true),
    ColumnSchema::writable("rotation", SqlType::Real, true, true),
    ColumnSchema::writable("closed", SqlType::Boolean, true, true),
];

const LAYER_COLUMNS: &[ColumnSchema] = &[
    ColumnSchema::read_only("id", SqlType::Integer, false, true),
    ColumnSchema::read_only("name", SqlType::Text, false, false),
    ColumnSchema::read_only("visible", SqlType::Boolean, false, false),
    ColumnSchema::read_only("off", SqlType::Boolean, false, false),
    ColumnSchema::read_only("frozen", SqlType::Boolean, false, false),
    ColumnSchema::read_only("frozen_in_new_viewport", SqlType::Boolean, false, false),
    ColumnSchema::read_only("locked", SqlType::Boolean, false, false),
    ColumnSchema::read_only("plottable", SqlType::Boolean, false, false),
    ColumnSchema::read_only("opacity", SqlType::Real, false, false),
    ColumnSchema::read_only("color", SqlType::Text, false, false),
    ColumnSchema::read_only("linetype", SqlType::Text, false, false),
    ColumnSchema::read_only("lineweight", SqlType::Text, false, false),
    ColumnSchema::read_only("plot_style", SqlType::Text, true, false),
];

const BLOCK_COLUMNS: &[ColumnSchema] = &[
    ColumnSchema::read_only("id", SqlType::Integer, false, true),
    ColumnSchema::read_only("name", SqlType::Text, true, false),
    ColumnSchema::read_only("members", SqlType::Integer, false, false),
    ColumnSchema::read_only("is_layout", SqlType::Boolean, false, false),
    ColumnSchema::read_only("dynamic_visibility", SqlType::Boolean, false, false),
];

const LAYOUT_COLUMNS: &[ColumnSchema] = &[
    ColumnSchema::read_only("id", SqlType::Integer, false, true),
    ColumnSchema::read_only("name", SqlType::Text, false, false),
    ColumnSchema::read_only("viewports", SqlType::Integer, false, false),
    ColumnSchema::read_only("entities", SqlType::Integer, false, false),
];

pub const ENTITIES: TableSchema = TableSchema {
    name: "entities",
    domain: "common",
    columns: ENTITY_COLUMNS,
    primary_key: 0,
    writability: Writability::InsertUpdateDelete,
};
pub const LAYERS: TableSchema = TableSchema {
    name: "layers",
    domain: "common",
    columns: LAYER_COLUMNS,
    primary_key: 0,
    writability: Writability::ReadOnly,
};
pub const BLOCKS: TableSchema = TableSchema {
    name: "blocks",
    domain: "common",
    columns: BLOCK_COLUMNS,
    primary_key: 0,
    writability: Writability::ReadOnly,
};
pub const LAYOUTS: TableSchema = TableSchema {
    name: "layouts",
    domain: "common",
    columns: LAYOUT_COLUMNS,
    primary_key: 0,
    writability: Writability::ReadOnly,
};

pub const TABLES: &[&TableSchema] = &[
    &ENTITIES,
    &LAYERS,
    &BLOCKS,
    &LAYOUTS,
    &super::catalog_domain::BIM_ELEMENTS,
    &super::catalog_domain::BIM_DEFINITIONS,
    &super::catalog_domain::BIM_RELATIONS,
    &super::catalog_domain::PARAMS,
    &super::catalog_domain::MATERIALS,
    &super::catalog_domain::SCENES,
    &super::catalog_domain::GROUPS,
    &super::catalog_domain::NAMED_VIEWS,
    &super::catalog_domain::GUIDES,
    &super::catalog_domain::SECTIONS,
    &super::catalog_domain::CONSTRAINTS,
    &super::catalog_domain::MATES,
    &super::catalog_domain::FEATURES,
    &super::catalog_domain::DRAWING_BOM,
    &super::catalog_domain::WELDMENT_MEMBERS,
    &super::catalog_domain::WELDMENT_CAPS,
    &super::catalog_domain::WELDMENT_GUSSETS,
    &super::catalog_domain::WELDMENT_WELDS,
    &super::catalog_domain::WELD_PROFILES,
    &super::catalog_domain::WELD_SYMBOLS,
    &super::catalog_domain::SQL_TABLES,
    &super::catalog_domain::SQL_COLUMNS,
    &super::catalog_domain::ENTITY_BOUNDS,
    &super::catalog_domain::DRAWING_BOUNDS,
];

pub fn table(name: &str) -> Option<&'static TableSchema> {
    TABLES
        .iter()
        .copied()
        .find(|table| table.name.eq_ignore_ascii_case(name.trim()))
}
