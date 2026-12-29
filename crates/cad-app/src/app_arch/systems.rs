//! Read-only MEP system reports: `SYSTEMBROWSER` and `CHECKSYSTEMS`.
//!
//! `SYSTEMBROWSER` groups the document's MEP BIM elements by discipline and
//! category (mechanical, plumbing, electrical) and reports the real counts and
//! names. `CHECKSYSTEMS` goes one step further: it reads the start/end
//! coordinates the straight-run commands (`DUCT`, `PIPE`, `CABLETRAY`,
//! `CONDUIT`) declare in their `Identity Data` property set, connects runs of
//! the same category whose endpoints coincide within a fixed tolerance, and
//! reports the resulting systems, open ends and isolated runs.
//!
//! Both commands are **read-only**: they never create an entity, never bump
//! the revision and never push an undo step. A document with no MEP data is
//! reported as such, not as an error.
//!
//! # Honest limits
//!
//! * `SYSTEMBROWSER` is a command-line report, not a docked hierarchy window.
//! * `CHECKSYSTEMS` checks straight runs only. Fittings, equipment and zones
//!   are counted as unchecked because they do not carry the start/end
//!   coordinates this check compares; imported MEP elements without the
//!   declared `Identity Data` coordinates are unchecked as well.
//! * Runs are connected only to runs of the **same** category; a duct is never
//!   treated as connected to a pipe or cable tray.
//! * The endpoint tolerance is [1e-6] drawing units.

use super::*;

use cad_db::BimElement;

/// Endpoint coincidence tolerance for `CHECKSYSTEMS`, in drawing units.
const ENDPOINT_TOLERANCE: f64 = 1e-6;

/// The most open-end detail rows one `CHECKSYSTEMS` diagnostic lists.
const MAX_OPEN_END_DETAILS: usize = 8;

/// The MEP disciplines `SYSTEMBROWSER` reports, in display order.
const DISCIPLINES: [(&str, &[&str]); 3] = [
    (
        "Mechanical",
        &["duct", "duct_fitting", "mechanical_equipment", "hvac_zone"],
    ),
    ("Plumbing", &["pipe", "pipe_fitting", "plumbing_fixture"]),
    (
        "Electrical",
        &[
            "cable_tray",
            "conduit",
            "electrical_equipment",
            "lighting_fixture",
        ],
    ),
];

/// Straight-run categories whose endpoints `CHECKSYSTEMS` compares.
const RUN_CATEGORIES: [&str; 4] = ["duct", "pipe", "cable_tray", "conduit"];

fn discipline_of(category: &str) -> Option<&'static str> {
    DISCIPLINES
        .iter()
        .find(|(_, categories)| categories.contains(&category))
        .map(|(discipline, _)| *discipline)
}

/// One straight run with usable declared endpoints.
struct Run {
    id: EntityId,
    category: &'static str,
    name: String,
    start: [f64; 3],
    end: [f64; 3],
}

fn point_from_psets(element: &BimElement, prefix: &str) -> Option<[f64; 3]> {
    let x = element.pset_real("Identity Data", &format!("{prefix}X"))?;
    let y = element.pset_real("Identity Data", &format!("{prefix}Y"))?;
    let z = element.pset_real("Identity Data", &format!("{prefix}Z"))?;
    (x.is_finite() && y.is_finite() && z.is_finite()).then_some([x, y, z])
}

fn close(a: [f64; 3], b: [f64; 3]) -> bool {
    (a[0] - b[0]).abs() <= ENDPOINT_TOLERANCE
        && (a[1] - b[1]).abs() <= ENDPOINT_TOLERANCE
        && (a[2] - b[2]).abs() <= ENDPOINT_TOLERANCE
}

fn name_of(element: &BimElement, id: EntityId) -> String {
    element
        .name
        .clone()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| format!("entity {}", id.0))
}

/// What `CHECKSYSTEMS` found for one run category.
struct CategoryCheck {
    category: &'static str,
    runs: usize,
    systems: usize,
    open_ends: usize,
    isolated: usize,
    open_details: Vec<String>,
}

/// Union-find over run indices.
struct DisjointSets {
    parent: Vec<usize>,
}

