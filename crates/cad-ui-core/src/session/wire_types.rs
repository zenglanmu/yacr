//! Small wire value types shared by the command, orbit and view channels.
//!
//! Split out of `wire.rs` for the code-size gate. They carry no policy: the
//! gates and parsers live in `admission.rs`, and `wire.rs` re-exports these so
//! every existing `wire::…` path is unchanged.
/// One typed tool input admitted on the owner thread.
///
/// `Point` is a world coordinate (or an offset from the current drawing tool's
/// last captured point) and is captured without object snap or drafting
/// constraints. `Close`/`Undo` edit the live LINE capture (no database write
/// until the closing commit).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ToolInputRequest {
    /// Capture an exact world point, or a relative offset from the last point.
    Point {
        /// The typed coordinate or offset.
        point: cad_domain::Point3,
        /// Whether `point` is an offset from the previous captured point.
        relative: bool,
    },
    /// Close the active LINE chain back to its first point and commit it.
    Close,
    /// Drop the most recent LINE vertex (the most recent segment).
    Undo,
    /// Choose a SLICE cutting-plane option on the active `draw.slice` capture
    /// (`3points`/`XY`/`YZ`/`ZX`/`Zaxis`/`View`; the recognised `Object`/
    /// `Surface` options are refused by name). Capture state only.
    SlicePlane(cad_app::SlicePlane),
    /// Apply a typed numeric value to the active capture and confirm it.
    ///
    /// The session maps the value to the tool's own parameter (today: CIRCLE's
    /// radius) and completes the capture in one owner-thread step, so the value
    /// and the confirming command can never be split across two batches.
    Value {
        /// The typed value.
        number: f64,
    },
}

/// Admission result of a queued/applied command: **accepted**, not completed.
///
/// `{accepted:true}` is the whole promise: on the desktop it means *queued* onto
/// the owner thread, and on a synchronous sink it means *applied*. The real
/// outcome surfaces through `cad_status.error`. It lives here (rather than in the
/// Tauri layer) so both hosts answer the identical wire shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct CadCommandAck {
    /// Always `true` for an admitted command; it never reports completion.
    pub accepted: bool,
}

impl CadCommandAck {
    /// The only acknowledgement this layer produces.
    pub fn accepted() -> Self {
        Self { accepted: true }
    }
}

/// One AutoCAD-style abbreviation the router accepts, as the chrome consumes it.
///
/// `command` is the canonical selector the alias normalizes onto (never another
/// alias), so a frontend can display the target without re-resolving anything.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CadCommandAlias {
    /// The typed abbreviation, e.g. `L`.
    pub alias: String,
    /// The canonical selector it resolves to, e.g. `LINE`.
    pub command: String,
}

/// The stable refusal of a `cad_orbit` request whose angles are not finite.
///
/// Shared by the wire parser ([`super::admission::parse_orbit`]) and every host, so
/// a NaN/infinite delta is refused by name instead of corrupting the camera.
pub const ORBIT_ANGLES_NOT_FINITE: &str =
    "orbit.angles_not_finite: cad_orbit needs finite yaw and pitch";

/// The stable refusal of a `cad_orbit` request whose `phase` token is unknown.
///
/// Omitting `phase` is **not** an error: it is the legacy `{yaw, pitch}` shape and
/// means [`OrbitPhase::Update`]. Only a present-but-unrecognized token is refused,
/// before anything is queued.
pub const ORBIT_UNKNOWN_PHASE: &str =
    "orbit.unknown_phase: cad_orbit phase must be begin, update or end";

/// The boundary phase of one typed ViewCube orbit gesture.
///
/// `cad_orbit` historically carried only `{yaw, pitch}` and the application opened
/// a navigation step on the first delta while only another **command** closed it.
/// Two consecutive ViewCube drags therefore merged into one `VIEWBACK`/`VIEWFORWARD`
/// history step. The ViewCube now brackets its drag explicitly:
///
/// * [`Begin`](Self::Begin) — first delta of a drag: open the step, then rotate;
/// * [`Update`](Self::Update) — a continuation (also the omitted legacy default):
///   rotate, merging into the open step;
/// * [`End`](Self::End) — terminal frame: close the step and **never rotate**
///   (its angles are ignored, so a zero frame is valid).
///
/// This typed channel and the frontend pinch stream ([`crate::protocol::ProbeInput`]
/// `phase`) both carry the boundary. Pointer drags already bracket themselves
/// with `pointer_down`/`pointer_up` (and their cancel/blur path) and the host
/// closes the run there; the native toolkit trackpad pinch intake has no phase
/// and keeps the legacy stateless (unrecorded) rule, as does a pinch without a
/// `phase` field.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum OrbitPhase {
    /// First delta of a drag: open a navigation step, then rotate.
    Begin,
    /// A continuation delta, or the omitted legacy request: rotate and merge.
    #[default]
    Update,
    /// Terminal frame: close the navigation step, never rotate.
    End,
}

impl OrbitPhase {
    /// Parse the one wire spelling of a phase token (lowercase).
    ///
    /// Strict on purpose: an unrecognized token is refused by the caller with
    /// [`ORBIT_UNKNOWN_PHASE`] rather than silently treated as `Update`.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "begin" => Some(Self::Begin),
            "update" => Some(Self::Update),
            "end" => Some(Self::End),
            _ => None,
        }
    }
}

/// One typed orbit request: yaw/pitch deltas in radians, both finite.
///
/// Reached from the dedicated `cad_orbit` wire command (the WebView ViewCube), never
/// parsed out of the name-only `cad_command` funnel. It is carried verbatim — no
/// clamp and no default — because the application's orbit is a relative gesture and
/// a clamped delta would silently change the requested camera.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct OrbitDelta {
    /// Rotation about world +Z, radians.
    pub yaw: f64,
    /// Rotation about the view right axis, radians.
    pub pitch: f64,
    /// The gesture boundary this frame belongs to.
    ///
    /// The optional wire `phase` defaults to [`OrbitPhase::Update`] when omitted, so
    /// the legacy `cad_orbit { yaw, pitch }` shape keeps working unchanged.
    pub phase: OrbitPhase,
}
