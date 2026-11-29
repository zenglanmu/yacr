#![allow(unused_imports, unused_macros)]
use super::*;

/// A pointer update delivered by a host in logical pixels (y grows downward).
///
/// `contacts` is the total number of simultaneous contacts after this update,
/// `1` for a mouse drag. This is the only identity the policy needs: the drag
/// threshold and the draw/pan split key off contact count plus distance, not on
/// which physical finger moved.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointerUpdate {
    pub logical_position: [f64; 2],
    pub contacts: u8,
}
/// What the policy decided an input means. Hosts translate this into commands;
/// the policy never dispatches one itself (except the explicit cancel path,
/// which is documented below).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum InputOutcome {
    /// Nothing to do (for example a two-finger pan update).
    Ignored,
    /// Begin a navigate gesture (two-finger pan) at this logical position.
    BeginPan { logical: [f64; 2] },
    /// Continue a pan by a logical-pixel delta.
    Pan { delta: [f64; 2] },
    /// Commit the active draw/capture tool at this logical position.
    Commit { logical: [f64; 2] },
    /// Move a preview cursor without committing.
    Preview { logical: [f64; 2] },
    /// Begin a box zoom (whole multi-touch gesture or pinch) about this centre.
    BeginZoom { logical: [f64; 2] },
    /// Cancel the active tool: multi-touch took over, or a pointer was
    /// cancelled by the OS (gesture stolen by the system / browser).
    ToolCancelled { reason: CancelReason },
}
/// Why a tool was cancelled. Kept explicit so a host can show the right hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancelReason {
    /// A second contact arrived: multi-touch navigation wins, never a commit.
    MultiTouch,
    /// The OS/browser cancelled the pointer (for example an Android gesture was
    /// claimed, or the Web `pointercancel` fired).
    PointerCancelled,
}
/// Drag threshold in logical pixels before a single contact counts as a draw.
///
/// Chosen (audit U05): below this the pointer is treated as a tap/noise and only
/// moves a preview; at or above it the point is captured. 96px targets are the
/// minimum touch target (audit U01), so a threshold of a few pixels avoids
/// committing on the first jitter of a finger. A mouse click is a zero-length
/// drag and therefore commits on release without moving.
pub const DRAG_THRESHOLD_LOGICAL_PX: f64 = 4.0;
/// Pointer/gesture state machine shared by every host (audit U05).
///
/// ```text
/// Idle ──1 contact down──▶ Pending ──moved ≥ threshold──▶ Dragging
///   ▲                        │                              │
///   │      pointer cancel     │ 2nd contact                 │ 2nd contact
///   └────────────────────────┴──────────────▶ Navigate ◀────┘
/// ```
#[derive(Debug, Clone, PartialEq, Default)]
pub enum PointerPhase {
    /// No contact.
    #[default]
    Idle,
    /// One contact down, not yet past the drag threshold. `anchor` is the down
    /// position, `last` the latest position.
    Pending { anchor: [f64; 2], last: [f64; 2] },
    /// One contact drawing: the anchor has been committed as a point and moves
    /// update the preview cursor.
    Dragging { anchor: [f64; 2], last: [f64; 2] },
    /// Two or more contacts navigating (pan/zoom). Never commits a tool.
    Navigate { last: [f64; 2] },
}
/// The pointer/gesture policy plus the keyboard/IME focus state.
///
/// Holds the state that is genuinely shared: the pointer phase and whether a
/// text field currently owns focus (including an active IME composition).
#[derive(Debug, Clone, PartialEq)]
pub struct InputPolicy {
    phase: PointerPhase,
    /// True when a text field (search box, annotation text, dialog) has focus.
    text_focus: bool,
    /// True while the IME is composing characters (pinyin/kanji preedit).
    composing: bool,
}
impl Default for InputPolicy {
    fn default() -> Self {
        InputPolicy::new()
    }
}
impl InputPolicy {
    pub fn new() -> Self {
        InputPolicy {
            phase: PointerPhase::Idle,
            text_focus: false,
            composing: false,
        }
    }

    pub fn phase(&self) -> &PointerPhase {
        &self.phase
    }

    /// Record that a text field gained/lost focus. Losing focus also clears any
    /// composition, so a cancelled IME can never leak into a later shortcut.
    pub fn set_text_focus(&mut self, focused: bool) {
        self.text_focus = focused;
        if !focused {
            self.composing = false;
        }
    }

    pub fn text_focus(&self) -> bool {
        self.text_focus
    }

    /// Record IME composition start/update/end.
    pub fn set_composing(&mut self, composing: bool) {
        self.composing = composing;
    }

