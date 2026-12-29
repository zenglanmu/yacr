
/// The supported NPT (ASME B1.20.1) taper pipe thread table (the single Rust
/// source; the front-end `NPT_THREADS` in
/// `apps/desktop-ui/src/domains/mechanical/hole.ts` mirrors it for the panel
/// and the grammar resolves only the nominal). Every `tap_drill` is the common
/// NPT tap-drill diameter in millimetres. These rows keep their own table
/// separate from [`PIPE_THREADS`] and [`BSPT_THREADS`] because the NPT nominal
/// sizes and tap drills differ (`NPT1/2` needs 18.259 while `G1/2` needs 19.0
/// and `R1/2` needs 18.5).
pub(super) const NPT_THREADS: [PipeThread; 9] = [
    PipeThread {
        name: "NPT1/8",
        nominal: 10.287,
        tap_drill: 8.334,
    },
    PipeThread {
        name: "NPT1/4",
        nominal: 13.716,
        tap_drill: 11.113,
    },
    PipeThread {
        name: "NPT3/8",
        nominal: 17.145,
        tap_drill: 14.684,
    },
    PipeThread {
        name: "NPT1/2",
        nominal: 21.336,
        tap_drill: 18.259,
    },
    PipeThread {
        name: "NPT3/4",
        nominal: 26.670,
        tap_drill: 23.416,
    },
    PipeThread {
        name: "NPT1",
        nominal: 33.401,
        tap_drill: 29.369,
    },
    PipeThread {
        name: "NPT1-1/4",
        nominal: 42.164,
        tap_drill: 38.1,
    },
    PipeThread {
        name: "NPT1-1/2",
        nominal: 48.260,
        tap_drill: 44.45,
    },
    PipeThread {
        name: "NPT2",
        nominal: 60.325,
        tap_drill: 56.356,
    },
];

/// Largest accepted tap-drill diameter difference: `5` vs `5.0` and parsed
/// decimals such as `6.8` compare within this tolerance.
const TAP_DRILL_TOLERANCE: f64 = 1e-6;

/// Resolve a standard designation case-insensitively (`M`/`m` and the `x`
/// separator both match either case; the canonical name is returned).
pub(super) fn metric_thread(name: &str) -> Option<&'static MetricThread> {
    METRIC_THREADS
        .iter()
        .find(|thread| thread.name.eq_ignore_ascii_case(name.trim()))
}

/// Resolve one unified inch UNC/UNF designation case-insensitively (the digits,
/// `#`, `/` and `-` of the canonical names carry no case; the canonical name is
/// returned).
fn inch_thread(name: &str) -> Option<&'static InchThread> {
    INCH_THREADS
        .iter()
        .find(|thread| thread.name.eq_ignore_ascii_case(name.trim()))
}

/// Resolve one BSPP parallel pipe designation case-insensitively (`G`/`g`; the
/// digits, `/` and `-` of the canonical names carry no case; the canonical
/// name is returned).
fn pipe_thread(name: &str) -> Option<&'static PipeThread> {
    PIPE_THREADS
        .iter()
        .find(|thread| thread.name.eq_ignore_ascii_case(name.trim()))
}

/// Resolve one BSPT taper pipe designation case-insensitively (`R`/`r`; the
/// digits, `/` and `-` of the canonical names carry no case; the canonical
/// name is returned).
fn bspt_thread(name: &str) -> Option<&'static PipeThread> {
    BSPT_THREADS
        .iter()
        .find(|thread| thread.name.eq_ignore_ascii_case(name.trim()))
}

/// Resolve one NPT taper pipe designation case-insensitively (`NPT`/`npt`; the
/// digits, `/` and `-` of the canonical names carry no case; the canonical
/// name is returned).
fn npt_thread(name: &str) -> Option<&'static PipeThread> {
    NPT_THREADS
        .iter()
        .find(|thread| thread.name.eq_ignore_ascii_case(name.trim()))
}

/// Resolve a standard designation (ISO metric coarse/fine, unified inch
/// UNC/UNF, BSPP parallel pipe, BSPT taper pipe or NPT taper pipe)
/// case-insensitively to its canonical name, nominal (major) diameter and
/// tap-drill diameter, in millimetres. The host validates the main hole
/// diameter against the tap drill; the grammar mirrors only the name and
/// nominal.
pub(super) fn thread_standard(name: &str) -> Option<(&'static str, f64, f64)> {
    if let Some(thread) = metric_thread(name) {
        return Some((thread.name, thread.nominal, thread.tap_drill));
    }
    if let Some(thread) = inch_thread(name) {
        return Some((thread.name, thread.nominal, thread.tap_drill));
    }
    pipe_thread(name)
        .or_else(|| bspt_thread(name))
        .or_else(|| npt_thread(name))
        .map(|thread| (thread.name, thread.nominal, thread.tap_drill))
}

