//! The round-12/13 BIM command rows: the named view templates.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `VIEWTEMPLATE SAVE|APPLY|DELETE <name>` / `VIEWTEMPLATE [LIST]`: persist
    // and apply named view templates (`tables/view-templates.json`).
    ("VIEWTEMPLATE", CommandId::ViewTemplate),
];
