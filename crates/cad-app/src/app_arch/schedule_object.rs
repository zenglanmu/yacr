//! `SCHEDULE`: a static, independent model-space element schedule.
//!
//! `SCHEDULE <x> <y> [title]` builds one static schedule table on the
//! model-space `z = 0` plane at the requested origin `(x, y)`, which is the
//! table's **top-left** corner. It is not a paper-space `BIMTABLE`, is not
//! attached to a sheet or viewport, and is not a live associative object: the
//! rows are counted once when the command runs and never update when BIM
//! elements are added, changed or removed afterwards.
//!
//! # Rows
//!
//! * The command reads the current document's `drawing.bim_elements()` and
//!   counts each element by its `category`.
//! * Categories are matched **case-insensitively** (`to_lowercase()`) and
//!   grouped by that key. The displayed name is the canonical **lowercase**
//!   key, so `"Wall"`, `"wall"` and `"WALL"` all collapse into the one row
//!   `wall`. Rows are ordered ascending by that lowercase key (a `BTreeMap`
//!   key), which is fully deterministic regardless of insertion order.
//! * A BIM element whose category is missing (`None`) or blank after trimming
//!   is **skipped** and counted in the `skipped` diagnostic count. It never
//!   appears as an `unclassified` row and never invents a category.
//! * The Count cell is formatted as the plain decimal integer `N`
//!   (deterministic text; no unit suffix).
//! * If no BIM element carries a non-blank category, the command is refused
//!   with `schedule.empty` and writes nothing (no empty table is created).
//!
//! # Table layout
//!
//! The table has a title band, a header row (`Category` / `Count`) and one row
//! per category. Origin `(x, y)` is the top-left corner; y decreases down the
//! table. All z coordinates are `0`.
//!
//! | band | vertical extent |
//! | --- | --- |
//! | title TEXT | baseline at `y - 0.8`, height 0.8 (top at `y`) |
//! | title band | `y` down to `y - 1.5` |
//! | header row | height 1.2; baseline at row top - 0.9 |
//! | each category row | height 1.2; baseline at row top - 0.9 |
//!
//! Column widths are 8.0 (Category) and 4.0 (Count); the Count column text and
//! the separator start at `x + 8.0`, and the table is 12.0 wide. The grid is
//! drawn with `Line` entities: horizontal lines at the table top, at the
//! bottom of the title band, at the bottom of the header and at the bottom of
//! every category row (`n + 3` lines), plus three vertical lines (left edge,
//! column separator, right edge) from the top to the table bottom. The table
//! height is `1.5 + 1.2 * (n + 1)` where `n` is the number of category rows.
//!
//! Entities are inserted in this deterministic order: the title `Text`, the
//! horizontal lines (top to bottom), the three vertical lines (left to right),
//! the two header `Text`s (`Category`, `Count`), then for each category row
//! the category `Text` followed by the count `Text`. All rows are ordinary
//! `Text`/`Line` entities (no modeler, no GPU geometry) and use the same
//! model-space / active-layer / ascending `draw_order` insertion as
//! `COLORFILLLEGEND` (`insert_with_bim`: one transaction, one undo step).
//!
//! # BIM identity
//!
//! One `schedule` BIM element is attached to the **first** inserted entity (the
//! title `Text`); all other table entities carry no BIM identity. The element
//! name is `auto_name(drawing, "schedule", "Schedule")` (`Schedule 1`,
//! `Schedule 2`, ...), independent of the title. Its psets are:
//!
//! * `Identity Data`: `Category = "schedule"`, `Name = <auto name>`,
//!   `Title = <effective title>`.
//! * `Dimensions`: `OriginX`, `OriginY` (reals), `RowCount` (integer: title row
//!   plus header row plus category rows = `n + 2`), `CategoryCount`
//!   (integer: `n`), `TableWidth`, `TableHeight` (reals).
//!
//! The effective title is the trimmed explicit title when one is supplied, or
//! the default title `Schedule` when `title` is absent.
//!
//! # Refusals (all before any write: zero revision, zero undo, zero entities)
//!
//! * `schedule.payload`: the command did not carry a `ScheduleInput`.
//! * `schedule.origin`: `x`/`y` non-finite or outside the architecture extent
//!   `±1_000_000` (the table always lies on `z = 0`).
//! * `schedule.title`: an explicit title is blank after trimming, longer than
//!   64 characters, or contains a control character. An explicit blank title is
//!   refused rather than treated as the default.
//! * `schedule.empty`: the document has no BIM element with a non-blank
//!   category.
//!
//! On success the outcome carries a single `schedule.created` diagnostic with
//! the element name, title, category count, row count, origin and skipped
//! count.

