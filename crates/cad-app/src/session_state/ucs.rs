//! Session-scoped named user coordinate systems and the UCS history stack.
//!
//! The active plane itself lives on the viewport (`Viewport::work_plane`), which
//! is what pointer projection, typed coordinates and planar creation consume.
//! This state holds the pieces that are session-wide: the named UCS table, the
//! bounded `UCS Previous` stack and the display name the status/icon reports.
//! The named table is saved in the drawing header (`document.json` →
//! `variables.named_ucs`) and restored on open; the bounded `UCS Previous`
//! stack and the active display name stay session-only.

use cad_domain::{CadError, CadResult, Point3, WorkPlane};

/// Maximum number of `UCS Previous` entries retained.
pub const UCS_PREVIOUS_CAP: usize = 32;
/// Maximum named-UCS name length in Unicode scalar values.
pub const UCS_NAME_MAX_CHARS: usize = 255;

/// One named UCS row.
#[derive(Debug, Clone, PartialEq)]
pub struct NamedUcs {
    pub name: String,
    pub plane: WorkPlane,
}

/// Session-owned UCS definitions, history and current display name.
#[derive(Debug, Clone, PartialEq)]
pub struct UcsState {
    named: Vec<NamedUcs>,
    previous: Vec<WorkPlane>,
    current_name: String,
}

impl Default for UcsState {
    fn default() -> Self {
        UcsState {
            named: Vec::new(),
            previous: Vec::new(),
            current_name: "World".to_string(),
        }
    }
}

impl UcsState {
    /// The display name reported for the active plane (`World` until changed or
    /// restored from the named table).
    pub fn current_name(&self) -> &str {
        &self.current_name
    }

    /// Mark the active plane as the world default (`UCS World`).
    ///
    /// Named definitions and the `UCS Previous` stack survive: `UCS World`
    /// followed by `UCS Previous` must return to the pre-world plane. A fresh
    /// document/session replaces the whole state through [`Self::clear`] /
    /// `Default`.
    pub fn reset_world(&mut self) {
        self.current_name = "World".to_string();
    }

    /// Drop every named definition and the previous stack.
    pub fn clear(&mut self) {
        self.named.clear();
        self.previous.clear();
        self.current_name = "World".to_string();
    }

    /// Replace the named UCS table with rows decoded from a `.ymodel` header.
    ///
    /// The header codec has already validated names (trimmed, non-empty,
    /// bounded), uniqueness and every plane; this installs the table in its
    /// definition order and resets the session-only `UCS Previous` stack and
    /// display name to a fresh document.
    pub fn install_named(&mut self, rows: Vec<NamedUcs>) {
        self.named = rows;
        self.previous.clear();
        self.current_name = "World".to_string();
    }

    /// The named UCS rows in definition order.
    pub fn named(&self) -> &[NamedUcs] {
        &self.named
    }

    /// Look up a named UCS case-insensitively.
    pub fn lookup(&self, name: &str) -> Option<&NamedUcs> {
        let needle = name.trim();
        self.named
            .iter()
            .find(|row| row.name.eq_ignore_ascii_case(needle))
    }

