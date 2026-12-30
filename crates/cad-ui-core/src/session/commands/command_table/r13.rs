//! The round-14 BIM command rows: design options, datum points and scope boxes.

use super::Row;
use cad_app::CommandId;

pub(super) const ROWS: &[Row] = &[
    // `DESIGNOPTIONS <name> [ASSIGN]`: set the active design option and
    // optionally assign the current selection (`tables/design-options.json`).
    ("DESIGNOPTIONS", CommandId::DesignOptions),
    // `PROJECTBASEPOINT <x> <y> <z>`: create or move the project base point.
    ("PROJECTBASEPOINT", CommandId::ProjectBasePoint),
    // `SURVEYPOINT <x> <y> <z>`: create or move the survey point.
    ("SURVEYPOINT", CommandId::SurveyPoint),
    // `SCOPEBOX <x1> <y1> <x2> <y2> [name]`: one named reference boundary.
    ("SCOPEBOX", CommandId::ScopeBox),
];