impl DisjointSets {
    fn new(count: usize) -> Self {
        DisjointSets {
            parent: (0..count).collect(),
        }
    }
    fn find(&mut self, mut index: usize) -> usize {
        while self.parent[index] != index {
            self.parent[index] = self.parent[self.parent[index]];
            index = self.parent[index];
        }
        index
    }
    fn union(&mut self, a: usize, b: usize) {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra != rb {
            self.parent[rb] = ra;
        }
    }
}

fn check_category(category: &'static str, runs: &[&Run]) -> CategoryCheck {
    let mut sets = DisjointSets::new(runs.len());
    // `joined[i]` records whether either endpoint of run i coincides with an
    // endpoint of any other run.
    let mut joined = vec![false; runs.len()];
    for i in 0..runs.len() {
        for j in (i + 1)..runs.len() {
            let mut linked = false;
            for a in [runs[i].start, runs[i].end] {
                for b in [runs[j].start, runs[j].end] {
                    if close(a, b) {
                        linked = true;
                    }
                }
            }
            if linked {
                sets.union(i, j);
                joined[i] = true;
                joined[j] = true;
            }
        }
    }
    let mut roots = std::collections::BTreeSet::new();
    for index in 0..runs.len() {
        roots.insert(sets.find(index));
    }
    let mut open_ends = 0usize;
    let mut open_details = Vec::new();
    for (index, run) in runs.iter().enumerate() {
        for (label, endpoint) in [("start", run.start), ("end", run.end)] {
            let matched = runs.iter().enumerate().any(|(other_index, other)| {
                other_index != index && (close(endpoint, other.start) || close(endpoint, other.end))
            });
            if !matched {
                open_ends += 1;
                if open_details.len() < MAX_OPEN_END_DETAILS {
                    open_details.push(format!(
                        "{} `{}` {label} ({}, {}, {})",
                        category, run.name, endpoint[0], endpoint[1], endpoint[2]
                    ));
                }
            }
        }
    }
    let isolated = (0..runs.len()).filter(|index| !joined[*index]).count();
    CategoryCheck {
        category,
        runs: runs.len(),
        systems: roots.len(),
        open_ends,
        isolated,
        open_details,
    }
}

impl Application {
    /// Collect the document's usable straight runs in entity-id order.
    fn checked_runs(&self, document: DocumentId) -> CadResult<Vec<Run>> {
        let drawing = self.drawing(document)?;
        let mut runs = Vec::new();
        for (id, element) in drawing.bim_elements() {
            let Some(category) = element.category.as_deref() else {
                continue;
            };
            let Some(run_category) = RUN_CATEGORIES.iter().find(|name| **name == category) else {
                continue;
            };
            let (Some(start), Some(end)) = (
                point_from_psets(element, "Start"),
                point_from_psets(element, "End"),
            ) else {
                continue;
            };
            runs.push(Run {
                id: *id,
                category: run_category,
                name: name_of(element, *id),
                start,
                end,
            });
        }
        Ok(runs)
    }

