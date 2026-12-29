//! The round-5 BIM command rows: precast concrete elements and the site
//! surface split. Split out so `base.rs` stays inside the code-size gate.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // Precast concrete elements: element, rebar, connection and segmentation.
    ("PRECASTELEMENT", CommandId::PrecastElement),
    ("PRECASTREBAR", CommandId::PrecastRebar),
    ("PRECASTCONNECTION", CommandId::PrecastConnection),
    ("PRECASTSEGMENT", CommandId::PrecastSegment),
    // Site surface split along a vertical cutting plane.
    ("SITESPLIT", CommandId::SiteSplit),
];
