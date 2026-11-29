#![allow(unused_imports, unused_macros)]
use super::*;

/// Counts of destinations that skipped a Special group because they are not of
/// that group's class.
#[derive(Default)]
pub(crate) struct SpecialReport {
    pub(crate) text_skipped: usize,
    pub(crate) dimension_skipped: usize,
    pub(crate) hatch_skipped: usize,
}
impl SpecialReport {
    /// A diagnostic suffix naming every skipped group, or the empty string.
    pub(crate) fn note(&self) -> String {
        let mut parts = Vec::new();
        if self.text_skipped > 0 {
            parts.push(format!(
                "text style skipped on {} non-text destination(s)",
                self.text_skipped
            ));
        }
        if self.dimension_skipped > 0 {
            parts.push(format!(
                "dimension style skipped on {} non-dimension destination(s)",
                self.dimension_skipped
            ));
        }
        if self.hatch_skipped > 0 {
            parts.push(format!(
                "hatch properties skipped on {} non-hatch destination(s)",
                self.hatch_skipped
            ));
        }
        if parts.is_empty() {
            String::new()
        } else {
            format!("; {}", parts.join("; "))
        }
    }
}
/// The authoritative source linetype scale: an explicit linetype's own factor
/// is the one the explicit render path resolves, otherwise the attribute field.
pub(crate) fn source_linetype_scale(attributes: &EntityRenderAttributes) -> f64 {
    match &attributes.linetype {
        EntityLineType::Explicit { scale, .. } => sanitize_linetype_scale(*scale),
        EntityLineType::ByBlock | EntityLineType::ByLayer => {
            sanitize_linetype_scale(attributes.linetype_scale)
        }
    }
}
/// Apply the source linetype scale when that Settings toggle is on.
///
/// `plan_entity` cannot express it (the property grammar does not expose the
/// scale), so this adds the sixth property to the same staged change. Both the
/// attribute field and an explicit linetype's inner copy are written, keeping
/// the two authorities the importer keeps in sync.
pub(crate) fn apply_linetype_scale(
    drawing: &DrawingDatabase,
    before: DbEntity,
    change: Option<StagedChange>,
    source_scale: Option<f64>,
) -> Option<StagedChange> {
    let Some(scale) = source_scale else {
        return change;
    };
    let mut attributes = change
        .as_ref()
        .and_then(|change| change.after_attributes.clone())
        .unwrap_or_else(|| drawing.entity_render_attributes(before.id));
    let mut changed = false;
    if sanitize_linetype_scale(attributes.linetype_scale) != scale {
        attributes.linetype_scale = scale;
        changed = true;
    }
    if let EntityLineType::Explicit { scale: inner, .. } = &mut attributes.linetype {
        if sanitize_linetype_scale(*inner) != scale {
            *inner = scale;
            changed = true;
        }
    }
    match change {
        Some(mut change) => {
            if changed {
                change.after_attributes = Some(attributes);
            }
            Some(change)
        }
        None if changed => Some(StagedChange {
            id: before.id,
            before: before.clone(),
            after: before,
            after_attributes: Some(attributes),
        }),
        None => None,
    }
}
pub(crate) fn settings_label(settings: &MatchPropSettings) -> String {
    let mut parts: Vec<&str> = Vec::new();
    if settings.basic {
        if settings.layer {
            parts.push("layer");
        }
        if settings.color {
            parts.push("color");
        }
        if settings.linetype {
            parts.push("linetype");
        }
        if settings.linetype_scale {
            parts.push("linetype scale");
        }
        if settings.lineweight {
            parts.push("lineweight");
        }
        if settings.transparency {
            parts.push("transparency");
        }
    }
    if settings.text_style {
        parts.push("text style");
    }
    if settings.dimension_style {
        parts.push("dimension style");
    }
    if settings.hatch {
        parts.push("hatch");
    }
    if parts.is_empty() {
        "no properties".to_string()
    } else {
        parts.join(", ")
    }
}
/// Name the source entity and the property in the shared parser's refusal.
///
/// The [`CadError`] variant is preserved so the parser's stable `property.*`
/// code and the command-layer classification (a refused input vs. an unsupported
/// value) survive; only the message gains the MATCHPROP context.
pub(crate) fn name_refusal(error: CadError, entity: EntityId, key: &str, value: &str) -> CadError {
    let context = format!(
        "matchprop.source_value: source entity {} cannot paint {key} = '{value}': ",
        entity.0
    );
    match error {
        CadError::InvalidInput(message) => CadError::InvalidInput(format!("{context}{message}")),
        CadError::Unsupported(message) => CadError::Unsupported(format!("{context}{message}")),
        other => other,
    }
}