    /// `CHECKSYSTEMS`: read-only connectivity report for the straight MEP runs.
    pub(crate) fn check_systems(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "checksystems.payload",
                "CHECKSYSTEMS takes no arguments",
            ));
        }
        let drawing = self.drawing(command.document)?;
        let mep_total = drawing
            .bim_elements()
            .values()
            .filter(|element| {
                element
                    .category
                    .as_deref()
                    .and_then(discipline_of)
                    .is_some()
            })
            .count();
        let runs = self.checked_runs(command.document)?;
        let mut checks = Vec::new();
        for category in RUN_CATEGORIES {
            let matching: Vec<&Run> = runs.iter().filter(|run| run.category == category).collect();
            if !matching.is_empty() {
                checks.push(check_category(category, &matching));
            }
        }
        let checked = checks.iter().map(|check| check.runs).sum::<usize>();
        let systems = checks.iter().map(|check| check.systems).sum::<usize>();
        let open_ends = checks.iter().map(|check| check.open_ends).sum::<usize>();
        let isolated = checks.iter().map(|check| check.isolated).sum::<usize>();
        let unchecked = mep_total.saturating_sub(checked);
        let parts: Vec<String> = checks
            .iter()
            .map(|check| {
                format!(
                    "{}: {} run(s), {} system(s), {} open end(s), {} isolated",
                    check.category, check.runs, check.systems, check.open_ends, check.isolated
                )
            })
            .collect();
        let summary = if checked == 0 {
            format!(
                "CHECKSYSTEMS: no straight run with declared start/end coordinates; \
                 {unchecked} MEP element(s) not checked"
            )
        } else {
            format!(
                "CHECKSYSTEMS: {checked} run(s) checked across {systems} connected system(s); \
                 {open_ends} open end(s), {isolated} isolated run(s), {unchecked} MEP element(s) \
                 not checked; {}",
                parts.join("; ")
            )
        };
        let mut diagnostics = vec![Diagnostic {
            object: None,
            code: "checksystems.report".into(),
            message: summary,
        }];
        if open_ends > 0 {
            let details: Vec<String> = checks
                .iter()
                .flat_map(|check| check.open_details.iter().cloned())
                .take(MAX_OPEN_END_DETAILS)
                .collect();
            diagnostics.push(Diagnostic {
                object: None,
                code: "checksystems.open_ends".into(),
                message: format!(
                    "CHECKSYSTEMS: {open_ends} open end(s); first {}: {}",
                    details.len(),
                    details.join("; ")
                ),
            });
        }
        if unchecked > 0 {
            diagnostics.push(Diagnostic {
                object: None,
                code: "checksystems.unchecked".into(),
                message: format!(
                    "CHECKSYSTEMS: {unchecked} MEP element(s) carry no straight-run start/end \
                     coordinates and were not checked (fittings, equipment, zones and imported \
                     elements without the declared coordinates)"
                ),
            });
        }
        Ok(CommandOutcome {
            objects: runs.iter().map(|run| ObjectId(run.id.0)).collect(),
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }

    /// `SYSTEMBROWSER`: read-only discipline/category report of the MEP elements.
    pub(crate) fn system_browser(
        &mut self,
        _session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        if !matches!(command.payload, CommandPayload::None) {
            return Err(invalid(
                "systembrowser.payload",
                "SYSTEMBROWSER takes no arguments",
            ));
        }
        let drawing = self.drawing(command.document)?;
        // (discipline, category) -> (count, sorted names)
        let mut groups: std::collections::BTreeMap<(&'static str, String), (usize, Vec<String>)> =
            std::collections::BTreeMap::new();
        let mut objects = Vec::new();
        let mut other = 0usize;
        for (id, element) in drawing.bim_elements() {
            let category = element.category.as_deref().unwrap_or("");
            let Some(discipline) = discipline_of(category) else {
                other += 1;
                continue;
            };
            let entry = groups
                .entry((discipline, category.to_string()))
                .or_insert_with(|| (0, Vec::new()));
            entry.0 += 1;
            let name = name_of(element, *id);
            if entry.1.len() < 8 {
                entry.1.push(name);
            }
            objects.push(ObjectId(id.0));
        }
        let mut diagnostics = Vec::new();
        let mut total = 0usize;
        for (discipline, _) in DISCIPLINES {
            let rows: Vec<String> = groups
                .iter()
                .filter(|((row_discipline, _), _)| *row_discipline == discipline)
                .map(|((_, category), (count, names))| {
                    total += *count;
                    format!("{category} ({count}): {}", names.join(", "))
                })
                .collect();
            if !rows.is_empty() {
                diagnostics.push(Diagnostic {
                    object: None,
                    code: "systembrowser.discipline".into(),
                    message: format!("SYSTEMBROWSER {discipline}: {}", rows.join("; ")),
                });
            }
        }
        if groups.is_empty() && other == 0 {
            diagnostics.push(Diagnostic {
                object: None,
                code: "systembrowser.empty".into(),
                message: "SYSTEMBROWSER: no MEP elements in this document".into(),
            });
        } else {
            diagnostics.push(Diagnostic {
                object: None,
                code: "systembrowser.report".into(),
                message: format!(
                    "SYSTEMBROWSER: {total} MEP element(s) across {} system group(s); \
                     {other} other BIM element(s)",
                    groups.len()
                ),
            });
        }
        Ok(CommandOutcome {
            objects,
            changes: None,
            diagnostics,
            measurement: None,
            point_report: None,
        })
    }
}