use super::*;
use std::collections::BTreeMap;

/// Default title when `SCHEDULE` is called without one.
const SCHEDULE_DEFAULT_TITLE: &str = "Schedule";
/// Title TEXT height (drawing units).
const SCHEDULE_TITLE_HEIGHT: f64 = 0.8;
/// Header/data row TEXT height (drawing units).
const SCHEDULE_ROW_TEXT_HEIGHT: f64 = 0.6;
/// Vertical offset from the table top to the title TEXT baseline.
const SCHEDULE_TITLE_BASELINE_OFFSET: f64 = 0.8;
/// Height of the title band (drawing units).
const SCHEDULE_TITLE_BAND: f64 = 1.5;
/// Height of one header/data row (drawing units).
const SCHEDULE_ROW_HEIGHT: f64 = 1.2;
/// Vertical offset from a row top to its TEXT baseline (drawing units).
const SCHEDULE_ROW_BASELINE_OFFSET: f64 = 0.9;
/// Width of the Category column (drawing units).
const SCHEDULE_CATEGORY_COL_WIDTH: f64 = 8.0;
/// Width of the Count column (drawing units).
const SCHEDULE_COUNT_COL_WIDTH: f64 = 4.0;
/// Total table width (drawing units).
const SCHEDULE_TABLE_WIDTH: f64 = SCHEDULE_CATEGORY_COL_WIDTH + SCHEDULE_COUNT_COL_WIDTH;

fn integer_property(name: &str, value: i64) -> BimProperty {
    BimProperty {
        name: name.to_string(),
        value: BimValue::Integer(value),
    }
}

/// A horizontal table rule from `x` to `x + width` at height `y`.
fn horizontal_rule(x: f64, y: f64) -> ArchitectureEntry {
    ArchitectureEntry::new(SemanticGeometry::Line {
        start: Point3 { x, y, z: 0.0 },
        end: Point3 {
            x: x + SCHEDULE_TABLE_WIDTH,
            y,
            z: 0.0,
        },
    })
}

/// A vertical table rule from `top` down to `bottom` at `x`.
fn vertical_rule(x: f64, top: f64, bottom: f64) -> ArchitectureEntry {
    ArchitectureEntry::new(SemanticGeometry::Line {
        start: Point3 { x, y: top, z: 0.0 },
        end: Point3 {
            x,
            y: bottom,
            z: 0.0,
        },
    })
}

/// The explicit title, validated and trimmed, or `None` when absent.
fn schedule_title(title: Option<&str>) -> CadResult<Option<String>> {
    let Some(raw) = title else {
        return Ok(None);
    };
    if raw.chars().any(char::is_control) {
        return Err(invalid(
            "schedule.title",
            format!("{raw:?} must not contain control characters"),
        ));
    }
    let trimmed = validate_name("schedule.title", raw)?;
    Ok(Some(trimmed))
}

