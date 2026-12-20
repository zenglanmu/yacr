//! The per-cell state byte (`TableCellState`), the storage half of cell locking.
//!
//! The eight bits mirror the DXF `TABLECELL` state group (90) exactly, so a
//! source record round-trips without a second mapping table:
//!
//! | bit | meaning | lock class |
//! |---|---|---|
//! | `0x01` | content locked | content |
//! | `0x02` | content read-only | content |
//! | `0x04` | linked data cell | recorded |
//! | `0x08` | content modified after update | recorded |
//! | `0x10` | format locked | format |
//! | `0x20` | format read-only | format |
//! | `0x40` | format modified after update | recorded |
//!
//! The byte is stored verbatim (`TableCellState(u8)`) so an unmodelled bit is
//! never silently dropped; only the two lock classes decide whether an edit is
//! refused. A lock is the `*_LOCKED` bit alone: `UNLOCK` clears that bit and
//! leaves the `*_READ_ONLY` bit (and the recorded status bits) untouched, which
//! is why the lock and the read-only state are separate bits.
//!
//! The read-only bits are honoured like their lock counterparts for an edit they
//! guard: a content read-only cell refuses a content write, and a format
//! read-only cell refuses a format write. Nothing in this build sets a read-only
//! bit (there is no command for it), but an imported document may carry one and
//! it must not be bypassed.

/// One table cell's state byte (the DXF cell-state bit set).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct TableCellState(pub u8);

impl TableCellState {
    /// No state bit set.
    pub const NONE: TableCellState = TableCellState(0);
    /// The cell's content is locked.
    pub const CONTENT_LOCKED: TableCellState = TableCellState(0x01);
    /// The cell's content is read-only.
    pub const CONTENT_READ_ONLY: TableCellState = TableCellState(0x02);
    /// The cell is linked to an external data table.
    pub const LINKED: TableCellState = TableCellState(0x04);
    /// The content changed after the linked update.
    pub const CONTENT_MODIFIED_AFTER_UPDATE: TableCellState = TableCellState(0x08);
    /// The cell's format is locked.
    pub const FORMAT_LOCKED: TableCellState = TableCellState(0x10);
    /// The cell's format is read-only.
    pub const FORMAT_READ_ONLY: TableCellState = TableCellState(0x20);
    /// The format changed after the linked update.
    pub const FORMAT_MODIFIED_AFTER_UPDATE: TableCellState = TableCellState(0x40);

    /// Every defined bit (the seven state bits; bit `0x80` is not modelled).
    pub const DEFINED: TableCellState = TableCellState(0x7F);

    // CamelCase aliases matching the task/UI vocabulary; the SCREAMING form is
    // the canonical Rust constant name and the two are the same value.
    #[allow(non_upper_case_globals)]
    pub const ContentLocked: TableCellState = Self::CONTENT_LOCKED;
    #[allow(non_upper_case_globals)]
    pub const ContentReadOnly: TableCellState = Self::CONTENT_READ_ONLY;
    #[allow(non_upper_case_globals)]
    pub const Linked: TableCellState = Self::LINKED;
    #[allow(non_upper_case_globals)]
    pub const ContentModifiedAfterUpdate: TableCellState = Self::CONTENT_MODIFIED_AFTER_UPDATE;
    #[allow(non_upper_case_globals)]
    pub const FormatLocked: TableCellState = Self::FORMAT_LOCKED;
    #[allow(non_upper_case_globals)]
    pub const FormatReadOnly: TableCellState = Self::FORMAT_READ_ONLY;
    #[allow(non_upper_case_globals)]
    pub const FormatModifiedAfterUpdate: TableCellState = Self::FORMAT_MODIFIED_AFTER_UPDATE;

    /// The raw stored byte.
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// Build a state from a raw byte, keeping every bit verbatim.
    pub const fn from_bits(bits: u8) -> Self {
        TableCellState(bits)
    }

