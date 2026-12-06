#![allow(unused_imports, unused_macros)]
use super::*;

/// Whether every set criterion matches one entity.
pub(crate) fn filter_matches(
    database: &DrawingDatabase,
    entity: &cad_db::DbEntity,
    filter: &SsxFilter,
) -> bool {
    if let Some(wanted) = &filter.block {
        if block_name(database, entity).as_deref() != Some(wanted.as_str()) {
            return false;
        }
    }
    if let Some(wanted) = &filter.color {
        if !color_matches(database, entity, wanted) {
            return false;
        }
    }
    if let Some(wanted) = &filter.entity {
        if !type_matches(entity, wanted) {
            return false;
        }
    }
    if let Some(wanted) = &filter.layer {
        let Some(actual) = database.layer(entity.layer) else {
            return false;
        };
        if !actual.name.eq_ignore_ascii_case(wanted) {
            return false;
        }
    }
    if let Some(wanted) = &filter.ltype {
        let Some(actual) = property_value(database, entity, "linetype") else {
            return false;
        };
        if !actual.eq_ignore_ascii_case(wanted) {
            return false;
        }
    }
    if let Some(wanted) = &filter.style {
        let Some(actual) = style_name(database, entity) else {
            return false;
        };
        if !actual.eq_ignore_ascii_case(wanted) {
            return false;
        }
    }
    if filter.flag && !attributes_follow(&entity.geometry) {
        return false;
    }
    // `thickness` and `vector` are refused before matching.
    true
}
/// Whether the geometry carries block-attribute values (DXF group 66).
///
/// The modelled shape of "attributes follow" is an `INSERT` with at least one
/// [`cad_domain::AttributeValue`]. An imported cell can wrap the reference in a
/// [`cad_domain::SemanticGeometry::Compound`], so the predicate recurses there;
/// a compound cell whose nested INSERT carries attributes matches.
pub(crate) fn attributes_follow(geometry: &cad_domain::SemanticGeometry) -> bool {
    match geometry {
        cad_domain::SemanticGeometry::Insert { attributes, .. } => !attributes.is_empty(),
        cad_domain::SemanticGeometry::Compound(parts) => parts.iter().any(attributes_follow),
        _ => false,
    }
}
/// The canonical colour comparison; a bare ACI number (`1`) means `aci:1`.
pub(crate) fn color_matches(
    database: &DrawingDatabase,
    entity: &cad_db::DbEntity,
    wanted: &str,
) -> bool {
    let Some(actual) = property_value(database, entity, "color") else {
        return false;
    };
    let wanted = wanted.trim();
    if actual.eq_ignore_ascii_case(wanted) {
        return true;
    }
    let digits = wanted.strip_prefix('$').unwrap_or(wanted);
    let digits = digits
        .strip_prefix("aci:")
        .or_else(|| digits.strip_prefix("ACI:"))
        .unwrap_or(digits);
    !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit())
        && actual.eq_ignore_ascii_case(&format!("aci:{digits}"))
}
/// An INSERT's block table name (the `Block` criterion).
pub(crate) fn block_name(database: &DrawingDatabase, entity: &cad_db::DbEntity) -> Option<String> {
    match &entity.geometry {
        cad_domain::SemanticGeometry::Insert { block, .. } => {
            database.block_name(*block).map(str::to_string)
        }
        _ => None,
    }
}
/// The style name an entity's annotation records, for `SSX STYLE`.
///
/// For TEXT/MULTILEADER/DIMENSION this is the resolved **text** style. A TABLE
/// does not store a text style on the entity: its cells carry per-cell styles
/// and the entity carries a **table** style name, so that name is returned
/// deliberately (matching `SSX STYLE <table style>`). The two name spaces are
/// not interchangeable; changing this selection behavior would be a separate
/// documented decision.
pub(crate) fn style_name<'a>(
    database: &'a DrawingDatabase,
    entity: &'a cad_db::DbEntity,
) -> Option<String> {
    match &entity.geometry {
        cad_domain::SemanticGeometry::Text { style, .. } => {
            database.style(*style).map(|style| style.name.clone())
        }
        cad_domain::SemanticGeometry::MultiLeader(leader) => {
            Some(leader.style().text_style_name.clone())
        }
        cad_domain::SemanticGeometry::Dimension(dimension) => {
            Some(dimension.style().text_style_name.clone())
        }
        // A table's annotation style name is the table style name it stores.
        cad_domain::SemanticGeometry::Table(table) => {
            (!table.style_name().is_empty()).then(|| table.style_name().to_string())
        }
        _ => None,
    }
}
pub(crate) fn model_ref(document: DocumentId, entity: EntityId) -> SelectionRef {
    SelectionRef {
        document,
        entity,
        instance: InstancePath::default(),
        sub_element: None,
    }
}
pub(crate) fn space_label(space: &SpaceId) -> &'static str {
    match space {
        SpaceId::Model => "model space",
        SpaceId::Paper(_) => "the active paper layout",
        SpaceId::Block(_) => "block space",
    }
}
