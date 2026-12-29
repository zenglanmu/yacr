//! `STEELAUTOMATION <width> <height> <thickness> <tolerance>`: automatic
//! steel connection layout.
//!
//! The command scans every **top-level** model-space row of the current
//! document in ascending entity id order. A row is a **member candidate** only
//! when all of the following hold (anything else is silently skipped and never
//! counted):
//!
//! * its geometry is a `Body3d` with an exact B-Rep;
//! * it carries a BIM identity whose category is `beam` or `brace`;
//! * its `Identity Data` carries finite real `StartX/Y/Z` and `EndX/Y/Z`;
//! * its `Dimensions` carries finite positive real `Width` and `Height`.
//!
//! The baseline is the stored `Start -> End` segment; its length must be
//! strictly greater than `1e-9` (the same degeneracy rule as `SHORTEN`/`MITER`).
//! Block members and paper-space rows are not top-level model rows and are
//! skipped as well.
//!
//! Every unordered candidate pair `i < j` (ascending id order, so the creation
//! order is deterministic) is measured by the closest-point distance between
//! its two axis segments. A pair qualifies when
//!
//! ```text
//! distance <= tolerance            (0 < tolerance <= 1e6)
//! distance <= 1e-9                 (tolerance == 0)
//! ```
//!
//! i.e. a zero tolerance accepts only axes that intersect or touch (endpoint
//! contact / coincident axes within `1e-9`); a positive tolerance is used
//! literally and is inclusive.
//!
//! A qualifying pair is **skipped** when an existing BIM element of category
//! `structural_connection` already names the same unordered member id pair in
//! its `Identity Data` `MemberAId`/`MemberBId` (decimal `EntityId` strings).
//! Existing connection rows are never modified. The remaining **pending**
//! pairs become one plate each:
//!
//! * the connection centre is the midpoint of the two closest axis points;
//! * the plate is the world-axis-aligned box with its XY profile
//!   `[centre.x ± width/2] x [centre.y ± height/2]` at
//!   `z = centre.z - thickness/2` (counter-clockwise about `+Z`), extruded
//!   `thickness` along `+Z` through the injected exact-solid modeler;
//! * the new row is a `Body3d` (`AcDb3dSolid`) in the active layer with BIM
//!   category `structural_connection`, `native` source, `declared` evidence and
//!   the psets `Dimensions` (`Width`/`Height`/`Thickness`/`Volume`),
//!   `Identity Data` (`Category`/`Name`/`ConnectionType = "auto"`/
//!   `MemberAId`/`MemberAName`/`MemberBId`/`MemberBName`/`CenterX/Y/Z`) and
//!   the optional `Level` pset for `centre.z`;
//! * names come from the `structural_connection` `auto_name` sequence
//!   (`Connection 1`, `Connection 2`, ...), advanced for each plate of this
//!   batch on the same candidate document.
//!
//! # Limits and refusals (all before any document write)
//!
//! * `steelautomation.payload`: wrong payload variant.
//! * `steelautomation.width` / `.height` / `.thickness`: finite and in
//!   `(0, 1e6]`.
//! * `steelautomation.tolerance`: finite and in `[0, 1e6]`.
//! * `steelautomation.geometry`: a qualifying pair's closest points/centre or
//!   plate corners are not finite.
//! * `steelautomation.cap`: more than 64 pending pairs; nothing is truncated
//!   and nothing is written.
//! * `steelautomation.none`: zero pending pairs (no qualifying pair, or every
//!   qualifying pair already has a connection); nothing is written.
//! * `steelautomation.kernel_busy`: a background solid boolean is running.
//! * A carrier without a solid modeler refuses with the stable
//!   `unsupported-runtime: solid-modeler` marker.
//!
//! Every parameter check, the whole scan, the cap/none decision and **every**
//! modeler call finish before the transaction is staged, so a refusal or a
//! failed modeler call leaves the drawing, its BIM rows, the revision and the
//! undo history untouched. A successful command commits all plates in one
//! transaction / one revision / one undo step; `outcome.objects` lists the new
//! connection entity ids in creation order. The diagnostic
//! `steelautomation.applied` reports the candidate pair count (qualifying
//! pairs = created + skipped), created count, skipped count and the total
//! entity row count after the commit.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::BimElement;
use cad_domain::{BrepCurve, EntityId, Point3, SemanticGeometry, SpaceId};
use std::collections::BTreeSet;

