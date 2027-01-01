/// The most child fields one host row may carry. A hand-authored template is
/// far smaller; the bound only stops a corrupt archive from allocating without
/// limit. The bound counts every field entry in the row, the template's direct
/// children plus every nested child field below them (an `AcExpr` field's
/// operand fields, their own operands, …).
pub const MAX_FIELDS_PER_HOST: usize = 64;

/// The deepest nested child-field tree accepted below one row field. An
/// `AcExpr` field stores its operand fields as its own children, and an operand
/// may itself carry children; the bound stops a corrupt archive or a damaged
/// source FIELD tree from recursing without end. `UPDATEFIELD` evaluates no
/// deeper than 8 levels (a separate evaluation bound).
pub const MAX_FIELD_NESTING_DEPTH: usize = 16;

/// The most `%<\_ObjIdx N>%` referenced objects one field may carry (and the
/// exclusive bound on their `N` index). One FIELD object's referenced-object
/// list is short in practice; the bound stops a corrupt archive from
/// allocating without limit. `N` indexes the FIELD's referenced-object list,
/// so an archive entry must also fit this range to be writable again.
pub const MAX_FIELD_OBJECT_REFS: usize = 64;

/// One `%<\_ObjIdx N>%` referenced object of one field.
///
/// The FIELD object keeps a list of referenced-object handles; a code marker
/// `%<\_ObjIdx N>%` names entry `N` of that list. This row models the entries
/// the connector resolved to imported entities (for the supported cross-table
/// `AcExpr` form, the target `TABLE` entity): `index` is the marker's `N` and
/// `entity` the imported entity the handle mapped to. An entry the connector
/// could not resolve is omitted, so evaluation reports `NotEvaluated` instead
/// of addressing a guessed table. Stored as the optional `object_refs` array
/// of a `tables/fields.json` field object (`.ymodel` minor 130); a field
/// without object references omits the key and keeps the older payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldObjectRef {
    /// The 0-based index into the FIELD's referenced-object list (the
    /// `%<\_ObjIdx N>%` marker's `N`); entries are stored strictly increasing.
    pub index: usize,
    /// The imported entity the referenced-object handle resolved to.
    pub entity: EntityId,
}

/// Where one field row lives on its host entity.
///
/// The plain [`Self::Entity`] host is a `TEXT`/`MTEXT` entity's body.
/// [`Self::AttributeDefinition`] is an `ATTDEF` entity's default value (the
/// same entity key, a different text slot); the other two hosts name a part of
/// a multi-text entity: one `TABLE` cell (0-based row/column on the table
/// entity) or one concrete `INSERT` attribute value (0-based position in the
/// insert's `attributes` list). Only the plain entity host keeps the original
/// minor-72 payload; the ATTDEF, table-cell and insert-attribute hosts carry
/// the `host` key and the `.ymodel` minor 120 tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FieldHostKind {
    /// The host `TEXT`/`MTEXT` entity's own text.
    Entity,
    /// The host `ATTDEF` entity's default value.
    AttributeDefinition,
    /// One `TABLE` cell on the host table entity.
    TableCell { row: usize, column: usize },
    /// One `INSERT` attribute value on the host insert entity.
    Attribute { index: usize },
}

/// One child field of a `_text` container.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldSpan {
    /// First byte of the cached display inside the host text.
    pub start: usize,
    /// One past the last byte of the cached display inside the host text.
    pub end: usize,
    /// The field evaluator id (`AcVar`, `AcVar.16.2`, `_text`, ...).
    pub evaluator: String,
    /// The full field code, including its `\f "..."` format suffix.
    pub code: String,
    /// The stored field format (acadrust `Field.format` / value format).
    pub format: String,
    /// The stored evaluation option bit set (acadrust `evaluation_option`).
    pub evaluation_option: i32,
    /// The raw cached display value (unescaped, even for MTEXT).
    pub display: String,
    /// Nested child fields of this field, in the FIELD object's
    /// `%<\_FldIdx N>%` child order (an `AcExpr` field's operand fields, their
    /// own operands, …). Empty for a leaf field (`AcVar`, `AcObjProp`, …) and
    /// for every pre-125 row. The `.ymodel` minor 125 tier (§
    /// `FieldChild` below).
    pub children: Vec<FieldChild>,
    /// The field's `%<\_ObjIdx N>%` referenced objects resolved to imported
    /// entities, in `N` order. Empty for fields without object references (and
    /// for every pre-130 row); the optional `object_refs` key of a field object
    /// is the `.ymodel` minor 130 tier.
    pub object_refs: Vec<FieldObjectRef>,
}

