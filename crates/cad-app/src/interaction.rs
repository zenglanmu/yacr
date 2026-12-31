//! Host- and UI-independent requests describing user interaction intent.
//!
//! These requests are separate from [`crate::Command`]: beginning a tool or
//! capturing a point does not itself create or commit a drawing transaction.

use cad_domain::{CadError, CadResult, Point3};

use crate::command_id::hatch::HatchPickOption;
use crate::draw_tool::{ToolParameter, ToolValue};

pub use crate::{DrawToolKind, MeasurementToolKind};

/// A point supplied either in world coordinates or in logical canvas space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PointInput {
    World(Point3),
    CanvasLocal {
        logical_position: [f64; 2],
        metrics_revision: u64,
    },
}

impl PointInput {
    /// Reject non-finite coordinates before they enter the interaction protocol.
    pub fn validate(self) -> CadResult<Self> {
        let valid = match self {
            Self::World(point) => point.x.is_finite() && point.y.is_finite() && point.z.is_finite(),
            Self::CanvasLocal {
                logical_position, ..
            } => logical_position.into_iter().all(f64::is_finite),
        };
        if valid {
            Ok(self)
        } else {
            Err(CadError::InvalidInput(
                "interaction point must be finite".into(),
            ))
        }
    }
}

/// Revision-tagged dimensions needed to interpret logical canvas coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportMetrics {
    logical_size: [f64; 2],
    physical_size: [u32; 2],
    scale_factor: f64,
    revision: u64,
}

impl ViewportMetrics {
    /// The three size/scale values are independently validated host-clipped
    /// measurements. Logical and physical dimensions may differ slightly from
    /// a scale-factor conversion because the host may round or clip them.
    pub fn new(
        logical_size: [f64; 2],
        physical_size: [u32; 2],
        scale_factor: f64,
        revision: u64,
    ) -> CadResult<Self> {
        let valid_logical = logical_size
            .into_iter()
            .all(|value| value.is_finite() && value > 0.0);
        let valid_physical = physical_size.into_iter().all(|value| value > 0);
        if !valid_logical || !valid_physical || !scale_factor.is_finite() || scale_factor <= 0.0 {
            return Err(CadError::InvalidInput(
                "viewport metrics require positive finite dimensions and scale".into(),
            ));
        }
        Ok(Self {
            logical_size,
            physical_size,
            scale_factor,
            revision,
        })
    }

    pub fn logical_size(self) -> [f64; 2] {
        self.logical_size
    }

    pub fn physical_size(self) -> [u32; 2] {
        self.physical_size
    }

    pub fn scale_factor(self) -> f64 {
        self.scale_factor
    }

    pub fn revision(self) -> u64 {
        self.revision
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerPhase {
    Down,
    Move,
    Up,
    Cancel,
}

/// The gesture boundary of a **bracketed** two-finger pinch run.
///
/// The wire (`probe_input` kind `pinch`) carries an optional `phase` token:
/// `begin` opens one navigation-history segment, `update` continues it, and
/// `end` closes it without moving the camera. A pinch request whose wire
/// `phase` was omitted keeps the legacy stateless behaviour (`phase: None`) and
/// records nothing; the token is parsed strictly by the caller, so an unknown
/// spelling is a named refusal rather than a silent fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinchPhase {
    /// First committed sample of a gesture: open a history segment.
    Begin,
    /// A continuation sample: merge into the open segment.
    Update,
    /// Terminal frame: close the segment and never move the camera.
    End,
}

impl PinchPhase {
    /// Parse the one wire spelling of a pinch phase token (lowercase).
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "begin" => Some(Self::Begin),
            "update" => Some(Self::Update),
            "end" => Some(Self::End),
            _ => None,
        }
    }
}

