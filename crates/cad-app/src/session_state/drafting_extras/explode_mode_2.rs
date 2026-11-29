#![allow(unused_imports, unused_macros)]
use super::*;

impl crate::SessionState {
    /// The `EXPLMODE` switch (`true` = explode non-uniform INSERTs).
    pub fn explode_mode(&self) -> bool {
        self.drafting_extras.explode_mode()
    }

    /// Store the `EXPLMODE` answer. Session-only: the drawing is untouched.
    pub fn set_explode_mode(&mut self, value: bool) {
        self.drafting_extras.set_explode_mode(value);
    }
}
