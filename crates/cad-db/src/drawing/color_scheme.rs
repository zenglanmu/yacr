//! Document-level area color scheme (`tables/color-schemes.json`, `.ymodel`
//! minor 104).
//!
//! The table holds one scheme row:
//!
//! ```json
//! {
//!   "name": "Area",
//!   "rules": [
//!     { "label": "Small", "min": 0.0, "max": 10.0, "color": "#3C6E9A" }
//!   ]
//! }
//! ```
//!
//! * This slice maintains the single `"Area"` scheme only; `name` must be
//!   exactly `"Area"`. The table is written only when a scheme exists, so a
//!   document without one keeps its lower minor; an absent table is the "no
//!   color scheme" state (`None`).
//! * `rules` holds `1..=256` rules sorted by `(min, label)`: the `min` value is
//!   compared with `f64::total_cmp`, then the label in code-point order. Each
//!   label is `1..=32` characters, stored trimmed, without control characters;
//!   duplicate labels are refused. Rule ranges are half-open `[min, max)` with
//!   `0 <= min < max <= 1e9`; ranges **may overlap** and the first rule in
//!   `(min, label)` order whose range contains an area wins.
//! * `color` is stored canonically as uppercase `#RRGGBB`. The command parser
//!   accepts `#RRGGBB` or `RRGGBB` case-insensitively and normalizes before
//!   reaching this module; the stored codec requires the canonical form.
//!
//! The codec is strict: a present table must hold exactly one row object with
//! exactly the two keys, and an empty table, duplicate row, unknown/missing key,
//! wrong type, invalid rule, duplicate label or unsorted rule list is a refused
//! document rather than a silently dropped setting.
//!
//! A write replaces the whole slot as **one** revision and one
//! `tables/color-schemes.json` dirty mark; an identical write is refused as
//! `colorscheme.no_change`. The `COLORSCHEME` command treats identical content
//! as a no-op before reaching this path, so no revision is recorded for it.
//!
//! # Undo
//!
//! The scheme table is not recorded in the drawing undo history by the
//! `COLORSCHEME` command (the table is document settings, like the cover,
//! phasing and configuration tables, and no history lane exists for it in this
//! slice). The patch/inverse helpers below replay a whole-slot change for
//! future history wiring and for database-level contract tests; they are not an
//! undo step by themselves.

use serde_json::{Map, Value};

use cad_domain::{CadError, CadResult, Revision, TransactionId};

use super::DrawingDatabase;
use crate::scope::TableKind;
use crate::{ChangeScope, ChangeSet};

/// The only color scheme this slice maintains.
pub const COLOR_SCHEME_NAME: &str = "Area";
/// Longest accepted rule label, in characters.
pub const COLOR_SCHEME_LABEL_MAX_CHARS: usize = 32;
/// Largest accepted number of rules in one scheme.
pub const COLOR_SCHEME_MAX_RULES: usize = 256;
/// Largest accepted area bound (exclusive upper bound of the range).
pub const COLOR_SCHEME_MAX_AREA: f64 = 1_000_000_000.0;

/// One color scheme rule: a half-open area range `[min, max)` with a color.
#[derive(Debug, Clone, PartialEq)]
pub struct ColorSchemeRule {
    /// Rule label (trimmed, unique within the scheme).
    pub label: String,
    /// Inclusive lower bound of the area range.
    pub min: f64,
    /// Exclusive upper bound of the area range.
    pub max: f64,
    /// Canonical uppercase `#RRGGBB` color.
    pub color: String,
}

impl ColorSchemeRule {
    /// Build a validated rule, trimming the label and normalizing the color.
    pub fn new(label: &str, min: f64, max: f64, color: &str) -> CadResult<Self> {
        let label = label.trim().to_string();
        let color = normalize_color(color).ok_or_else(|| {
            invalid_code(
                "colorscheme.color",
                format!("{color:?} must be #RRGGBB or RRGGBB"),
            )
        })?;
        let rule = ColorSchemeRule {
            label,
            min,
            max,
            color,
        };
        rule.validate()?;
        Ok(rule)
    }