/// Identity of one pointer stream, stable across its phases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PointerId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerKind {
    Mouse,
    Touch,
    Pen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointerButton {
    Primary,
    Secondary,
    Middle,
    Back,
    Forward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub shift: bool,
    pub control: bool,
    pub alt: bool,
    pub meta: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionMode {
    Replace,
    Add,
    Toggle,
    Remove,
}

/// UI-agnostic interaction intent. None of these variants imply execution.
#[derive(Debug, Clone, PartialEq)]
pub enum InteractionRequest {
    BeginDraw(DrawToolKind),
    BeginMeasurement(MeasurementToolKind),
    /// Change the retained measurement algorithm choice without starting capture.
    SetMeasurementKind(MeasurementToolKind),
    /// Set one session-scoped tool parameter (ADR 0016 decision A).
    ///
    /// This is the **single** general channel that replaces ADR 0015 decision C's
    /// narrow `SetPolygonSides` request (which is gone — one parameter has exactly
    /// one entrance). The session validates the parameter's own range and kind and
    /// refuses explicitly, never a silent clamp; the request itself carries no
    /// behaviour.
    SetToolParameter {
        parameter: ToolParameter,
        value: ToolValue,
    },
    /// Apply one creation-time boundary option (Boundary Set / Remove / Add) to
    /// the active `HatchPick` capture from the session's **current selection**.
    ///
    /// The request carries only the option kind; the host resolves the real
    /// selection itself, so a UI can never inject a fabricated object source.
    /// The option edits capture state only (no document write, no transaction);
    /// a named refusal (`hatch.pick_not_active`, `hatch.set_empty`,
    /// `hatch.remove_empty`, `hatch.add_empty`) leaves the capture untouched.
    SetHatchPickOption(HatchPickOption),
    /// Submit the **terminal** text of a text tool (ADR 0019 decision A.1).
    ///
    /// This is the only string channel. It is deliberately its own request (a
    /// dedicated `cad_set_tool_text` IPC admits it) instead of an argument of
    /// `cad_command`: the command line accepts a *command name* only, and parsing
    /// a payload out of it was rejected earlier.
    ///
    /// Semantics are **terminal**: when the active tool requires text and its
    /// point complement is complete, the host completes the command immediately
    /// after storing the text — there is no second `Confirm`. Every refusal is
    /// named (`tool.text_not_awaiting`, `tool.text_points_incomplete`,
    /// `tool.text_empty`, `tool.text_too_long`) and opens no transaction.
    SetToolText {
        text: String,
    },
    /// Replace the text of the **current single selection** (ADR 0020 amendment
    /// B: the docked properties panel's editable field).
    ///
    /// This is the second string channel. It deliberately carries **no entity
    /// id**: the host resolves and validates its own current selection at apply
    /// time, so a UI cannot retarget a different object with a stale id. It is
    /// accepted only when the selection is exactly one **directly addressable**
    /// text entity (TEXT, MTEXT or MULTILEADER text; ADR-0021 D4); nothing
    /// selected, a multi-selection and any non-text selection are named refusals
    /// (`textedit.selection_empty`, `textedit.selection_multiple`,
    /// `textedit.target_not_text`, `textedit.mleader_content_not_text`) that open
    /// no transaction. Whole-string replacement only (no cursor-level editor).
    /// Newlines are stored as `\P` for MTEXT / MULTILEADER and refused for
    /// `AcDbText` (`textedit.newline_text`), so the panel's textarea and the
    /// popup share one policy.
    SetSelectedText {
        text: String,
    },
    /// Change one property on **every** currently selected entity (the docked
    /// properties panel's write path).
    ///
    /// Like [`Self::SetSelectedText`] it carries no entity id: the host resolves
    /// its own current selection at apply time, so a UI cannot retarget a
    /// different object. `key` and `value` follow the grammar of
    /// [`crate::property_value`] (`layer`, `color`, `linetype`, `lineweight`,
    /// `transparency`); `text` is refused here because it has its own path. Every
    /// refusal is named (`property.selection_empty`, `property.unsupported_key`,
    /// `property.invalid_value`, `property.unknown_layer`,
    /// `property.unknown_linetype`, `property.ambiguous_name`,
    /// `property.not_addressable`, `property.target_missing`) and opens no
    /// transaction. A successful edit is one transaction / one undo step; a value
    /// every selected entity already holds changes nothing and records no undo
    /// entry.
    SetSelectedProperty {
        key: String,
        value: String,
    },
    /// Acknowledge the UI-local dismissal of the open text prompt (the first
    /// `Esc`, ADR 0019 decision A.1).
    ///
    /// This is **not** a cancel: the tool stays active and still awaits text, so
    /// the text may still be submitted. It is refused explicitly when no text
    /// prompt is open. The second `Esc` is the ordinary [`Self::Cancel`].
    DismissTextFocus,
    /// Replace any current capture with navigation pan mode; no zero-delta pan is emitted.
    BeginPan,
    /// Clear only the live cursor marker, preserving captured points and tool lifecycle.
    ClearCursor,
    SelectAt {
        point: PointInput,
        mode: SelectionMode,
    },
    /// `Shift+Space`: select the next candidate of the overlapping stack under
    /// the live cursor.
    ///
    /// The request carries **no** candidate list and no point: the host resolves
    /// the stack itself through the one multi-candidate pick at its own current
    /// cursor ([`Self::MoveCursor`]'s last validated position), so a UI can never
    /// inject an identity the pick did not find. `candidates[0]` stays exactly
    /// what a click selects; this request only steps further down the same stack
    /// while `SELECTIONCYCLING` is positive. No candidate, a miss, a single
    /// candidate or a disabled variable is a named status sentence, never a
    /// fabricated selection.
    CycleSelection,
    CapturePoint(PointInput),
    /// A double-click on the CAD surface: re-apply the last PressPull distance to
    /// the current selection (the first click already selected the face/body).
    RepeatPressPull {
        point: PointInput,
    },
    MoveCursor(PointInput),
    Confirm,
    Cancel,
    Pointer {
        id: PointerId,
        kind: PointerKind,
        phase: PointerPhase,
        button: Option<PointerButton>,
        position: PointInput,
        modifiers: Modifiers,
    },
    Scroll {
        delta_logical: [f64; 2],
        position: PointInput,
        modifiers: Modifiers,
    },
    /// Continuous two-finger pinch: pan by the midpoint movement, then zoom by
    /// the incremental multiplier about the midpoint.
    ///
    /// `delta_logical` is the midpoint movement since the previous pinch event in
    /// canvas-local logical pixels, with the same sign convention as the pointer /
    /// multi-touch pan (`x` right, `y` down) — **not** the inverted wheel
    /// `deltaY`. `scale` is the incremental multiplier (`1.0` = no zoom, `> 1.0`
    /// = zoom in) and must be finite and strictly positive; the host refuses
    /// anything else instead of applying it.
    ///
    /// `phase` is the optional gesture boundary. `None` is the legacy stateless
    /// pinch (one sample, no begin/end frame): it still cancels an active tool and
    /// moves the camera, but records no navigation-history step. `Some(Begin)` /
    /// `Some(Update)` bracket a continuous gesture into **one** `VIEWBACK` /
    /// `VIEWFORWARD` step, and `Some(End)` closes that step without moving the
    /// camera (its delta and scale are ignored). A pinch session without a
    /// bracketed `end` still ends with [`Self::Pointer`] `Cancel`, which closes
    /// any open run and keeps whatever the gesture already recorded.
    Pinch {
        position: PointInput,
        delta_logical: [f64; 2],
        scale: f64,
        /// The gesture boundary; `None` keeps the legacy stateless pinch.
        phase: Option<PinchPhase>,
    },
}

impl InteractionRequest {
    /// Validate numeric input without assigning behavior to the request.
    pub fn validate(&self) -> CadResult<()> {
        match self {
            Self::CapturePoint(point) | Self::MoveCursor(point) => point.validate().map(|_| ()),
            Self::RepeatPressPull { point } => point.validate().map(|_| ()),
            Self::SelectAt { point, .. } => point.validate().map(|_| ()),
            Self::Pointer { position, .. } => position.validate().map(|_| ()),
            Self::Scroll {
                delta_logical,
                position,
                ..
            } => {
                if !delta_logical.iter().all(|value| value.is_finite()) {
                    return Err(CadError::InvalidInput("scroll delta must be finite".into()));
                }
                position.validate().map(|_| ())
            }
            Self::Pinch {
                position,
                delta_logical,
                scale,
                ..
            } => {
                if !delta_logical.iter().all(|value| value.is_finite()) {
                    return Err(CadError::InvalidInput("pinch delta must be finite".into()));
                }
                if !scale.is_finite() || *scale <= 0.0 {
                    return Err(CadError::InvalidInput(
                        "pinch scale must be finite and greater than zero".into(),
                    ));
                }
                position.validate().map(|_| ())
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_metrics_reject_invalid_dimensions_or_scale() {
        assert!(ViewportMetrics::new([640.0, 480.0], [1280, 960], 2.0, 7).is_ok());
        assert!(ViewportMetrics::new([0.0, 480.0], [1280, 960], 2.0, 7).is_err());
        assert!(ViewportMetrics::new([640.0, f64::NAN], [1280, 960], 2.0, 7).is_err());
        assert!(ViewportMetrics::new([640.0, 480.0], [1280, 0], 2.0, 7).is_err());
        assert!(ViewportMetrics::new([640.0, 480.0], [1280, 960], f64::INFINITY, 7).is_err());
    }

    #[test]
    fn synthetic_interaction_rejects_non_finite_coordinates() {
        let request = InteractionRequest::CapturePoint(PointInput::CanvasLocal {
            logical_position: [12.0, f64::NAN],
            metrics_revision: 3,
        });
        assert!(request.validate().is_err());
    }

    #[test]
    fn synthetic_pointer_identity_and_move_without_button_are_preserved() {
        let request = InteractionRequest::Pointer {
            id: PointerId(17),
            kind: PointerKind::Touch,
            phase: PointerPhase::Move,
            button: None,
            position: PointInput::CanvasLocal {
                logical_position: [8.0, 21.0],
                metrics_revision: 4,
            },
            modifiers: Modifiers::default(),
        };
        assert!(request.validate().is_ok());
        assert!(matches!(
            request,
            InteractionRequest::Pointer {
                id: PointerId(17),
                kind: PointerKind::Touch,
                phase: PointerPhase::Move,
                button: None,
                ..
            }
        ));
    }

    #[test]
    fn synthetic_pinch_requires_a_finite_delta_and_a_positive_scale() {
        let point = PointInput::CanvasLocal {
            logical_position: [8.0, 21.0],
            metrics_revision: 4,
        };
        assert!(InteractionRequest::Pinch {
            position: point,
            delta_logical: [3.0, -2.0],
            scale: 1.25,
            phase: None,
        }
        .validate()
        .is_ok());

        for (delta_logical, scale) in [
            ([f64::NAN, 0.0], 1.0),
            ([0.0, f64::INFINITY], 1.0),
            ([0.0, 0.0], 0.0),
            ([0.0, 0.0], -1.0),
            ([0.0, 0.0], f64::INFINITY),
        ] {
            assert!(
                InteractionRequest::Pinch {
                    position: point,
                    delta_logical,
                    scale,
                    phase: None,
                }
                .validate()
                .is_err(),
                "pinch {delta_logical:?} scale {scale} must be refused"
            );
        }
    }

    #[test]
    fn synthetic_selection_has_a_validated_target() {
        let request = InteractionRequest::SelectAt {
            point: PointInput::CanvasLocal {
                logical_position: [f64::INFINITY, 2.0],
                metrics_revision: 1,
            },
            mode: SelectionMode::Replace,
        };
        assert!(request.validate().is_err());
    }
}