    pub fn composing(&self) -> bool {
        self.composing
    }

    /// Whether canvas keyboard shortcuts are currently suppressed (audit U06).
    ///
    /// True while a text field has focus **or** an IME composition is active, so
    /// a pinyin preedit is never interpreted as a command.
    pub fn shortcuts_suppressed(&self) -> bool {
        self.text_focus || self.composing
    }

    /// Feed one pointer update and get the decided outcome.
    ///
    /// This is the single transition function for the state machine. Multi-touch
    /// cancels an in-progress tool and enters navigation; a pointer cancel exits
    /// to idle and cancels any open tool.
    pub fn handle(&mut self, update: PointerUpdate) -> InputOutcome {
        if !finite2(update.logical_position) {
            // A non-finite position is never a valid gesture; drop it rather
            // than poison the phase with NaN.
            return InputOutcome::Ignored;
        }
        match update.contacts {
            0 => self.handle_up(update.logical_position),
            1 => self.handle_single(update.logical_position),
            _ => self.handle_multi(update.logical_position),
        }
    }

    /// An explicit pointer-cancel from the host (OS stole the gesture).
    pub fn pointer_cancelled(&mut self) -> InputOutcome {
        let was_active = !matches!(self.phase, PointerPhase::Idle);
        self.phase = PointerPhase::Idle;
        if was_active {
            InputOutcome::ToolCancelled {
                reason: CancelReason::PointerCancelled,
            }
        } else {
            InputOutcome::Ignored
        }
    }

    /// Force the policy back to idle (used on tool confirm/cancel, mode switch).
    pub fn reset(&mut self) {
        self.phase = PointerPhase::Idle;
    }

    fn handle_up(&mut self, logical: [f64; 2]) -> InputOutcome {
        let previous = std::mem::replace(&mut self.phase, PointerPhase::Idle);
        match previous {
            // A tap with no movement: commit at the down position. A mouse click
            // is exactly this (down then up with no drag).
            PointerPhase::Pending { anchor, .. } => InputOutcome::Commit { logical: anchor },
            // A drag release commits the point that was already captured at the
            // start of the drag, not a second point.
            PointerPhase::Dragging { anchor, .. } => InputOutcome::Commit { logical: anchor },
            // Releasing during navigation changes nothing: no commit ever.
            PointerPhase::Navigate { .. } => InputOutcome::Ignored,
            // A stray up with no down: drop it.
            PointerPhase::Idle => {
                let _ = logical;
                InputOutcome::Ignored
            }
        }
    }

    fn handle_single(&mut self, logical: [f64; 2]) -> InputOutcome {
        match self.phase.clone() {
            PointerPhase::Idle => {
                self.phase = PointerPhase::Pending {
                    anchor: logical,
                    last: logical,
                };
                InputOutcome::Preview { logical }
            }
            PointerPhase::Pending { anchor, .. } => {
                if distance(anchor, logical) >= DRAG_THRESHOLD_LOGICAL_PX {
                    self.phase = PointerPhase::Dragging {
                        anchor,
                        last: logical,
                    };
                    // Crossing the threshold is the commit: the anchor point is
                    // captured and subsequent moves only move the preview.
                    InputOutcome::Commit { logical: anchor }
                } else {
                    self.phase = PointerPhase::Pending {
                        anchor,
                        last: logical,
                    };
                    InputOutcome::Preview { logical }
                }
            }
            PointerPhase::Dragging { anchor, .. } => {
                self.phase = PointerPhase::Dragging {
                    anchor,
                    last: logical,
                };
                InputOutcome::Preview { logical }
            }
            // A single contact during a navigate gesture is just the remaining
            // finger lifting; do not snap back into drawing.
            PointerPhase::Navigate { last } => {
                self.phase = PointerPhase::Navigate { last };
                InputOutcome::Ignored
            }
        }
    }