/// One nested child field (a field below a row's direct child).
///
/// The children of an `AcExpr` field are its operand fields: the formula's
/// `%<\_FldIdx N>%` markers name this list in `N` order. A nested child has no
/// span in the host text (only the row's direct children appear in the host
/// text); it records the same definition keys as a [`FieldSpan`] without a
/// host location, plus its own nested children. Stored as the optional
/// `children` array of a `tables/fields.json` field object (`.ymodel` minor
/// 125); a row without nested children omits the key and keeps the older
/// minor-72/minor-120 payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldChild {
    /// The field evaluator id (`AcVar`, `AcExpr`, `AcObjProp`, …).
    pub evaluator: String,
    /// The full field code (including any `\f "..."` format suffix and
    /// `%<\_FldIdx N>%` operands).
    pub code: String,
    /// The stored field format (acadrust `Field.format` / value format).
    pub format: String,
    /// The stored evaluation option bit set (acadrust `evaluation_option`).
    pub evaluation_option: i32,
    /// The raw cached display value.
    pub display: String,
    /// This nested child's own nested children, in `%<\_FldIdx N>%` order.
    pub children: Vec<FieldChild>,
    /// This nested child's `%<\_ObjIdx N>%` referenced objects resolved to
    /// imported entities, in `N` order; empty for a child without object
    /// references. Stored as the optional `object_refs` key (minor 130).
    pub object_refs: Vec<FieldObjectRef>,
}

/// One host entity's field template and children.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldRow {
    /// The host entity (`TEXT`/`MTEXT`, `ATTDEF`, `TABLE` or `INSERT`).
    pub entity: EntityId,
    /// Which text on the host entity this row describes
    /// ([`FieldHostKind::Entity`] for a `TEXT`/`MTEXT` host).
    pub host: FieldHostKind,
    /// The `_text` container code (literal text plus `%<\_FldIdx N>%` markers).
    pub template: String,
    /// Whether the host is MTEXT (field displays escape backslashes in text).
    pub mtext: bool,
    /// Child fields in template order; index `i` is marker `%<\_FldIdx i>%`.
    pub fields: Vec<FieldSpan>,
}

fn is_marker_start(text: &str) -> bool {
    text.starts_with("%<")
}

/// Split a template into its literal segments and child indices.
///
/// Returns `(literals, indices)` where `literals.len() == indices.len() + 1`.
/// Every `%<` must open a well-formed `%<\_FldIdx N>%` marker; anything else
/// (a literal `%<`, a truncated marker, another marker family) is refused so a
/// template this model cannot round-trip is never stored.
fn split_template(template: &str) -> Option<(Vec<String>, Vec<usize>)> {
    let mut literals = Vec::new();
    let mut indices = Vec::new();
    let mut rest = template;
    loop {
        if let Some(at) = rest.find("%<") {
            if !is_marker_start(&rest[at..]) {
                return None;
            }
            literals.push(rest[..at].to_string());
            let after = &rest[at..];
            let end = after.find(">%")?;
            let inner = after[2..end].trim();
            let number = inner
                .strip_prefix("\\_FldIdx")?
                .trim()
                .parse::<usize>()
                .ok()?;
            if inner != format!("\\_FldIdx {number}") {
                return None;
            }
            indices.push(number);
            rest = &after[end + 2..];
        } else {
            literals.push(rest.to_string());
            break;
        }
    }
    Some((literals, indices))
}

fn escape_mtext(value: &str) -> String {
    value.replace('\\', "\\\\")
}

fn unescape_mtext(escaped: &str) -> Option<String> {
    let mut out = String::with_capacity(escaped.len());
    let mut chars = escaped.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                _ => return None,
            }
        } else {
            out.push(ch);
        }
    }
    Some(out)
}