/// The BIM categories accepted as member candidates.
const MEMBER_CATEGORIES: [&str; 2] = ["beam", "brace"];
/// The BIM category of a connection plate.
const CONNECTION_CATEGORY: &str = "structural_connection";
/// The `auto_name` prefix of a connection plate.
const CONNECTION_PREFIX: &str = "Connection";
/// Most plates one command may create; more is refused, never truncated.
const MAX_PLATES: usize = 64;
/// Effective distance bound when the requested tolerance is exactly zero.
const ZERO_TOLERANCE_TOUCH: f64 = 1e-9;
/// Largest accepted tolerance (same bound as the other architecture lengths).
const MAX_TOLERANCE: f64 = 1_000_000.0;
/// Smallest accepted baseline length (matches `SHORTEN`/`MITER`).
const MIN_BASELINE_LENGTH: f64 = 1e-9;
/// Squared-length floor below which a segment is treated as a point.
const SEGMENT_EPSILON: f64 = 1e-18;

fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

fn scale(v: Point3, factor: f64) -> Point3 {
    Point3 {
        x: v.x * factor,
        y: v.y * factor,
        z: v.z * factor,
    }
}

fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn norm(v: Point3) -> f64 {
    v.x.hypot(v.y).hypot(v.z)
}

fn finite_point(point: Point3) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

/// One member candidate read from the document.
struct SteelMember {
    id: EntityId,
    start: Point3,
    end: Point3,
    name: String,
}

/// One qualifying pair that needs a new plate, in creation order.
struct PlatePlan {
    first: usize,
    second: usize,
    center: Point3,
}

/// Read one finite `Identity Data` `<end>X/Y/Z` point, or `None`.
fn member_point(element: &BimElement, end: &str) -> Option<Point3> {
    let x = element.pset_real("Identity Data", &format!("{end}X"))?;
    let y = element.pset_real("Identity Data", &format!("{end}Y"))?;
    let z = element.pset_real("Identity Data", &format!("{end}Z"))?;
    let point = Point3 { x, y, z };
    finite_point(point).then_some(point)
}

/// The top-level model-space member candidates in ascending entity id order.
fn member_candidates(drawing: &cad_db::DrawingDatabase) -> Vec<SteelMember> {
    let block_members: BTreeSet<EntityId> = drawing
        .blocks()
        .flat_map(|block| block.entities.iter().copied())
        .collect();
    let mut members = Vec::new();
    for entity in drawing.entities() {
        if entity.space != SpaceId::Model || block_members.contains(&entity.id) {
            continue;
        }
        let SemanticGeometry::Body3d(body) = &entity.geometry else {
            continue;
        };
        if body.exact_brep().is_none() {
            continue;
        }
        let Some(element) = drawing.bim_element(entity.id) else {
            continue;
        };
        let Some(category) = element.category.as_deref() else {
            continue;
        };
        if !MEMBER_CATEGORIES.contains(&category) {
            continue;
        }
        let Some(start) = member_point(element, "Start") else {
            continue;
        };
        let Some(end) = member_point(element, "End") else {
            continue;
        };
        let (Some(width), Some(height)) = (
            element.pset_real("Dimensions", "Width"),
            element.pset_real("Dimensions", "Height"),
        ) else {
            continue;
        };
        if !(width.is_finite() && width > 0.0 && height.is_finite() && height > 0.0) {
            continue;
        }
        let length = norm(sub(end, start));
        if !(length.is_finite() && length > MIN_BASELINE_LENGTH) {
            continue;
        }
        let name = element
            .name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(str::to_string)
            .or_else(|| {
                element
                    .pset_text("Identity Data", "Name")
                    .map(str::to_string)
            })
            .unwrap_or_default();
        members.push(SteelMember {
            id: entity.id,
            start,
            end,
            name,
        });
    }
    members
}

/// The normalized unordered member id pairs already named by existing
/// `structural_connection` elements.
fn existing_connection_pairs(drawing: &cad_db::DrawingDatabase) -> BTreeSet<(u128, u128)> {
    let mut pairs = BTreeSet::new();
    for element in drawing.bim_elements().values() {
        if element.category.as_deref() != Some(CONNECTION_CATEGORY) {
            continue;
        }
        let (Some(first), Some(second)) = (
            element.pset_text("Identity Data", "MemberAId"),
            element.pset_text("Identity Data", "MemberBId"),
        ) else {
            continue;
        };
        let (Ok(first), Ok(second)) = (first.trim().parse::<u128>(), second.trim().parse::<u128>())
        else {
            continue;
        };
        if first == second {
            continue;
        }
        pairs.insert((first.min(second), first.max(second)));
    }
    pairs
}