/// Parse one plain decimal (`[+-]digits[.digits]`) the same narrow way the
/// grammar's `parse_signed_decimal` does: no exponent, no bare `.`/`5.`, and a
/// magnitude that overflows to a non-finite `f64` is refused.
fn parse_decimal(text: &str) -> Option<f64> {
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    let digits_only = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    match digits.split_once('.') {
        Some((whole, fraction)) => {
            if !digits_only(whole) || !digits_only(fraction) {
                return None;
            }
        }
        None => {
            if !digits_only(digits) {
                return None;
            }
        }
    }
    let value: f64 = text.parse().ok()?;
    value.is_finite().then_some(value)
}

/// Parse the `<major>x<pitch>` tail shared by the custom metric and custom
/// trapezoidal designations. Both numbers are finite positive plain decimals,
/// the pitch is smaller than the major diameter and neither exceeds
/// [`HOLE_MAX_THREAD_NOMINAL`]; the tap drill is `major - pitch`.
fn custom_pair(rest: &str) -> Option<(f64, f64)> {
    let (major_text, pitch_text) = rest.split_once(['x', 'X'])?;
    let major = parse_decimal(major_text)?;
    let pitch = parse_decimal(pitch_text)?;
    if !(major.is_finite() && major > 0.0 && pitch.is_finite() && pitch > 0.0) {
        return None;
    }
    if pitch >= major || major > HOLE_MAX_THREAD_NOMINAL || pitch > HOLE_MAX_THREAD_NOMINAL {
        return None;
    }
    let tap_drill = major - pitch;
    if !(tap_drill.is_finite() && tap_drill > 0.0) {
        return None;
    }
    Some((major, pitch))
}

/// Resolve a custom metric designation `M<major>x<pitch>` to its canonical
/// name, major diameter, pitch and tap-drill diameter (`major - pitch`).
/// Both numbers are finite positive plain decimals, the pitch is smaller than
/// the major diameter and neither exceeds [`HOLE_MAX_THREAD_NOMINAL`].
pub(super) fn custom_metric(name: &str) -> Option<(String, f64, f64, f64)> {
    let rest = name.trim().strip_prefix(['M', 'm'])?;
    let (major, pitch) = custom_pair(rest)?;
    Some((format!("M{major}x{pitch}"), major, pitch, major - pitch))
}

/// Resolve a custom metric trapezoidal designation `Tr<major>x<pitch>`
/// (case-insensitive `Tr`/`TR`/`tr` and `x`/`X`) to its canonical name, major
/// diameter, pitch and tap-drill diameter (`major - pitch`). The digits follow
/// the same rules as [`custom_metric`], and the canonical name is
/// `Tr<major>x<pitch>` (uppercase `T`, lowercase `r` and `x`).
pub(super) fn custom_trapezoidal(name: &str) -> Option<(String, f64, f64, f64)> {
    let text = name.trim();
    let mut chars = text.chars();
    let t = chars.next()?;
    let r = chars.next()?;
    if !matches!(t, 'T' | 't') || !matches!(r, 'r' | 'R') {
        return None;
    }
    let (major, pitch) = custom_pair(chars.as_str())?;
    Some((format!("Tr{major}x{pitch}"), major, pitch, major - pitch))
}

/// The cosmetic thread circle appended to the hole transaction.
#[derive(Debug, Clone, Copy)]
pub(super) struct CosmeticThread {
    /// Hole centre on the hole's top plane.
    pub(super) center: Point3,
    /// Thread nominal (major) diameter: finite, positive, at most
    /// [`HOLE_MAX_THREAD_NOMINAL`] and larger than the main hole diameter.
    pub(super) nominal: f64,
}

