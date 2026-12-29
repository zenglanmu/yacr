//! `COLORSCHEME <label> <min> <max> <color>`: the document's area color scheme.
//!
//! The scheme is the single `"Area"` scheme stored as one document table row
//! `tables/color-schemes.json` (`{ "name": "Area", "rules": [ { "label",
//! "min", "max", "color" }, ... ] }`, `.ymodel` minor 104). The command upserts
//! one rule by label: an existing rule with the same label is replaced, a new
//! label is inserted, and the rule list is kept sorted by `(min, label)`.
//!
//! * `label` is trimmed and must be `1..=32` characters without control
//!   characters (`colorscheme.label`).
//! * `min` and `max` must be finite with `0 <= min < max <= 1e9`
//!   (`colorscheme.min` / `colorscheme.max`); the range is half-open
//!   `[min, max)`. Overlapping ranges are allowed: `COLORFILLLEGEND` uses the
//!   first rule in `(min, label)` order whose range contains a room's area.
//! * `color` is `#RRGGBB` or `RRGGBB`, case-insensitive, normalized to
//!   uppercase `#RRGGBB` (`colorscheme.color`).
//! * A payload that is not this command is refused (`colorscheme.payload`).
//!
//! Every refusal happens before the document is touched.
//!
//! A write replaces the scheme as one database revision with one
//! `TableKind::ColorScheme` dirty mark. Writing content identical to the stored
//! scheme is a no-op: it leaves the revision unchanged and still answers
//! `colorscheme.applied` with a "nothing was written" message. Every successful
//! command answers `colorscheme.applied` with the rule and the rule count.
//!
//! # Undo
//!
//! The color scheme is document settings held in the same `cad-db` side-table
//! family as the cover, phasing and configuration tables, and this slice adds
//! no undo-history lane for it (`cad-history` owns the per-table patch lanes).
//! The command therefore changes one revision and no undo step is recorded;
//! `UNDO` leaves the color scheme as written. The database exposes
//! `ColorSchemePatch` / `apply_color_scheme_patches` for the future history
//! wiring. Save/reopen and new/close still carry the table through the ordinary
//! snapshot path.

use super::*;

impl Application {
    /// Apply one `COLORSCHEME <label> <min> <max> <color>` command.
    pub(crate) fn set_color_scheme(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::ColorScheme(input)) => input,
            _ => {
                return Err(invalid(
                    "colorscheme.payload",
                    "COLORSCHEME takes <label> <min> <max> <color>",
                ))
            }
        };
        let rule = cad_db::ColorSchemeRule::new(&input.label, input.min, input.max, &input.color)?;
        let current = self
            .workspace
            .documents
            .get(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?
            .drawing
            .color_schemes();
        let mut rules = current
            .as_ref()
            .map(|scheme| scheme.rules.clone())
            .unwrap_or_default();
        match rules
            .iter_mut()
            .find(|existing| existing.label == rule.label)
        {
            Some(existing) => *existing = rule.clone(),
            None => rules.push(rule.clone()),
        }
        let next = cad_db::ColorScheme::new(cad_db::COLOR_SCHEME_NAME, rules)?;
        if current.as_ref() == Some(&next) {
            return Ok(color_scheme_outcome(format!(
                "COLORSCHEME: `{}` covers [{}, {}) with {}; {} rule(s) in the `{}` scheme \
                 (nothing was written)",
                rule.label,
                rule.min,
                rule.max,
                rule.color,
                next.rules.len(),
                next.name
            )));
        }
        let transaction = crate::app_drawing::next_transaction_id();
        let document = self
            .workspace
            .documents
            .get_mut(&command.document)
            .ok_or_else(|| CadError::InvalidInput("document not open".into()))?;
        std::sync::Arc::make_mut(&mut document.drawing).apply_color_scheme(
            next.clone(),
            transaction,
            "COLORSCHEME",
        )?;
        Ok(color_scheme_outcome(format!(
            "COLORSCHEME: `{}` covers [{}, {}) with {}; {} rule(s) in the `{}` scheme",
            rule.label,
            rule.min,
            rule.max,
            rule.color,
            next.rules.len(),
            next.name
        )))
    }
}

fn color_scheme_outcome(message: String) -> CommandOutcome {
    CommandOutcome {
        objects: Vec::new(),
        changes: None,
        diagnostics: vec![Diagnostic {
            object: None,
            code: "colorscheme.applied".into(),
            message,
        }],
        measurement: None,
        point_report: None,
    }
}