    /// Validate the stored rule (trimmed label, bounds, canonical color).
    pub fn validate(&self) -> CadResult<()> {
        validate_stored_label(&self.label)?;
        if !self.min.is_finite() || self.min < 0.0 || self.min > COLOR_SCHEME_MAX_AREA {
            return Err(invalid_code(
                "colorscheme.min",
                format!(
                    "the rule minimum must be finite and in [0, {COLOR_SCHEME_MAX_AREA}], got {}",
                    self.min
                ),
            ));
        }
        if !self.max.is_finite() || self.max < 0.0 || self.max > COLOR_SCHEME_MAX_AREA {
            return Err(invalid_code(
                "colorscheme.max",
                format!(
                    "the rule maximum must be finite and in [0, {COLOR_SCHEME_MAX_AREA}], got {}",
                    self.max
                ),
            ));
        }
        if self.min >= self.max {
            return Err(invalid_code(
                "colorscheme.max",
                format!(
                    "the rule maximum must be greater than its minimum ({} >= {})",
                    self.min, self.max
                ),
            ));
        }
        if normalize_color(&self.color).as_deref() != Some(self.color.as_str()) {
            return Err(invalid_code(
                "colorscheme.color",
                format!(
                    "the stored color {:?} is not the canonical uppercase #RRGGBB form",
                    self.color
                ),
            ));
        }
        Ok(())
    }

    /// The rule's color as RGB bytes; `None` for an unvalidated non-canonical
    /// color.
    pub fn color_rgb(&self) -> Option<[u8; 3]> {
        color_rgb(&self.color)
    }

    /// Whether the half-open range `[min, max)` contains `area`.
    pub fn covers(&self, area: f64) -> bool {
        self.min <= area && area < self.max
    }

    /// Encode one row: exactly `label`, `min`, `max` and `color`.
    pub fn to_json(&self) -> Value {
        let mut row = Map::new();
        row.insert("label".into(), Value::from(self.label.clone()));
        row.insert("min".into(), Value::from(self.min));
        row.insert("max".into(), Value::from(self.max));
        row.insert("color".into(), Value::from(self.color.clone()));
        Value::Object(row)
    }

    /// Decode one rule strictly; unknown, missing or malformed fields are
    /// refused rather than defaulted.
    pub fn from_json(value: &Value) -> CadResult<Self> {
        let Value::Object(row) = value else {
            return Err(invalid("a rule must be a JSON object"));
        };
        if let Some(key) = row
            .keys()
            .find(|key| !matches!(key.as_str(), "label" | "min" | "max" | "color"))
        {
            return Err(invalid(format!("unknown field {key:?}")));
        }
        let label = row
            .get("label")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("label: expected a string"))?;
        let min = row
            .get("min")
            .and_then(Value::as_f64)
            .ok_or_else(|| invalid("min: expected a number"))?;
        let max = row
            .get("max")
            .and_then(Value::as_f64)
            .ok_or_else(|| invalid("max: expected a number"))?;
        let color = row
            .get("color")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("color: expected a string"))?;
        let rule = ColorSchemeRule {
            label: label.to_string(),
            min,
            max,
            color: color.to_string(),
        };
        rule.validate()?;
        Ok(rule)
    }
}

/// One persisted color scheme (`tables/color-schemes.json`).
#[derive(Debug, Clone, PartialEq)]
pub struct ColorScheme {
    /// Scheme name; this slice accepts only `"Area"`.
    pub name: String,
    /// Rules sorted by `(min, label)`.
    pub rules: Vec<ColorSchemeRule>,
}