impl Application {
    /// `SCHEDULE <x> <y> [title]`.
    pub(crate) fn build_schedule(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::Schedule(input)) => input.clone(),
            _ => {
                return Err(invalid(
                    "schedule.payload",
                    "SCHEDULE takes <x> <y> [title]",
                ))
            }
        };
        let origin = Point3 {
            x: input.x,
            y: input.y,
            z: 0.0,
        };
        require_point(origin, "schedule.origin", "SCHEDULE origin")?;
        let explicit_title = schedule_title(input.title.as_deref())?;
        let title = explicit_title.unwrap_or_else(|| SCHEDULE_DEFAULT_TITLE.to_string());
        let (groups, skipped, el_name) = {
            let drawing = self.drawing(command.document)?;
            let mut groups: BTreeMap<String, usize> = BTreeMap::new();
            let mut skipped = 0usize;
            for element in drawing.bim_elements().values() {
                let Some(category) = element
                    .category
                    .as_deref()
                    .map(str::trim)
                    .filter(|category| !category.is_empty())
                else {
                    skipped += 1;
                    continue;
                };
                let key = category.to_lowercase();
                *groups.entry(key).or_insert(0) += 1;
            }
            let el_name = auto_name(drawing, "schedule", "Schedule");
            (groups, skipped, el_name)
        };
        if groups.is_empty() {
            return Err(invalid(
                "schedule.empty",
                if skipped > 0 {
                    format!(
                        "the document has no BIM element with a non-blank category; \
                         {skipped} element(s) have an empty category"
                    )
                } else {
                    "the document has no BIM element".to_string()
                },
            ));
        }
        let category_count = groups.len();
        let row_count = category_count + 2;
        let table_height =
            SCHEDULE_TITLE_BAND + SCHEDULE_ROW_HEIGHT * (category_count as f64 + 1.0);
        let header_top = origin.y - SCHEDULE_TITLE_BAND;
        let table_bottom = header_top - SCHEDULE_ROW_HEIGHT * (category_count as f64 + 1.0);
        let count_x = origin.x + SCHEDULE_CATEGORY_COL_WIDTH;
        let psets = vec![
            pset(
                "Identity Data",
                vec![
                    text_property("Category", "schedule"),
                    text_property("Name", &el_name),
                    text_property("Title", &title),
                ],
            ),
            pset(
                "Dimensions",
                vec![
                    real_property("OriginX", origin.x),
                    real_property("OriginY", origin.y),
                    integer_property("RowCount", row_count as i64),
                    integer_property("CategoryCount", category_count as i64),
                    real_property("TableWidth", SCHEDULE_TABLE_WIDTH),
                    real_property("TableHeight", table_height),
                ],
            ),
        ];
        let mut entries: Vec<ArchitectureEntry> = Vec::with_capacity(9 + 3 * category_count);
        // 1. Title TEXT (carries the schedule's BIM identity below).
        entries.push(text_entry(
            Point3 {
                x: origin.x,
                y: origin.y - SCHEDULE_TITLE_BASELINE_OFFSET,
                z: 0.0,
            },
            title.clone(),
            SCHEDULE_TITLE_HEIGHT,
        ));
        // 2. Horizontal rules: table top, title band bottom, then one at the
        //    bottom of the header row and of every category row.
        entries.push(horizontal_rule(origin.x, origin.y));
        entries.push(horizontal_rule(origin.x, header_top));
        for index in 1..=category_count + 1 {
            let y = header_top - SCHEDULE_ROW_HEIGHT * index as f64;
            entries.push(horizontal_rule(origin.x, y));
        }
        // 3. Vertical rules: left edge, column separator, right edge.
        entries.push(vertical_rule(origin.x, origin.y, table_bottom));
        entries.push(vertical_rule(count_x, origin.y, table_bottom));
        entries.push(vertical_rule(
            origin.x + SCHEDULE_TABLE_WIDTH,
            origin.y,
            table_bottom,
        ));
        // 4. Header row texts.
        let header_baseline = header_top - SCHEDULE_ROW_BASELINE_OFFSET;
        entries.push(text_entry(
            Point3 {
                x: origin.x,
                y: header_baseline,
                z: 0.0,
            },
            "Category".to_string(),
            SCHEDULE_ROW_TEXT_HEIGHT,
        ));
        entries.push(text_entry(
            Point3 {
                x: count_x,
                y: header_baseline,
                z: 0.0,
            },
            "Count".to_string(),
            SCHEDULE_ROW_TEXT_HEIGHT,
        ));
        // 5. One row per category, in ascending lowercase-key order.
        for (index, (category, count)) in groups.iter().enumerate() {
            let row_top = header_top - SCHEDULE_ROW_HEIGHT * (index as f64 + 1.0);
            let baseline = row_top - SCHEDULE_ROW_BASELINE_OFFSET;
            entries.push(text_entry(
                Point3 {
                    x: origin.x,
                    y: baseline,
                    z: 0.0,
                },
                category.clone(),
                SCHEDULE_ROW_TEXT_HEIGHT,
            ));
            entries.push(text_entry(
                Point3 {
                    x: count_x,
                    y: baseline,
                    z: 0.0,
                },
                count.to_string(),
                SCHEDULE_ROW_TEXT_HEIGHT,
            ));
        }
        let element = native_element("schedule", &el_name, psets);
        entries[0].element = Some(element);
        let mut outcome = self.insert_with_bim(session, command, entries, "schedule")?;
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "schedule.created".into(),
            message: format!(
                "SCHEDULE: created `{el_name}` titled `{title}` with {category_count} \
                 category(ies), {row_count} row(s) at ({}, {}), {skipped} unclassified \
                 element(s) skipped",
                origin.x, origin.y
            ),
        }];
        Ok(outcome)
    }
}