/// Validate the optional `thread_standard` and `thread_nominal` before
/// selection or kernel work.
///
/// Returns the nominal when present so the caller can build the circle on the
/// resolved hole top plane.
pub(super) fn validate_thread(input: &HoleInput) -> CadResult<Option<f64>> {
    let mut custom_designation: Option<(String, f64, &'static str)> = None;
    if let Some(name) = input.thread_standard.as_deref() {
        let (canonical, tap_drill) = match thread_standard(name) {
            Some((canonical, _, tap_drill)) => (canonical.to_string(), tap_drill),
            None => {
                let (canonical, major, _pitch, tap_drill, family) = custom_metric(name)
                    .map(|(canonical, major, pitch, tap_drill)| {
                        (canonical, major, pitch, tap_drill, "metric")
                    })
                    .or_else(|| {
                        custom_trapezoidal(name).map(|(canonical, major, pitch, tap_drill)| {
                            (canonical, major, pitch, tap_drill, "trapezoidal")
                        })
                    })
                    .ok_or_else(|| {
                        invalid(
                            "hole.thread",
                            format!(
                                "unknown thread designation `{name}`; expected an ISO metric \
                                 coarse or fine thread M3, M3x0.35, M4, M4x0.5, M5, M5x0.5, M6, \
                                 M6x0.75, M8, M8x1, M10, M10x1.25, M12, M12x1.25, M14x1.5, M16, \
                                 M16x1.5, M18x1.5, M20, M20x1.5, M24, M24x2, M30, M30x2, M36, \
                                 M36x3, a unified inch UNC/UNF thread #4-40, #6-32, #8-32, \
                                 #10-24, #10-32, 1/4-20, 1/4-28, 5/16-18, 5/16-24, 3/8-16, \
                                 3/8-24, 7/16-14, 1/2-13, 1/2-20, 5/8-11, 3/4-10, 3/4-16, \
                                 7/8-9, 7/8-14, 1-8, 1-12, 1-1/4-7, 1-1/4-12, a BSPP parallel \
                                 pipe thread G1/8, G1/4, G3/8, G1/2, G3/4, G1, G1-1/4, \
                                 G1-1/2, G2, a BSPT taper pipe thread R1/8, R1/4, R3/8, \
                                 R1/2, R3/4, R1, R1-1/4, R1-1/2, R2, an NPT taper pipe \
                                 thread NPT1/8, NPT1/4, NPT3/8, NPT1/2, NPT3/4, NPT1, \
                                 NPT1-1/4, NPT1-1/2, NPT2, or a custom metric \
                                 thread M<major>x<pitch> (positive finite major and pitch, \
                                 pitch < major), or a custom trapezoidal thread \
                                 Tr<major>x<pitch> (positive finite major and pitch, pitch < \
                                 major)"
                            ),
                        )
                    })?;
                custom_designation = Some((canonical.clone(), major, family));
                (canonical, tap_drill)
            }
        };
        if (input.diameter - tap_drill).abs() > TAP_DRILL_TOLERANCE {
            return Err(invalid(
                "hole.thread_standard",
                format!(
                    "{} needs the {:.2} tap-drill hole diameter, got {:.2}",
                    canonical, tap_drill, input.diameter
                ),
            ));
        }
    }
    let Some(nominal) = input.thread_nominal else {
        if let Some((canonical, _major, family)) = &custom_designation {
            return Err(invalid(
                "hole.thread",
                format!(
                    "the custom {family} designation {canonical} needs its major diameter as \
                     the thread nominal"
                ),
            ));
        }
        return Ok(None);
    };
    if !(nominal.is_finite() && nominal > 0.0) {
        return Err(invalid(
            "hole.thread",
            format!("the thread nominal diameter must be finite and positive, got {nominal}"),
        ));
    }
    if nominal > HOLE_MAX_THREAD_NOMINAL {
        return Err(invalid(
            "hole.thread",
            format!(
                "the thread nominal diameter must be at most {HOLE_MAX_THREAD_NOMINAL}, \
                 got {nominal}"
            ),
        ));
    }
    if let Some((canonical, major, family)) = &custom_designation {
        if (nominal - *major).abs() > TAP_DRILL_TOLERANCE {
            return Err(invalid(
                "hole.thread",
                format!(
                    "thread nominal {nominal} does not match the custom {family} designation \
                     {canonical} (nominal {major})"
                ),
            ));
        }
    }
    if nominal <= input.diameter {
        return Err(invalid(
            "hole.thread_diameter",
            format!(
                "the thread nominal diameter must be larger than the hole diameter {}, \
                 got {nominal}",
                input.diameter
            ),
        ));
    }
    Ok(Some(nominal))
}

/// The render attributes of the cosmetic circle: sketch construction geometry.
pub(super) fn construction_attributes() -> EntityRenderAttributes {
    let mut attributes = EntityRenderAttributes::default();
    attributes.construction = true;
    attributes
}

/// The next free draw order above every model-space entity.
fn next_draw_order(drawing: &DrawingDatabase) -> i64 {
    drawing
        .model_space()
        .iter()
        .map(|entity| entity.draw_order)
        .max()
        .map(|max| max.saturating_add(1))
        .unwrap_or(0)
}

/// Build the model-space construction `CIRCLE` entity for `thread`: a fresh
/// entity id, the next model-space draw order, layer 0 and world `+Z` normal.
pub(super) fn build_circle(drawing: &mut DrawingDatabase, thread: CosmeticThread) -> DbEntity {
    let id = drawing.allocate_entity_id();
    let draw_order = next_draw_order(drawing);
    DbEntity {
        object: DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: thread.center,
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: thread.nominal * 0.5,
        },
        draw_order,
    }
}