impl ColorScheme {
    /// Build a validated scheme, sorting the rules by `(min, label)`.
    pub fn new(name: &str, mut rules: Vec<ColorSchemeRule>) -> CadResult<Self> {
        rules.sort_by(|a, b| a.min.total_cmp(&b.min).then_with(|| a.label.cmp(&b.label)));
        let scheme = ColorScheme {
            name: name.to_string(),
            rules,
        };
        scheme.validate()?;
        Ok(scheme)
    }

    /// Validate the stored scheme (name, non-empty bounded rules, unique
    /// labels and already sorted by `(min, label)`).
    pub fn validate(&self) -> CadResult<()> {
        if self.name != COLOR_SCHEME_NAME {
            return Err(invalid(format!(
                "the only supported color scheme is {COLOR_SCHEME_NAME:?}, got {:?}",
                self.name
            )));
        }
        if self.rules.is_empty() {
            return Err(invalid("the rule list must contain at least one rule"));
        }
        if self.rules.len() > COLOR_SCHEME_MAX_RULES {
            return Err(invalid(format!(
                "the rule list holds {} entries, more than the {COLOR_SCHEME_MAX_RULES} allowed",
                self.rules.len()
            )));
        }
        for rule in &self.rules {
            rule.validate()?;
        }
        for (index, rule) in self.rules.iter().enumerate() {
            if self.rules[..index]
                .iter()
                .any(|other| other.label == rule.label)
            {
                return Err(invalid_code(
                    "colorscheme.label",
                    format!("the rule label {:?} appears more than once", rule.label),
                ));
            }
        }
        for pair in self.rules.windows(2) {
            let ordered = pair[0]
                .min
                .total_cmp(&pair[1].min)
                .then_with(|| pair[0].label.cmp(&pair[1].label));
            if !ordered.is_lt() {
                return Err(invalid(format!(
                    "the rules are not sorted by (min, label): {:?} at {} precedes {:?} at {}",
                    pair[0].label, pair[0].min, pair[1].label, pair[1].min
                )));
            }
        }
        Ok(())
    }

    /// The color of the first rule (in `(min, label)` order) whose half-open
    /// range contains `area`, or `None` when no rule matches.
    pub fn rule_color_for_area(&self, area: f64) -> Option<[u8; 3]> {
        self.rules
            .iter()
            .find(|rule| rule.covers(area))
            .and_then(ColorSchemeRule::color_rgb)
    }

    /// Encode the one table row: exactly `name` and `rules`.
    pub fn to_json(&self) -> Value {
        let mut row = Map::new();
        row.insert("name".into(), Value::from(self.name.clone()));
        row.insert(
            "rules".into(),
            Value::Array(self.rules.iter().map(ColorSchemeRule::to_json).collect()),
        );
        Value::Object(row)
    }

    /// Decode one row strictly; unknown, missing, unsorted or malformed content
    /// is refused rather than repaired.
    pub fn from_json(value: &Value) -> CadResult<Self> {
        let Value::Object(row) = value else {
            return Err(invalid("the color scheme row must be a JSON object"));
        };
        if let Some(key) = row
            .keys()
            .find(|key| !matches!(key.as_str(), "name" | "rules"))
        {
            return Err(invalid(format!("unknown field {key:?}")));
        }
        let name = row
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| invalid("name: expected a string"))?;
        let rows = row
            .get("rules")
            .and_then(Value::as_array)
            .ok_or_else(|| invalid("rules: expected an array of rules"))?;
        let mut rules = Vec::with_capacity(rows.len());
        for (index, rule) in rows.iter().enumerate() {
            let rule = ColorSchemeRule::from_json(rule)
                .map_err(|error| invalid(format!("rules[{index}]: {error}")))?;
            rules.push(rule);
        }
        let scheme = ColorScheme {
            name: name.to_string(),
            rules,
        };
        scheme.validate()?;
        Ok(scheme)
    }
}

/// A reversible color-scheme write (whole slot before/after).
#[derive(Debug, Clone, PartialEq)]
pub struct ColorSchemePatch {
    /// The slot before the write.
    pub before: Option<ColorScheme>,
    /// The slot after the write.
    pub after: Option<ColorScheme>,
}