    /// Save or replace a named UCS (case-insensitive uniqueness).
    pub fn save(&mut self, name: &str, plane: WorkPlane) -> CadResult<()> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(CadError::InvalidInput(
                "ucs.name_empty: a named UCS needs a non-empty name".into(),
            ));
        }
        if trimmed.chars().count() > UCS_NAME_MAX_CHARS {
            return Err(CadError::InvalidInput(format!(
                "ucs.name_too_long: a UCS name may be at most {UCS_NAME_MAX_CHARS} characters"
            )));
        }
        plane.validate()?;
        if let Some(existing) = self
            .named
            .iter_mut()
            .find(|row| row.name.eq_ignore_ascii_case(trimmed))
        {
            existing.name = trimmed.to_string();
            existing.plane = plane;
        } else {
            self.named.push(NamedUcs {
                name: trimmed.to_string(),
                plane,
            });
        }
        self.current_name = trimmed.to_string();
        Ok(())
    }

    /// Restore a named UCS's plane and make it the current name.
    pub fn restore(&mut self, name: &str) -> CadResult<WorkPlane> {
        let trimmed = name.trim();
        let plane = self.lookup(trimmed).map(|row| row.plane).ok_or_else(|| {
            CadError::InvalidInput(format!(
                "ucs.unknown: no named UCS `{trimmed}` exists; use UCS LIST to see saved names"
            ))
        })?;
        self.current_name = self
            .lookup(trimmed)
            .map(|row| row.name.clone())
            .unwrap_or_else(|| trimmed.to_string());
        Ok(plane)
    }

    /// Delete a named UCS. Returns whether a row was removed.
    pub fn delete(&mut self, name: &str) -> bool {
        let trimmed = name.trim();
        let before = self.named.len();
        self.named
            .retain(|row| !row.name.eq_ignore_ascii_case(trimmed));
        let removed = self.named.len() != before;
        if removed && self.current_name.eq_ignore_ascii_case(trimmed) {
            // The active plane itself is unchanged, so the name must not claim
            // World: it becomes the unnamed-current token until the plane next
            // matches a saved row or World.
            self.current_name = "*UNNAMED*".to_string();
        }
        removed
    }

    /// Push a plane onto the bounded `UCS Previous` stack.
    pub fn push_previous(&mut self, plane: WorkPlane) {
        if self.previous.last() == Some(&plane) {
            return;
        }
        self.previous.push(plane);
        if self.previous.len() > UCS_PREVIOUS_CAP {
            let excess = self.previous.len() - UCS_PREVIOUS_CAP;
            self.previous.drain(0..excess);
        }
    }

    /// Pop the most recent previous plane, or `None` when the stack is empty.
    pub fn pop_previous(&mut self) -> Option<WorkPlane> {
        self.previous.pop()
    }

    /// Number of retained previous planes.
    pub fn previous_len(&self) -> usize {
        self.previous.len()
    }

    /// Set the active display name to a known saved row.
    pub fn mark_named(&mut self, name: String) {
        self.current_name = name;
    }

    /// The current-name token for an unnamed/modified UCS whose plane no longer
    /// matches a saved row.
    pub fn mark_unnamed(&mut self) {
        self.current_name = "*UNNAMED*".to_string();
    }

    /// Whether the active plane matches a saved row; returns its canonical name.
    pub fn matching_name(&self, plane: &WorkPlane) -> Option<&str> {
        self.named
            .iter()
            .find(|row| planes_equal(&row.plane, plane))
            .map(|row| row.name.as_str())
    }
}

fn planes_equal(a: &WorkPlane, b: &WorkPlane) -> bool {
    let close = |x: Point3, y: Point3| {
        (x.x - y.x).abs() <= 1e-9 && (x.y - y.y).abs() <= 1e-9 && (x.z - y.z).abs() <= 1e-9
    };
    close(a.origin, b.origin) && close(a.u, b.u) && close(a.v, b.v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cad_domain::WorldAxis;

    #[test]
    fn save_lookup_restore_delete_are_case_insensitive() {
        let mut state = UcsState::default();
        let tilted = WorkPlane::world_xy(0.0)
            .rotated_local(WorldAxis::X, 0.5)
            .unwrap();
        state.save("Wall", tilted).unwrap();
        assert_eq!(state.named().len(), 1);
        assert_eq!(state.current_name(), "Wall");
        assert_eq!(state.lookup("wall").unwrap().plane, tilted);
        assert_eq!(state.restore("WALL").unwrap(), tilted);
        assert_eq!(state.current_name(), "Wall");
        // Saving the same name replaces it instead of duplicating.
        state.save("wall", WorkPlane::world_xy(2.0)).unwrap();
        assert_eq!(state.named().len(), 1);
        assert_eq!(state.named()[0].name, "wall");
        assert!(state.delete("Wall"));
        assert!(state.named().is_empty());
        assert_eq!(state.current_name(), "*UNNAMED*");
    }

    #[test]
    fn previous_is_bounded_and_deduplicates_adjacent_entries() {
        let mut state = UcsState::default();
        for z in 0..(UCS_PREVIOUS_CAP as i32 + 5) {
            state.push_previous(WorkPlane::world_xy(f64::from(z)));
        }
        assert_eq!(state.previous_len(), UCS_PREVIOUS_CAP);
        assert_eq!(state.pop_previous(), Some(WorkPlane::world_xy(36.0)));
        state.push_previous(WorkPlane::world_xy(1.0));
        state.push_previous(WorkPlane::world_xy(1.0));
        assert_eq!(state.pop_previous(), Some(WorkPlane::world_xy(1.0)));
        assert!(state.lookup("missing").is_none());
    }

    #[test]
    fn empty_and_overlong_names_are_refused() {
        let mut state = UcsState::default();
        assert!(state.save("  ", WorkPlane::world_xy(0.0)).is_err());
        let long = "x".repeat(UCS_NAME_MAX_CHARS + 1);
        assert!(state.save(&long, WorkPlane::world_xy(0.0)).is_err());
        assert!(state.named().is_empty());
    }
}
