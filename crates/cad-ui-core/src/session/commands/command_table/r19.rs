//! The round-21 BIM command row: the in-place schedule refresh.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `SCHEDULEREFRESH <name...>`: rebuild one static model-space schedule in
    // place.
    ("SCHEDULEREFRESH", CommandId::ScheduleRefresh),
];
