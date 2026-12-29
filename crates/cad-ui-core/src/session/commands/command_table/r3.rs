//! The round-3 BIM command rows: steel fabrication elements and the read-only
//! MEP system reports. Split out so `base.rs` stays inside the code-size gate.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // Steel fabrication elements: plate, bolt row, weld bead.
    ("PLATE", CommandId::Plate),
    ("BOLTS", CommandId::Bolts),
    ("WELDS", CommandId::Welds),
    // Read-only MEP reports: the system browser and the connectivity check.
    ("CHECKSYSTEMS", CommandId::CheckSystems),
    ("SYSTEMBROWSER", CommandId::SystemBrowser),
];
