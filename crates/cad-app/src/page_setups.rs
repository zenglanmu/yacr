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
//! Applying a library entry is `PAGESETUP APPLY <name> <layout>` (or the typed
//! `PAGESETUP <layout> <paper> …` form, which writes an unbound layout row):
//! the handler writes the layout's `PLOTSETTINGS` row and records the binding
//! `page_setup_name`. This store only owns the library rows, their order and the
//! name rules; the layout rows live in the database.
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

/// What one cross-drawing page-setup import changed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageSetupImportOutcome {
    /// Source entries appended under a name the drawing did not use.
    pub added: Vec<String>,
    /// Source entries that replaced an existing entry because `redefine` was
    /// requested.
    pub redefined: Vec<String>,
}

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

    /// Replace one **existing** entry in place, preserving its position in save
    /// order (`PAGESETUP MODIFY`).
    ///
    /// The updated entry is validated by [`NamedPageSetup::validate`]; an unknown
    /// name is `pagesetup.unknown_name`. Unlike [`Self::save`], this never moves
    /// the entry and never touches the cap.
    pub fn replace_in_place(&mut self, setup: NamedPageSetup) -> CadResult<()> {
        setup.validate()?;
        let name = setup.name.trim().to_string();
        let Some(index) = self
            .setups
            .iter()
            .position(|stored| stored.name.eq_ignore_ascii_case(&name))
        else {
            return Err(CadError::InvalidInput(format!(
                "pagesetup.unknown_name: no page setup named {name:?}"
            )));
        };
        self.setups[index] = NamedPageSetup { name, ..setup };
        Ok(())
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

    /// Merge named page setups imported from another drawing's library.
    ///
    /// The whole request is **atomic**: every requested name must resolve in
    /// `source`, the destination cap must hold, and any name collision needs
    /// `redefine`. A refusal of any entry leaves this library byte-identical
    /// (`nothing was changed`) — it is never a partial import.
    ///
    /// * `names` is the requested list, trimmed. The single entry `*` selects
    ///   every source entry in the source's save order; mixing `*` with names
    ///   is refused (`pagesetupimport.wildcard_mixed`).
    /// * Names resolve exact-first then by a unique ASCII case-insensitive
    ///   match, the store's own rule. Unknown, duplicate in the request or
    ///   invalid names refuse by stable code.
    /// * A collision without `redefine` is `pagesetupimport.name_exists` and
    ///   changes nothing; with `redefine` the existing entry is replaced and
    ///   moves to the newest position, exactly like [`Self::save`].
    /// * An entry that would exceed [`PAGE_SETUP_CAP`] is
    ///   `pagesetupimport.capacity` (never the silent oldest-drop of `save`,
    ///   which would discard a user setup).
    pub fn import_from(
        &mut self,
        source: &[NamedPageSetup],
        names: &[String],
        redefine: bool,
    ) -> CadResult<PageSetupImportOutcome> {
        if names.is_empty() {
            return Err(CadError::InvalidInput(
                "pagesetupimport.no_names: PSETUPIN needs at least one page-setup name".into(),
            ));
        }
        let wildcard = names.len() == 1 && names[0].trim() == "*";
        if names.iter().any(|name| name.trim() == "*") && !wildcard {
            return Err(CadError::InvalidInput(
                "pagesetupimport.wildcard_mixed: `*` imports every source page setup and cannot \
                 be combined with explicit names"
                    .into(),
            ));
        }
        if wildcard && source.is_empty() {
            return Err(CadError::InvalidInput(
                "pagesetupimport.empty_source: the source drawing has no named page setups to \
                 import"
                    .into(),
            ));
        }
        let selected: Vec<NamedPageSetup> = if wildcard {
            source.to_vec()
        } else {
            let mut seen: Vec<String> = Vec::new();
            let mut picked = Vec::with_capacity(names.len());
            for name in names {
                let wanted = name.trim();
                cad_db::validate_page_setup_name(wanted).map_err(|error| {
                    CadError::InvalidInput(format!(
                        "pagesetupimport.invalid_name: {}",
                        error_message(&error)
                    ))
                })?;
                if seen.iter().any(|other| other.eq_ignore_ascii_case(wanted)) {
                    return Err(CadError::InvalidInput(format!(
                        "pagesetupimport.duplicate_name: page setup {wanted:?} is requested more \
                         than once"
                    )));
                }
                seen.push(wanted.to_string());
                let found = source
                    .iter()
                    .find(|setup| setup.name == wanted)
                    .or_else(|| {
                        let mut matches = source
                            .iter()
                            .filter(|setup| setup.name.eq_ignore_ascii_case(wanted));
                        let first = matches.next()?;
                        matches.next().is_none().then_some(first)
                    })
                    .ok_or_else(|| {
                        CadError::InvalidInput(format!(
                            "pagesetupimport.unknown_name: the source drawing has no page setup \
                             named {wanted:?}"
                        ))
                    })?;
                picked.push(found.clone());
            }
            picked
        };

        let mut candidate = self.setups.clone();
        let mut outcome = PageSetupImportOutcome::default();
        for incoming in selected {
            incoming.validate().map_err(|error| {
                CadError::InvalidInput(format!(
                    "pagesetupimport.invalid_source: {}",
                    error_message(&error)
                ))
            })?;
            let name = incoming.name.trim().to_string();
            if let Some(index) = candidate
                .iter()
                .position(|stored| stored.name.eq_ignore_ascii_case(&name))
            {
                if !redefine {
                    return Err(CadError::InvalidInput(format!(
                        "pagesetupimport.name_exists: a page setup named {name:?} already exists \
                         in this drawing; import with REDEFINE to replace it (nothing was changed)"
                    )));
                }
                candidate.remove(index);
                candidate.push_back(NamedPageSetup {
                    name: name.clone(),
                    ..incoming
                });
                outcome.redefined.push(name);
            } else {
                if candidate.len() >= PAGE_SETUP_CAP {
                    return Err(CadError::InvalidInput(format!(
                        "pagesetupimport.capacity: importing {name:?} would exceed the \
                         {PAGE_SETUP_CAP}-entry page-setup library (nothing was changed)"
                    )));
                }
                candidate.push_back(NamedPageSetup {
                    name: name.clone(),
                    ..incoming
                });
                outcome.added.push(name);
            }
        }
        self.setups = candidate;
        Ok(outcome)
    }
}

fn error_message(error: &CadError) -> String {
    match error {
        CadError::InvalidInput(text)
        | CadError::Unsupported(text)
        | CadError::Invariant(text)
        | CadError::ResourceMissing(text)
        | CadError::CorruptData(text)
        | CadError::GpuFailure(text) => text.clone(),
        CadError::NotImplemented(_) => "not implemented".to_string(),
        other => format!("{other:?}"),
    }
}