/// The closest points of two 3D segments and their distance.
///
/// Standard clamped closest-point solve (Ericson); parallel/overlapping
/// segments deterministically pick the projection of the first segment's start
/// (clamped) so the centre is reproducible.
fn closest_points_on_segments(
    p1: Point3,
    q1: Point3,
    p2: Point3,
    q2: Point3,
) -> (Point3, Point3, f64) {
    let d1 = sub(q1, p1);
    let d2 = sub(q2, p2);
    let r = sub(p1, p2);
    let a = dot(d1, d1);
    let e = dot(d2, d2);
    let f = dot(d2, r);
    let (s, t);
    if a <= SEGMENT_EPSILON && e <= SEGMENT_EPSILON {
        s = 0.0;
        t = 0.0;
    } else if a <= SEGMENT_EPSILON {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = dot(d1, r);
        if e <= SEGMENT_EPSILON {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = dot(d1, d2);
            let denom = a * e - b * b;
            let s_n = if denom.is_finite() && denom > 1e-12 * a * e {
                ((b * f - c * e) / denom).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let t_n = b * s_n + f;
            if t_n < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t_n > e {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            } else {
                s = s_n;
                t = t_n / e;
            }
        }
    }
    let first = add(p1, scale(d1, s));
    let second = add(p2, scale(d2, t));
    let distance = norm(sub(first, second));
    (first, second, distance)
}

/// The four CCW corners of the plate profile at `z = center.z - thickness/2`,
/// or `None` when any corner is not finite.
fn plate_corners(center: Point3, width: f64, height: f64, thickness: f64) -> Option<[Point3; 4]> {
    let half_width = width * 0.5;
    let half_height = height * 0.5;
    let z = center.z - thickness * 0.5;
    let corners = [
        Point3 {
            x: center.x - half_width,
            y: center.y - half_height,
            z,
        },
        Point3 {
            x: center.x + half_width,
            y: center.y - half_height,
            z,
        },
        Point3 {
            x: center.x + half_width,
            y: center.y + half_height,
            z,
        },
        Point3 {
            x: center.x - half_width,
            y: center.y + half_height,
            z,
        },
    ];
    corners
        .iter()
        .all(|corner| finite_point(*corner))
        .then_some(corners)
}

/// The closed four-edge profile of the plate.
fn plate_profile(corners: [Point3; 4]) -> Vec<BrepCurve> {
    (0..4)
        .map(|index| BrepCurve::Line {
            start: corners[index],
            end: corners[(index + 1) % 4],
        })
        .collect()
}

impl Application {
    /// `STEELAUTOMATION <width> <height> <thickness> <tolerance>`: lay out one
    /// connection plate for every qualifying `beam`/`brace` pair.
    pub(crate) fn build_steel_automation(
        &mut self,
        session: &mut SessionState,
        command: &Command,
    ) -> CadResult<CommandOutcome> {
        let input = match &command.payload {
            CommandPayload::Architecture(ArchCommand::SteelAutomation(input)) => input,
            _ => {
                return Err(invalid(
                    "steelautomation.payload",
                    "STEELAUTOMATION takes <width> <height> <thickness> <tolerance>",
                ))
            }
        };
        let width = validate_length(
            "steelautomation.width",
            "the connection plate width",
            input.width,
        )?;
        let height = validate_length(
            "steelautomation.height",
            "the connection plate height",
            input.height,
        )?;
        let thickness = validate_length(
            "steelautomation.thickness",
            "the connection plate thickness",
            input.thickness,
        )?;
        let tolerance = input.tolerance;
        if !(tolerance.is_finite() && (0.0..=MAX_TOLERANCE).contains(&tolerance)) {
            return Err(invalid(
                "steelautomation.tolerance",
                format!(
                    "the tolerance must be finite and in [0, {MAX_TOLERANCE}], got {tolerance}"
                ),
            ));
        }
        let bound = if tolerance == 0.0 {
            ZERO_TOLERANCE_TOUCH
        } else {
            tolerance
        };

        let drawing = self.drawing(command.document)?.clone();
        let members = member_candidates(&drawing);
        let existing = existing_connection_pairs(&drawing);
        let mut plans: Vec<PlatePlan> = Vec::new();
        let mut skipped = 0usize;
        for first in 0..members.len() {
            for second in (first + 1)..members.len() {
                let (point_a, point_b, distance) = closest_points_on_segments(
                    members[first].start,
                    members[first].end,
                    members[second].start,
                    members[second].end,
                );
                if !distance.is_finite() {
                    return Err(invalid(
                        "steelautomation.geometry",
                        format!(
                            "the closest-point distance of member {} and member {} is not finite",
                            members[first].id.0, members[second].id.0
                        ),
                    ));
                }
                if distance > bound {
                    continue;
                }
                let id_a = members[first].id.0;
                let id_b = members[second].id.0;
                let key = (id_a.min(id_b), id_a.max(id_b));
                if existing.contains(&key) {
                    skipped += 1;
                    continue;
                }
                let center = Point3 {
                    x: (point_a.x + point_b.x) * 0.5,
                    y: (point_a.y + point_b.y) * 0.5,
                    z: (point_a.z + point_b.z) * 0.5,
                };
                if !finite_point(center) {
                    return Err(invalid(
                        "steelautomation.geometry",
                        format!(
                            "the connection centre of member {id_a} and member {id_b} is not \
                             finite"
                        ),
                    ));
                }
                plans.push(PlatePlan {
                    first,
                    second,
                    center,
                });
            }
        }
        let candidate_pairs = plans.len() + skipped;
        if plans.len() > MAX_PLATES {
            return Err(invalid(
                "steelautomation.cap",
                format!(
                    "STEELAUTOMATION found {} pair(s) to connect, but one command creates at most \
                     {MAX_PLATES} connections; nothing was written",
                    plans.len()
                ),
            ));
        }
        if plans.is_empty() {
            return Err(invalid(
                "steelautomation.none",
                format!(
                    "STEELAUTOMATION found no member pair within tolerance {tolerance} that needs \
                     a new connection ({skipped} existing connection pair(s) skipped); nothing was \
                     written"
                ),
            ));
        }
        if !self.has_solid_modeler() {
            return Err(CadError::Unsupported(
                crate::app_drawing::solids::SOLID_MODELER_UNSUPPORTED.into(),
            ));
        }
        if self.solid_boolean_running() {
            return Err(CadError::Unsupported(
                "steelautomation.kernel_busy: a solid boolean is running; wait for it to settle"
                    .into(),
            ));
        }

        // The candidate document does not yet hold this batch, so the
        // `structural_connection` `auto_name` count is advanced by hand: the
        // first name is exactly `auto_name`, and every later plate shifts it by
        // one (`Connection 1`, `Connection 2`, ...) as repeated `auto_name`
        // calls on the growing candidate would.
        let taken = drawing
            .bim_elements()
            .values()
            .filter(|element| element.category.as_deref() == Some(CONNECTION_CATEGORY))
            .count();
        let first_name = auto_name(&drawing, CONNECTION_CATEGORY, CONNECTION_PREFIX);
        let names: Vec<String> = (0..plans.len())
            .map(|index| {
                if index == 0 {
                    first_name.clone()
                } else {
                    format!("{CONNECTION_PREFIX} {}", taken + 1 + index)
                }
            })
            .collect();

        let mut entries = Vec::with_capacity(plans.len());
        for (index, plan) in plans.iter().enumerate() {
            let corners =
                plate_corners(plan.center, width, height, thickness).ok_or_else(|| {
                    invalid(
                        "steelautomation.geometry",
                        format!(
                            "the plate profile for member {} and member {} is not finite",
                            members[plan.first].id.0, members[plan.second].id.0
                        ),
                    )
                })?;
            let profile = plate_profile(corners);
            let body = self.exact_solid(
                session,
                command,
                &profile,
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                thickness,
                "steelautomation",
            )?;
            let first = &members[plan.first];
            let second = &members[plan.second];
            let name = &names[index];
            let mut psets = vec![
                pset(
                    "Dimensions",
                    vec![
                        real_property("Width", width),
                        real_property("Height", height),
                        real_property("Thickness", thickness),
                        real_property("Volume", width * height * thickness),
                    ],
                ),
                pset(
                    "Identity Data",
                    vec![
                        text_property("Category", CONNECTION_CATEGORY),
                        text_property("Name", name),
                        text_property("ConnectionType", "auto"),
                        text_property("MemberAId", first.id.0.to_string()),
                        text_property("MemberAName", first.name.clone()),
                        text_property("MemberBId", second.id.0.to_string()),
                        text_property("MemberBName", second.name.clone()),
                        real_property("CenterX", plan.center.x),
                        real_property("CenterY", plan.center.y),
                        real_property("CenterZ", plan.center.z),
                    ],
                ),
            ];
            if let Some(level) = level_pset_for_z(&drawing, plan.center.z) {
                psets.push(level);
            }
            let element = native_element(CONNECTION_CATEGORY, name, psets);
            entries.push(
                ArchitectureEntry::typed(
                    SemanticGeometry::Body3d(Box::new(body)),
                    crate::app_drawing::solids::SOLID_TYPE_KEY,
                )
                .with_element(element),
            );
        }

        // All validation and every modeler call are done; one commit stages
        // every plate and its BIM identity in a single revision/undo step.
        let mut outcome = self.insert_with_bim(session, command, entries, "steelautomation")?;
        let created = outcome.objects.len();
        let total_entities = self.drawing(command.document)?.entities().count();
        outcome.diagnostics = vec![Diagnostic {
            object: outcome.objects.first().copied(),
            code: "steelautomation.applied".into(),
            message: format!(
                "steelautomation: candidate pairs {candidate_pairs}, created {created}, skipped \
                 {skipped}, total entities {total_entities}"
            ),
        }];
        Ok(outcome)
    }
}