    fn handle_multi(&mut self, logical: [f64; 2]) -> InputOutcome {
        let previous = std::mem::replace(&mut self.phase, PointerPhase::Navigate { last: logical });
        let cancels = matches!(
            previous,
            PointerPhase::Pending { .. } | PointerPhase::Dragging { .. }
        );
        if cancels {
            // Hard rule: multi-touch wins over draw. The tool is cancelled, not
            // committed, and the gesture becomes navigation.
            InputOutcome::ToolCancelled {
                reason: CancelReason::MultiTouch,
            }
        } else {
            let delta = match previous {
                PointerPhase::Navigate { last } => [logical[0] - last[0], logical[1] - last[1]],
                _ => [0.0, 0.0],
            };
            InputOutcome::Pan { delta }
        }
    }
}
pub(crate) fn finite2(p: [f64; 2]) -> bool {
    p[0].is_finite() && p[1].is_finite()
}
pub(crate) fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    (dx * dx + dy * dy).sqrt()
}
/// What Esc should do (audit U05 "先取消工具，再处理退出").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscapeAction {
    /// A tool/gesture was active: cancel it and stay.
    CancelTool,
    /// A text field / IME has focus: Esc dismisses that first, not the canvas.
    DismissTextFocus,
    /// Nothing to cancel: the host may now handle back/exit.
    Exit,
}
/// Decide what Esc (or Android back) means right now.
///
/// Priority: a focused text field / active IME consumes Esc first; otherwise an
/// active canvas tool is cancelled; only when nothing is active may the host
/// treat Esc as back/exit.
pub fn escape_action(policy: &InputPolicy, session: &SessionState) -> EscapeAction {
    if policy.shortcuts_suppressed() {
        return EscapeAction::DismissTextFocus;
    }
    if matches!(session.tool, ToolState::Idle) {
        EscapeAction::Exit
    } else {
        EscapeAction::CancelTool
    }
}
/// A keyboard event as the policy needs to see it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    /// Suppressed: a text field / IME owns the key.
    Suppressed,
    /// Esc with the canvas owning focus.
    Escape,
    /// An ordinary canvas shortcut (letter/accelerator).
    Shortcut,
}
/// Classify a key press. `is_escape` distinguishes Esc from ordinary shortcuts.
///
/// Composing input is never a shortcut: a pinyin preedit that happens to contain
/// "p" must not pan (audit U06).
pub fn classify_key(policy: &InputPolicy, is_escape: bool) -> KeyAction {
    if policy.shortcuts_suppressed() {
        KeyAction::Suppressed
    } else if is_escape {
        KeyAction::Escape
    } else {
        KeyAction::Shortcut
    }
}

// --- U07 view metrics -------------------------------------------------------
/// A canvas measured in *physical* pixels, its DPI scale and its origin.
///
/// The canvas rectangle is the region the CAD content actually occupies, in
/// logical pixels from the top-left of the host surface; it is usually not the
/// whole window (toolbars/insets take space, audit U07). `dpi_scale` is the
/// physical pixels per logical pixel (1.0 desktop, 2–3 mobile).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CanvasMetrics {
    /// Canvas origin in logical pixels from the surface top-left.
    pub origin_logical: [f64; 2],
    /// Canvas size in logical pixels (positive).
    pub size_logical: [f64; 2],
    /// Physical pixels per logical pixel (positive; 1.0 = standard DPI).
    pub dpi_scale: f64,
}
impl CanvasMetrics {
    pub fn new(origin_logical: [f64; 2], size_logical: [f64; 2], dpi_scale: f64) -> Self {
        CanvasMetrics {
            origin_logical,
            size_logical,
            dpi_scale,
        }
    }

    /// Whether the metrics describe a usable canvas.
    ///
    /// Degenerate metrics (zero/negative/non-finite size or a non-positive or
    /// non-finite DPI scale) are rejected explicitly rather than producing NaN
    /// world points (audit B17).
    pub fn is_valid(&self) -> bool {
        finite2(self.origin_logical)
            // The origin is measured from the native surface's top-left; a
            // negative origin would place the canvas outside the target.
            && self.origin_logical.iter().all(|v| *v >= 0.0)
            && finite2(self.size_logical)
            && self.size_logical[0] > 0.0
            && self.size_logical[1] > 0.0
            && self.dpi_scale.is_finite()
            && self.dpi_scale > 0.0
    }

    /// The canvas size in physical pixels.
    pub fn size_physical(&self) -> Option<[f64; 2]> {
        if !self.is_valid() {
            return None;
        }
        Some([
            self.size_logical[0] * self.dpi_scale,
            self.size_logical[1] * self.dpi_scale,
        ])
    }
}
/// The mapping canvas rectangle → logical → physical → world (audit U07).
///
/// `surface_logical` is a point in *surface* logical pixels (what a host
/// pointer gives). The mapping subtracts the canvas origin, so drawing and
/// picking agree no matter where the canvas sits (audit U07 "frame 用全窗口尺寸
/// 而 Image 只占工具栏之间区域").
#[derive(Debug)]
pub struct ViewMetrics<'a> {
    pub canvas: CanvasMetrics,
    /// The authoritative viewport: owns the camera, work plane and 2D mapping.
    pub viewport: &'a Viewport,
}
