//! Read-only reports for the extended command batch.
//!
//! `BCOUNT`, `COUNT`, `EDITTIME`, `JULIAN` and `XLIST` open no transaction, bump
//! no revision, record no `cad-history` entry and publish no `ChangeSet`, so all
//! five are Viewer-legal. Each handler states its declared divergence or missing
//! source explicitly instead of inventing data.

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::app_utility::{document_drawing, format_utc, require_none_payload, stored_time_line};

mod report_outcome;
mod status_extended;
pub(crate) use report_outcome::{diagnostic, report_outcome};
pub(crate) use status_extended::{
    block_label, julian_day_number, layout_label, parse_calendar_number, parse_julian_date,
    status_extended, JulianCalendar,
};
