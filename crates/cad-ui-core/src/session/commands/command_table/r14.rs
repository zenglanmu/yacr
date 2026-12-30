//! The round-15 BIM command rows: view filters, boundary/separator reference
//! lines, property lines and keynote annotations.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `VIEWFILTER ADD|DELETE|APPLY|CLEAR|LIST`: named BIM view filters stored in
    // `tables/view-filters.json` and applied as a session hidden-set change.
    ("VIEWFILTER", CommandId::ViewFilter),
    // `ROOMSEPARATOR <x1> <y1> <x2> <y2>`: one static room-separator line.
    ("ROOMSEPARATOR", CommandId::RoomSeparator),
    // `AREABOUNDARY <x1> <y1> <x2> <y2>`: one static area-boundary line.
    ("AREABOUNDARY", CommandId::AreaBoundary),
    // `PROPERTYLINE <x> <y> <width> <height>`: one closed rectangular
    // property-line boundary.
    ("PROPERTYLINE", CommandId::PropertyLine),
    // `KEYNOTE <x> <y> <key>`: one static model-space keynote annotation.
    ("KEYNOTE", CommandId::Keynote),
];
