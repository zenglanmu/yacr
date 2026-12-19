//! Bounded named page-setup storage (`PAGESETUP SAVE|RENAME|DELETE`).
//!
//! A named page setup is a **drawing-level library row**: the plot fields of one
//! captured page ([`cad_db::NamedPageSetup`]) under a user-chosen name. AutoCAD
//! saves the named page-setup library **in the drawing**, so this store is
//! persisted through the `.ymodel` header (`document.json` →
//! `variables.page_setups`, see `cad_db::DocumentPageSetups`): the session owns
//! the live store, the save path writes it (`SnapshotInput::build`) and an open
//! restores it (`install_snapshot`). The store is therefore still the single
//! bounded authority a command reads and writes; only the archive seed lives
//! elsewhere.
//!
//! Applying a library entry is **not** this store's job: `PAGESETUP <layout>
//! <paper> …` writes the layout's own `PLOTSETTINGS` row, exactly as before, so
//! a library entry can be applied to any layout and a layout's stored record can
//! be captured under a new name.
//!
//! ## Bounds
//!
//! [`PAGE_SETUP_CAP`] = **32** entries. When the store is full the oldest entry
//! is dropped, so a session cannot grow an unbounded library by saving in a
//! loop.
//!
//! ## Names
//!
//! Names are stored trimmed and resolved **exactly first, then by a unique ASCII
//! case-insensitive match**, the same rule the layer-state store and the layer
//! table use. Saving an existing name (case-insensitively) replaces that entry
//! and moves it to the newest position — the Plot dialog's `Add` overwrite rule
//! — so a name always addresses one entry. Renaming onto an existing name is
//! refused (`pagesetup.name_duplicate`) instead of silently merging two entries.

use std::collections::VecDeque;

use cad_db::NamedPageSetup;
use cad_domain::{CadError, CadResult};

/// How many named page setups a session retains.
pub const PAGE_SETUP_CAP: usize = 32;

/// The bounded named page-setup library.
///
/// A plain value type: no database, no history, no I/O, no persistence.
#[derive(Debug, Clone, Default)]
pub struct PageSetupLibrary {
    setups: VecDeque<NamedPageSetup>,
}

impl PageSetupLibrary {
    /// An empty library.
    pub fn new() -> Self {
        Self::default()
    }

    /// The maximum number of entries retained.
    pub fn cap(&self) -> usize {
        PAGE_SETUP_CAP
    }

    /// How many entries are currently retained.
    pub fn len(&self) -> usize {
        self.setups.len()
    }

    /// Whether no entry is retained.
    pub fn is_empty(&self) -> bool {
        self.setups.is_empty()
    }

    /// The retained entries in save order, oldest first.
    pub fn setups(&self) -> impl Iterator<Item = &NamedPageSetup> + '_ {
        self.setups.iter()
    }

    /// Resolve a name: exact match first, then a unique case-insensitive one.
    ///
    /// `None` covers "unknown" and, defensively, "ambiguous" — the store never
    /// creates case-only duplicates through [`Self::save`], so a real caller
    /// only ever sees the unknown case.
    pub fn resolve(&self, name: &str) -> Option<&NamedPageSetup> {
        let name = name.trim();
        if let Some(found) = self.setups.iter().find(|setup| setup.name == name) {
            return Some(found);
        }
        let mut matches = self
            .setups
            .iter()
            .filter(|setup| setup.name.eq_ignore_ascii_case(name));
        let first = matches.next()?;
        matches.next().is_none().then_some(first)
    }

    /// Save (or replace, case-insensitively) one entry and return whether an
    /// existing entry was replaced.
    ///
    /// A replacement is removed from its old position and appended as the newest
    /// entry, so the list reflects save order. When the store is at
    /// [`PAGE_SETUP_CAP`] the oldest remaining entry is dropped. The entry's own
    /// fields are validated by the caller
    /// ([`cad_db::NamedPageSetup::from_plot_record`] / `validate`); this method
    /// only owns ordering, the cap and the name rule.
    pub fn save(&mut self, setup: NamedPageSetup) -> bool {
        let name = setup.name.trim().to_string();
        if let Some(index) = self
            .setups
            .iter()
            .position(|stored| stored.name.eq_ignore_ascii_case(&name))
        {
            self.setups.remove(index);
            self.setups.push_back(NamedPageSetup { name, ..setup });
            return true;
        }
        if self.setups.len() >= PAGE_SETUP_CAP {
            self.setups.pop_front();
        }
        self.setups.push_back(NamedPageSetup { name, ..setup });
        false
    }

    /// Rename one entry, preserving its position in save order.
    ///
    /// An unknown name is `pagesetup.unknown_name`; renaming onto an entry with
    /// the same name (case-insensitively) is `pagesetup.name_duplicate`. A
    /// case-only rename of the same entry is allowed and rewrites the stored
    /// spelling.
    pub fn rename(&mut self, old: &str, new: &str) -> CadResult<()> {
        cad_db::validate_page_setup_name(new)?;
        let new = new.trim().to_string();
        let Some(index) = self
            .setups
            .iter()
            .position(|setup| setup.name.eq_ignore_ascii_case(old.trim()))
        else {
            return Err(CadError::InvalidInput(format!(
                "pagesetup.unknown_name: no page setup named {:?}",
                old.trim()
            )));
        };
        if let Some(other) = self
            .setups
            .iter()
            .position(|setup| setup.name.eq_ignore_ascii_case(&new))
        {
            if other != index {
                return Err(CadError::InvalidInput(format!(
                    "pagesetup.name_duplicate: a page setup named {new:?} already exists"
                )));
            }
        }
        if let Some(setup) = self.setups.get_mut(index) {
            setup.name = new;
        }
        Ok(())
    }

    /// Remove one entry, returning whether it existed.
    pub fn remove(&mut self, name: &str) -> bool {
        let Some(index) = self
            .setups
            .iter()
            .position(|setup| setup.name.eq_ignore_ascii_case(name.trim()))
        else {
            return false;
        };
        self.setups.remove(index);
        true
    }

    /// Replace the whole library with the entries decoded from an archive.
    ///
    /// The header codec already validated the names, their uniqueness and the
    /// cap, so this installs the rows in their stored order without a second
    /// validation pass; the documented cap is still enforced by dropping the
    /// oldest rows, exactly as [`Self::save`] does when the store is full.
    pub fn install(&mut self, setups: Vec<NamedPageSetup>) {
        self.setups = setups.into();
        while self.setups.len() > PAGE_SETUP_CAP {
            self.setups.pop_front();
        }
    }

    /// The live entries as the header block shape.
    ///
    /// The session store keeps trimmed, unique names inside its cap, so this
    /// cannot refuse; a refusal would mean a corrupt session store, and the
    /// fallback is the documented empty library rather than a half-written
    /// header.
    pub fn document_block(&self) -> cad_db::DocumentPageSetups {
        cad_db::DocumentPageSetups::new(self.setups.iter().cloned().collect()).unwrap_or_default()
    }
}
