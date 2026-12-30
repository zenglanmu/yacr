//! Session-only active view-filter name tracking (`cad_status.activeViewFilters`).
//!
//! The list is strictly sorted in code-point order and unique. It records which
//! named view filters are currently applied in this session; it is never
//! persisted in the drawing and never raises a document revision. Hidden
//! entities remain in [`SessionState::hidden_entities`] (the same session hidden
//! set `HIDEOBJECTS`/`ISOLATEOBJECTS` write), so clearing the hidden set also
//! clears this list, and removing a filter row removes it from the list.

use super::*;

impl SessionState {
    /// Record `name` as an active view filter. Returns `true` when the list
    /// changed (the name was not already active).
    pub fn add_active_view_filter(&mut self, name: &str) -> bool {
        match self
            .active_view_filters
            .binary_search_by(|existing| existing.as_str().cmp(name))
        {
            Ok(_) => false,
            Err(index) => {
                self.active_view_filters.insert(index, name.to_string());
                true
            }
        }
    }

    /// Remove `name` from the active view-filter list. Returns `true` when it
    /// was present.
    pub fn remove_active_view_filter(&mut self, name: &str) -> bool {
        match self
            .active_view_filters
            .binary_search_by(|existing| existing.as_str().cmp(name))
        {
            Ok(index) => {
                self.active_view_filters.remove(index);
                true
            }
            Err(_) => false,
        }
    }

    /// Clear the active view-filter list, returning how many names were active.
    pub fn clear_active_view_filters(&mut self) -> usize {
        let cleared = self.active_view_filters.len();
        self.active_view_filters.clear();
        cleared
    }

    /// Replace the active view-filter list with `names`, sorting and
    /// deduplicating them.
    pub fn replace_active_view_filters<I>(&mut self, names: I)
    where
        I: IntoIterator<Item = String>,
    {
        let mut names: Vec<String> = names.into_iter().collect();
        names.sort();
        names.dedup();
        self.active_view_filters = names;
    }

    /// The active view-filter names in sorted order.
    pub fn active_view_filters(&self) -> &[String] {
        &self.active_view_filters
    }
}
