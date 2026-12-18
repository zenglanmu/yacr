//! Bounded multiline style store (`MLSTYLE`), saved with the drawing.
//!
//! The store feeds `MLINE`'s spacing and is persisted in the `.ymodel` header
//! (`document.json` → `variables.multiline_styles`): the session owns the table
//! while a document is open, the snapshot writes it and an open restores it
//! (see [`crate::session_state`]). The cap is [`MULTILINE_STYLE_CAP`] entries;
//! creating one more is an explicit `mlstyle.capacity` refusal, never an
//! eviction that silently changes what a saved style means.
//!
//! Full contract: [`crate::command_id::draw2::MlStyleContract`].

/// The largest number of named multiline styles the session keeps.
pub const MULTILINE_STYLE_CAP: usize = cad_db::MULTILINE_STYLE_CAP;

/// The longest accepted style name, in characters.
const MAX_STYLE_NAME_CHARS: usize = cad_db::MULTILINE_STYLE_NAME_MAX_CHARS;

/// The spacing of the default `STANDARD` style, in drawing units.
pub const DEFAULT_MULTILINE_SPACING: f64 = cad_db::DEFAULT_MULTILINE_SPACING;

/// One named multiline style (name plus line spacing).
#[derive(Debug, Clone, PartialEq)]
pub struct MultilineStyle {
    pub name: String,
    pub spacing: f64,
}

/// The bounded style table plus the current style's index.
#[derive(Debug, Clone)]
pub struct MultilineStyleStore {
    styles: Vec<MultilineStyle>,
    current: usize,
}

impl Default for MultilineStyleStore {
    fn default() -> Self {
        Self {
            styles: vec![MultilineStyle {
                name: "STANDARD".into(),
                spacing: DEFAULT_MULTILINE_SPACING,
            }],
            current: 0,
        }
    }
}

impl MultilineStyleStore {
    pub fn styles(&self) -> &[MultilineStyle] {
        &self.styles
    }

    pub fn current(&self) -> &MultilineStyle {
        // `current` always indexes `styles`: every mutation keeps it in range.
        &self.styles[self.current]
    }

    /// The current style's index into [`Self::styles`].
    pub fn current_index(&self) -> usize {
        self.current
    }

    /// The current style name (the `MLSTYLE LIST` marker).
    pub fn current_name(&self) -> &str {
        &self.current().name
    }

    /// The spacing `MLINE` uses when its payload supplies none.
    pub fn current_spacing(&self) -> f64 {
        self.current().spacing
    }

    /// Replace the whole table from an archive's decoded header block.
    ///
    /// The header codec already validated the rows (non-empty, unique names,
    /// finite positive spacing, current index in range), so nothing is
    /// re-checked or clamped here. An empty row list can only come from a
    /// caller bug: the store keeps its current content instead of fabricating
    /// a style.
    pub fn install(&mut self, styles: Vec<MultilineStyle>, current: usize) {
        if styles.is_empty() {
            return;
        }
        self.current = current.min(styles.len() - 1);
        self.styles = styles;
    }

    /// Create or update one style and make it current.
    ///
    /// The name is trimmed; an existing name matches case-insensitively and
    /// keeps its stored spelling. Every refusal leaves the store untouched.
    pub fn set(&mut self, name: &str, spacing: f64) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty()
            || name.chars().count() > MAX_STYLE_NAME_CHARS
            || name.chars().any(|c| c == '\n' || c == '\r')
        {
            return Err(format!(
                "mlstyle.invalid_name: the style name must be a non-empty single line of at \
                 most {MAX_STYLE_NAME_CHARS} characters"
            ));
        }
        if !spacing.is_finite() || spacing <= 0.0 {
            return Err(format!(
                "mlstyle.invalid_spacing: spacing must be finite and > 0, got {spacing}"
            ));
        }
        if let Some(index) = self
            .styles
            .iter()
            .position(|style| style.name.eq_ignore_ascii_case(name))
        {
            self.styles[index].spacing = spacing;
            self.current = index;
            return Ok(());
        }
        if self.styles.len() >= MULTILINE_STYLE_CAP {
            return Err(format!(
                "mlstyle.capacity: the session already holds the maximum of \
                 {MULTILINE_STYLE_CAP} multiline styles"
            ));
        }
        self.styles.push(MultilineStyle {
            name: name.to_string(),
            spacing,
        });
        self.current = self.styles.len() - 1;
        Ok(())
    }
}