impl ColorSchemePatch {
    /// The inverse patch (undo/redo replay).
    pub fn inverse(&self) -> ColorSchemePatch {
        ColorSchemePatch {
            before: self.after.clone(),
            after: self.before.clone(),
        }
    }
}

fn invalid(detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("colorscheme.invalid: {}", detail.into()))
}

fn invalid_code(code: &str, detail: impl Into<String>) -> CadError {
    CadError::InvalidInput(format!("{code}: {}", detail.into()))
}

fn validate_stored_label(label: &str) -> CadResult<()> {
    if label != label.trim()
        || label.is_empty()
        || label.chars().count() > COLOR_SCHEME_LABEL_MAX_CHARS
        || label.chars().any(char::is_control)
    {
        return Err(invalid_code(
            "colorscheme.label",
            format!(
                "a rule label must be 1..={COLOR_SCHEME_LABEL_MAX_CHARS} characters without \
                 control characters or surrounding whitespace"
            ),
        ));
    }
    Ok(())
}

/// Normalize `#RRGGBB` or `RRGGBB` case-insensitively to uppercase `#RRGGBB`.
pub fn normalize_color(color: &str) -> Option<String> {
    let raw = color.trim();
    let hex = raw.strip_prefix('#').unwrap_or(raw);
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    Some(format!("#{}", hex.to_ascii_uppercase()))
}

/// Parse a canonical `#RRGGBB` color into RGB bytes.
fn color_rgb(color: &str) -> Option<[u8; 3]> {
    let hex = color.strip_prefix('#')?;
    if hex.len() != 6 {
        return None;
    }
    let byte = |start: usize| u8::from_str_radix(hex.get(start..start + 2)?, 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

impl DrawingDatabase {
    /// The document's color scheme, or `None` when no scheme is stored.
    pub fn color_schemes(&self) -> Option<ColorScheme> {
        self.color_scheme.clone()
    }

    /// Validate and apply a whole color-scheme record as one revision.
    pub fn apply_color_scheme(
        &mut self,
        next: ColorScheme,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        self.apply_color_scheme_slot(Some(next), transaction, reason)
    }

    /// Apply one whole-slot color-scheme patch (a replay path).
    pub fn apply_color_scheme_patches(
        &mut self,
        patches: &[ColorSchemePatch],
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        let [patch] = patches else {
            return Err(CadError::InvalidInput(
                "colorscheme.invalid_patch: a color scheme step carries exactly one whole-slot \
                 patch"
                    .into(),
            ));
        };
        if patch.before != self.color_scheme {
            return Err(CadError::InvalidInput(
                "colorscheme.stale_patch: the patch's before slot is not the current one".into(),
            ));
        }
        self.apply_color_scheme_slot(patch.after.clone(), transaction, reason)
    }

    fn apply_color_scheme_slot(
        &mut self,
        next: Option<ColorScheme>,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        if let Some(scheme) = &next {
            scheme.validate()?;
        }
        if next == self.color_scheme {
            return Err(CadError::InvalidInput(
                "colorscheme.no_change: the write would not change the color scheme".into(),
            ));
        }
        let before = self.revision;
        self.color_scheme = next;
        let after = Revision(before.0 + 1);
        self.revision = after;
        let mut scope = ChangeScope::default();
        scope.table(TableKind::ColorScheme);
        Ok(ChangeSet {
            database: self.id,
            before,
            after,
            transaction,
            reason: reason.to_string(),
            changes: Vec::new(),
            scope,
        })
    }
}

impl crate::DrawingDatabaseBuilder {
    /// Install the decoded color scheme (a load path).
    pub fn set_color_scheme(&mut self, scheme: Option<ColorScheme>) -> CadResult<()> {
        if let Some(scheme) = &scheme {
            scheme.validate()?;
        }
        self.database.color_scheme = scheme;
        Ok(())
    }
}
