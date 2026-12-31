#![allow(unused_imports, unused_macros)]
use super::*;

impl InputTracker {
    /// A fresh tracker with the marker at the left edge and DPR `1.0`.
    pub fn new() -> Self {
        Self::default()
    }

    /// The current marker offset, always in `[0, 1)`.
    pub fn marker_offset(&self) -> f32 {
        self.marker_offset
    }

    /// The last reported device pixel ratio.
    pub fn dpr(&self) -> f32 {
        self.dpr
    }

    /// The most recent accepted `resize` rect (CAD viewport in logical px), if
    /// any.
    pub fn last_rect(&self) -> Option<crate::layout::CadMetrics> {
        self.rect
    }

    /// Whether the pointer is currently down.
    pub fn is_active(&self) -> bool {
        self.active
    }

    /// Consume the "input set the marker since the last frame" flag.
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// Apply a fixed animation step to the marker (bounded, wrapping).
    pub fn advance_animation(&mut self, step: f32) {
        self.marker_offset = wrap01(self.marker_offset + step);
    }

    /// Validate and apply an input, returning an explicit acknowledgement.
    pub fn apply(&mut self, input: &ProbeInput) -> ProbeInputAck {
        let terminal = input.kind.is_terminal();
        let reject = |tracker: &Self, reason: &str| ProbeInputAck {
            accepted: false,
            sequence: input.sequence,
            marker_offset: tracker.marker_offset,
            terminal,
            reason: Some(reason.to_string()),
        };

        if let Some(reason) = first_non_finite(input) {
            return reject(self, reason);
        }
        // A pinch's incremental scale must be strictly positive. Zero and
        // negative multipliers are refused by name rather than treated as "no
        // zoom": they would silently discard a user gesture (or invert it).
        if input.kind == InputKind::Pinch {
            if let Some(scale) = input.scale {
                if scale <= 0.0 {
                    return reject(self, "invalid_pinch_scale");
                }
            }
            // The optional gesture boundary is parsed strictly: an unknown token
            // is refused by name instead of silently keeping the stateless path
            // (which would drop the user's history segment without saying so).
            if let Some(phase) = input.phase.as_deref() {
                if !matches!(phase, "begin" | "update" | "end") {
                    return reject(self, crate::protocol::PINCH_UNKNOWN_PHASE);
                }
            }
        }
        if let Some(last) = self.last_sequence {
            if input.sequence <= last {
                return reject(self, "out_of_order_sequence");
            }
        }

        self.last_sequence = Some(input.sequence);
        match input.kind {
            InputKind::PointerDown => {
                self.active = true;
                self.set_marker_from_pointer(input);
            }
            InputKind::PointerMove => {
                if self.active {
                    self.set_marker_from_pointer(input);
                }
            }
            InputKind::PointerUp => {
                self.set_marker_from_pointer(input);
                self.active = false;
            }
            // A double-click is a transient repeat request; it changes no marker
            // or press state.
            InputKind::PointerDouble => {}
            InputKind::PointerCancel | InputKind::Blur => {
                self.active = false;
            }
            // A transient, non-terminal event: the pointer left the surface. It
            // moves no marker and ends no press (the contract has the UI send it
            // only with no button held), so it is a state-preserving no-op here.
            // The session resolves it to the overlay-only `ClearCursor` request.
            InputKind::PointerLeave => {}
            InputKind::Wheel => {
                if let Some(dy) = input.dy {
                    self.marker_offset = wrap01(self.marker_offset + dy * WHEEL_STEP);
                    self.dirty = true;
                }
            }
            // A pinch is continuous, never terminal and never a press: it moves
            // the marker to the midpoint of the two contacts (like a pointer
            // position) and leaves the press state exactly as it found it. Its
            // `dx`/`dy` are logical-pixel deltas (not part of the 1-D marker),
            // and `scale` is the real zoom multiplier the session maps; the
            // tracker validates the value and applies no zoom of its own.
            InputKind::Pinch => {
                self.set_marker_from_pointer(input);
            }
            // `Shift+Space` (selection cycling) is keyboard-only and carries no
            // coordinates: it moves no marker, ends no press and changes no
            // overlay, so the tracker only advances its sequence.
            InputKind::CycleSelection => {}
            InputKind::Resize => {
                if let (Some(width), Some(height)) = (input.width, input.height) {
                    if width > 0.0 && height > 0.0 {
                        self.surface = Some((width, height));
                        if let Some(dpr) = input.dpr {
                            if dpr > 0.0 {
                                self.dpr = dpr;
                            }
                        }
                        // Record the full logical rect for the host layout tracker.
                        self.rect = Some(crate::layout::CadMetrics {
                            x: input.x.unwrap_or(0.0),
                            y: input.y.unwrap_or(0.0),
                            width,
                            height,
                            dpr: self.dpr,
                            sequence: input.sequence,
                        });
                    }
                }
            }
        }

        ProbeInputAck {
            accepted: true,
            sequence: input.sequence,
            marker_offset: self.marker_offset,
            terminal,
            reason: None,
        }
    }

    fn set_marker_from_pointer(&mut self, input: &ProbeInput) {
        let width = input.width.or(self.surface.map(|(width, _)| width));
        if let (Some(x), Some(width)) = (input.x, width) {
            if width > 0.0 {
                self.marker_offset = clamp01(x / width);
                self.dirty = true;
            }
        }
    }
}
/// Return the reason for the first non-finite present parameter, if any.
pub(crate) fn first_non_finite(input: &ProbeInput) -> Option<&'static str> {
    let values = [
        input.x,
        input.y,
        input.dx,
        input.dy,
        input.width,
        input.height,
        input.dpr,
        input.scale,
    ];
    if values.into_iter().flatten().any(|value| !value.is_finite()) {
        Some("non_finite_parameter")
    } else {
        None
    }
}
pub(crate) fn clamp01(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}
pub(crate) fn wrap01(value: f32) -> f32 {
    if value.is_finite() {
        value.rem_euclid(UNIT_PERIOD)
    } else {
        0.0
    }
}
