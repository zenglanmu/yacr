#![allow(unused_imports, unused_macros)]
use super::*;

/// The identity/reference half of `cad_db::validate_entity`.
///
/// The messages are the validator's own, so a finding reported by pass 1 reads
/// exactly like the detect-only report. Geometry is deliberately **not** checked
/// here: that is object pass 2.
pub(crate) fn reference_error(
    database: &DrawingDatabase,
    id: EntityId,
    entity: &DbEntity,
) -> Option<CadError> {
    if entity.id != id {
        return Some(CadError::Invariant(format!(
            "change key {id:?} does not match entity id {:?}",
            entity.id
        )));
    }
    if entity.object.id.0 != id.0 {
        return Some(CadError::Invariant(format!(
            "entity {id:?} has object id {:?}; the object and entity id must share the same value",
            entity.object.id
        )));
    }
    if database.layer(entity.layer).is_none() {
        return Some(CadError::Invariant(format!(
            "entity {id:?} references missing layer {:?}",
            entity.layer
        )));
    }
    match &entity.space {
        cad_domain::SpaceId::Model => {}
        cad_domain::SpaceId::Paper(layout) => {
            if database.layout(*layout).is_none() {
                return Some(CadError::Invariant(format!(
                    "entity {id:?} references missing layout {layout:?}"
                )));
            }
        }
        cad_domain::SpaceId::Block(block) => {
            if database.block(*block).is_none() {
                return Some(CadError::Invariant(format!(
                    "entity {id:?} references missing block {block:?}"
                )));
            }
        }
    }
    if let cad_domain::SemanticGeometry::Insert { block, .. } = &entity.geometry {
        if database.block(*block).is_none() {
            return Some(CadError::Invariant(format!(
                "entity {id:?} references missing block {block:?}"
            )));
        }
    }
    None
}
/// The three header variables this build can judge.
///
/// `$LTSCALE` must be finite and positive; `$PDSIZE` must be finite (`0` is the
/// documented viewport-relative form); `$DWGCODEPAGE`, when present, must not be
/// blank. All three are stored raw by `cad-db`, so a corrupt header stays
/// observable and this pass reports it instead of normalising it.
pub(crate) fn header_findings(database: &DrawingDatabase) -> Vec<String> {
    let mut findings = Vec::new();
    let scale = database.linetype_scale();
    if !scale.is_finite() || scale <= 0.0 {
        findings.push(format!(
            "header $LTSCALE: {} must be finite and positive",
            ascii_safe(&format!("{scale}"))
        ));
    }
    let size = database.point_display_size();
    if !size.is_finite() {
        findings.push(format!(
            "header $PDSIZE: {} must be finite",
            ascii_safe(&format!("{size}"))
        ));
    }
    if let Some(code_page) = database.code_page() {
        if code_page.trim().is_empty() {
            findings.push("header $DWGCODEPAGE: empty code page".to_string());
        }
    }
    findings
}
/// Block-definition findings: a missing/blank name, a missing member, a member
/// listed twice, or a member stored in another space.
pub(crate) fn block_findings(database: &DrawingDatabase) -> Vec<String> {
    let mut findings = Vec::new();
    for block in database.blocks() {
        let name = database.block_name(block.id).unwrap_or("");
        if name.trim().is_empty() {
            findings.push(format!("block {}: no registered name", block.id.0));
        }
        let mut seen: Vec<EntityId> = Vec::new();
        for member in &block.entities {
            if seen.contains(member) {
                findings.push(format!(
                    "block {}: member {} is listed more than once",
                    block.id.0, member.0
                ));
                continue;
            }
            seen.push(*member);
            match database.entity(*member) {
                None => findings.push(format!(
                    "block {}: member {} does not exist",
                    block.id.0, member.0
                )),
                Some(entity) if entity.space != cad_domain::SpaceId::Block(block.id) => findings
                    .push(format!(
                        "block {}: member {} is stored in another space",
                        block.id.0, member.0
                    )),
                Some(_) => {}
            }
        }
    }
    findings
}
/// Keep a diagnostic message ASCII-only.
///
/// `CadError`'s `Display`/`Debug` can include values copied out of the drawing
/// (a layer or block name), and this report must never depend on the renderer's
/// handling of a control character or a non-ASCII byte. Printable ASCII and the
/// space are kept; everything else becomes `?`, so the message is always a plain
/// ASCII sentence while the reason itself stays visible.
pub(crate) fn ascii_safe(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_graphic() || c == ' ' {
                c
            } else {
                '?'
            }
        })
        .collect()
}