    /// Whether every bit of `other` is set in this state.
    pub const fn contains(self, other: TableCellState) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether the byte is the default zero state (an unknown bit makes it
    /// non-empty too, so it is still written and raises the format tier).
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Whether a content edit is refused by this state.
    pub const fn blocks_content_edit(self) -> bool {
        self.contains(Self::CONTENT_LOCKED) || self.contains(Self::CONTENT_READ_ONLY)
    }

    /// Whether a format edit is refused by this state.
    pub const fn blocks_format_edit(self) -> bool {
        self.contains(Self::FORMAT_LOCKED) || self.contains(Self::FORMAT_READ_ONLY)
    }

    /// Whether the content lock bit itself is set.
    pub const fn content_locked(self) -> bool {
        self.contains(Self::CONTENT_LOCKED)
    }

    /// Whether the format lock bit itself is set.
    pub const fn format_locked(self) -> bool {
        self.contains(Self::FORMAT_LOCKED)
    }

    /// Set the bits of `other` (returns the new state).
    pub const fn union(self, other: TableCellState) -> Self {
        TableCellState(self.0 | other.0)
    }

    /// Clear the bits of `other` (returns the new state). A clear of the content
    /// lock leaves the content read-only bit alone, and `UNLOCK FORMAT` likewise
    /// leaves the format read-only bit alone.
    pub const fn difference(self, other: TableCellState) -> Self {
        TableCellState(self.0 & !other.0)
    }

    /// Set or clear the content lock bit, keeping every other bit.
    pub const fn with_content_locked(self, locked: bool) -> Self {
        if locked {
            self.union(Self::CONTENT_LOCKED)
        } else {
            self.difference(Self::CONTENT_LOCKED)
        }
    }

    /// Set or clear the format lock bit, keeping every other bit.
    pub const fn with_format_locked(self, locked: bool) -> Self {
        if locked {
            self.union(Self::FORMAT_LOCKED)
        } else {
            self.difference(Self::FORMAT_LOCKED)
        }
    }

    /// The bits that are set, as a stable space-separated token list (the
    /// report/status spelling). Unknown bits are reported as `0x80`-style hex.
    pub fn label(self) -> String {
        const NAMES: [(u8, &str); 7] = [
            (0x01, "content_locked"),
            (0x02, "content_read_only"),
            (0x04, "linked"),
            (0x08, "content_modified"),
            (0x10, "format_locked"),
            (0x20, "format_read_only"),
            (0x40, "format_modified"),
        ];
        let mut parts = Vec::new();
        for (bit, name) in NAMES {
            if self.0 & bit != 0 {
                parts.push(name.to_string());
            }
        }
        if self.0 & !0x7F != 0 {
            parts.push(format!("0x{:02x}", self.0 & !0x7F));
        }
        if parts.is_empty() {
            "none".to_string()
        } else {
            parts.join(" ")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_match_the_dxf_state_byte() {
        assert_eq!(TableCellState::CONTENT_LOCKED.bits(), 0x01);
        assert_eq!(TableCellState::CONTENT_READ_ONLY.bits(), 0x02);
        assert_eq!(TableCellState::LINKED.bits(), 0x04);
        assert_eq!(TableCellState::CONTENT_MODIFIED_AFTER_UPDATE.bits(), 0x08);
        assert_eq!(TableCellState::FORMAT_LOCKED.bits(), 0x10);
        assert_eq!(TableCellState::FORMAT_READ_ONLY.bits(), 0x20);
        assert_eq!(TableCellState::FORMAT_MODIFIED_AFTER_UPDATE.bits(), 0x40);
        assert_eq!(TableCellState::default(), TableCellState::NONE);
        assert!(TableCellState::NONE.is_empty());
    }

    #[test]
    fn lock_classes_are_strictly_separate() {
        let content = TableCellState::CONTENT_LOCKED;
        assert!(content.blocks_content_edit());
        assert!(!content.blocks_format_edit());
        let format = TableCellState::FORMAT_LOCKED;
        assert!(format.blocks_format_edit());
        assert!(!format.blocks_content_edit());
        assert!(TableCellState::CONTENT_READ_ONLY.blocks_content_edit());
        assert!(TableCellState::FORMAT_READ_ONLY.blocks_format_edit());
        assert!(!TableCellState::LINKED.blocks_content_edit());
        assert!(!TableCellState::LINKED.blocks_format_edit());
    }

    #[test]
    fn unlock_clears_only_the_lock_bit_and_keeps_read_only_and_status_bits() {
        let state = TableCellState::CONTENT_LOCKED
            .union(TableCellState::CONTENT_READ_ONLY)
            .union(TableCellState::LINKED)
            .union(TableCellState::CONTENT_MODIFIED_AFTER_UPDATE);
        let unlocked = state.with_content_locked(false);
        assert!(!unlocked.contains(TableCellState::CONTENT_LOCKED));
        assert!(unlocked.contains(TableCellState::CONTENT_READ_ONLY));
        assert!(unlocked.contains(TableCellState::LINKED));
        assert!(unlocked.contains(TableCellState::CONTENT_MODIFIED_AFTER_UPDATE));
        assert!(unlocked.blocks_content_edit(), "read-only still blocks");

        let format = TableCellState::FORMAT_LOCKED
            .union(TableCellState::FORMAT_READ_ONLY)
            .union(TableCellState::FORMAT_MODIFIED_AFTER_UPDATE);
        let unlocked = format.with_format_locked(false);
        assert!(!unlocked.contains(TableCellState::FORMAT_LOCKED));
        assert!(unlocked.contains(TableCellState::FORMAT_READ_ONLY));
        assert!(unlocked.contains(TableCellState::FORMAT_MODIFIED_AFTER_UPDATE));
    }

    #[test]
    fn label_reports_known_and_unknown_bits() {
        assert_eq!(TableCellState::NONE.label(), "none");
        assert_eq!(
            TableCellState::CONTENT_LOCKED
                .union(TableCellState::FORMAT_LOCKED)
                .label(),
            "content_locked format_locked"
        );
        assert_eq!(TableCellState::from_bits(0x80).label(), "0x80");
    }
}
