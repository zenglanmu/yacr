//! The round-8 BIM command rows: steel member end cuts, connection plates,
//! steel automation, copy/monitor, coordination review and the area color
//! scheme. Split out so the earlier tables stay inside the code-size gate.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `CORNERCUT <START|END> <leg>`: cut one vertical corner off a steel end.
    ("CORNERCUT", CommandId::CornerCut),
    // `COPE <START|END> <depth> <length>`: cope one end of a steel member.
    ("COPE", CommandId::Cope),
    // `CONNECTION <type> <width> <height> <thickness> [name]`: a connection
    // plate between two selected members.
    ("CONNECTION", CommandId::Connection),
    // `MODIFYCONNECTION <width> <height> <thickness>`: resize one selected
    // structural connection in place.
    ("MODIFYCONNECTION", CommandId::ModifyConnection),
    // `STRUCTURALCONNECTION <type> [name]`: a structural connection plate with
    // member-derived default dimensions.
    ("STRUCTURALCONNECTION", CommandId::StructuralConnection),
    // `STEELAUTOMATION <width> <height> <thickness> <tolerance>`: add steel
    // connection plates to the selected members.
    ("STEELAUTOMATION", CommandId::SteelAutomation),
    // `COPYMONITOR <dx> <dy> <dz>`: copy selected BIM elements and record a
    // change-monitor marker on each copy.
    ("COPYMONITOR", CommandId::CopyMonitor),
    // `COORDINATIONREVIEW`: read-only report of copied elements whose source
    // is missing or changed.
    ("COORDINATIONREVIEW", CommandId::CoordinationReview),
    // `COLORSCHEME <label> <min> <max> <color>`: upsert one rule in the
    // document's `"Area"` color scheme.
    ("COLORSCHEME", CommandId::ColorScheme),
];
