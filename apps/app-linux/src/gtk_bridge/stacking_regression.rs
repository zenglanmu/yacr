//! DOM-on-top stacking **regression** diagnostics and parent-commit timing.
//!
//! DOM-on-top is the production arrangement, not a probe: the WebView chrome is
//! the GDK toplevel surface and the app-owned CAD `wl_subsurface` is always
//! placed below it. Nothing here decides the arrangement.
//!
//! Two jobs remain:
//! - [`establish`] reports what the compositor-facing arrangement actually is,
//!   for the opt-in regression fixture (`crate::stacking_regression::enabled()`):
//!   the Wayland child ownership/alpha facts, and on X11 the managed CAD
//!   top-level's root stacking relation to the owner frame (stacked immediately
//!   below). It can report `Unsupported`; it never asserts compositing success.
//! - [`child_created`] / [`note_present`] / [`note_parent_commit`] record the
//!   desync ordering across a surface generation rebuild: the stacking request is
//!   parent-relative double-buffered state, so it only takes effect on the next
//!   GTK-owned parent commit. Logging the first child commit (present) and the
//!   first parent commit after a (re)created child makes a lost `place_below`
//!   replay or an inverted first-frame order visible as a number.
//! - [`stacking_applied`] / [`stacking_wait_elapsed`] are the **presenter's**
//!   gate: a freshly created sub-surface sits *above* its parent until the
//!   parent commit consumes `place_below`, so a frame presented before that
//!   commit composites the CAD layer over the WebView and hides every DOM
//!   overlay inside the CAD rect. The presenter waits instead of presenting.
//!
//! **X11 is a native-below production path again:** the CAD surface is a
//! managed undecorated top-level window stacked below the transparent owner
//! frame (see `x11_surface.rs`), not a child sibling inside the GTK toplevel.

use std::cell::Cell;
use std::cell::RefCell;
use std::time::Duration;
use std::time::Instant;

use gtk::prelude::*;

thread_local! {
    static LAST: RefCell<Option<String>> = const { RefCell::new(None) };
    /// The surface generation whose first parent commit has not been observed yet.
    static PENDING: RefCell<Option<PendingCommit>> = const { RefCell::new(None) };
    /// `place_below` has actually been consumed by a GTK-owned parent commit for
    /// the current child generation. Sticky until the next `child_created`.
    static APPLIED: Cell<bool> = const { Cell::new(false) };
    /// When the current generation's stacking request started waiting.
    static PENDING_SINCE: Cell<Option<Instant>> = const { Cell::new(None) };
    /// Rate limit for the "present deferred" diagnostic (one line per second).
    static DEFERRAL_LOGGED: Cell<Option<Instant>> = const { Cell::new(None) };
    /// The bounded wait for this generation already expired once.
    static TIMEOUT_LOGGED: Cell<bool> = const { Cell::new(false) };
}

/// First-commit bookkeeping for one (re)created child surface.
struct PendingCommit {
    generation: u64,
    child_created: Instant,
    first_present: Option<Instant>,
}

fn report(message: String) {
    LAST.with(|last| {
        if last.borrow().as_ref() != Some(&message) {
            eprintln!("[dom-on-top] {message}");
            *last.borrow_mut() = Some(message);
        }
    });
}

/// Record that a child surface generation was (re)created and now waits for its
/// first parent commit (which is what applies `place_below` + the position).
///
/// Called for every generation, so a parent replacement cannot silently lose the
/// stacking replay.
pub(super) fn child_created(generation: u64) {
    APPLIED.with(|applied| applied.set(false));
    PENDING_SINCE.with(|since| since.set(Some(Instant::now())));
    DEFERRAL_LOGGED.with(|logged| logged.set(None));
    TIMEOUT_LOGGED.with(|logged| logged.set(false));
    PENDING.with(|pending| {
        *pending.borrow_mut() = Some(PendingCommit {
            generation,
            child_created: Instant::now(),
            first_present: None,
        })
    });
    eprintln!(
        "[dom-on-top] child generation={generation} place_below=parent replayed=true \
         desync=true parent_commit=pending"
    );
}

/// Whether `place_below` has been applied by a GTK-owned parent commit for the
/// current child generation.
///
/// Wayland places a freshly created sub-surface **above** its parent until the
/// request is consumed by the parent's next commit, so this is the gate the
/// presenter must check before it attaches a buffer: presenting earlier would
/// composite the CAD layer over the WebView (and hide every DOM overlay inside
/// the CAD rect).
pub(super) fn stacking_applied() -> bool {
    APPLIED.with(|applied| applied.get())
}

/// How long the current generation has been waiting for that parent commit.
pub(super) fn stacking_wait_elapsed() -> Option<Duration> {
    PENDING_SINCE.with(|since| since.get().map(|start| start.elapsed()))
}

/// Report a deferred present while the stacking request is still pending.
///
/// Rate limited to one line per second so a per-tick wait cannot flood the log;
/// the first deferral of a generation always prints.
pub(super) fn note_stacking_deferral() {
    let now = Instant::now();
    let should_log = DEFERRAL_LOGGED.with(|logged| {
        let previous = logged.get();
        if previous.is_some_and(|previous| now.duration_since(previous) < Duration::from_secs(1)) {
            return false;
        }
        logged.set(Some(now));
        true
    });
    if !should_log {
        return;
    }
    let elapsed_us = stacking_wait_elapsed()
        .map(|elapsed| elapsed.as_micros())
        .unwrap_or(0);
    eprintln!(
        "[dom-on-top] stacking-wait elapsed_us={elapsed_us} place_below=not-yet-applied \
         present=deferred until_parent_commit=1"
    );
}

/// Report that the bounded stacking wait expired and present resumes anyway.
///
/// Printed at most once per child generation: the wait is bounded only so a
/// host whose frame clock never ticks for this window cannot hide the drawing
/// forever, and every reader of the log must see that the ordering of that
/// generation was **not** verified by a parent commit.
pub(super) fn note_stacking_timeout() {
    if TIMEOUT_LOGGED.with(|logged| logged.replace(true)) {
        return;
    }
    eprintln!(
        "[dom-on-top] stacking-wait expired elapsed_us={} place_below=unverified \
         present=resumed composite=NOT_VERIFIED",
        stacking_wait_elapsed()
            .map(|elapsed| elapsed.as_micros())
            .unwrap_or(0)
    );
}

/// Record a successful child commit (the Vulkan present) while the first parent
/// commit is still pending: this is the desync order that matters.
pub(super) fn note_present() {
    let now = Instant::now();
    PENDING.with(|pending| {
        let mut pending = pending.borrow_mut();
        let Some(state) = pending.as_mut() else {
            return;
        };
        if state.first_present.is_some() {
            return;
        }
        state.first_present = Some(now);
        eprintln!(
            "[dom-on-top] desync timing generation={} first-present before-parent-commit \
             since_child_us={} parent_commit=NOT_YET",
            state.generation,
            now.duration_since(state.child_created).as_micros(),
        );
    });
}

/// Record the first GTK-owned parent commit after a child (re)creation.
///
/// This is the **trigger** assertion only: it proves GTK committed the parent
/// (so `place_below`/position were consumed) and records whether a child present
/// happened first. Whether the compositor honoured the order is not observable
/// here (`composite=NOT_VERIFIED`).
pub(super) fn note_parent_commit() {
    let Some(state) = PENDING.with(|pending| pending.borrow_mut().take()) else {
        return;
    };
    APPLIED.with(|applied| applied.set(true));
    PENDING_SINCE.with(|since| since.set(None));
    let now = Instant::now();
    eprintln!(
        "[dom-on-top] parent-commit generation={} since_child_us={} \
         first_present_before_parent_commit={} place_below=applied-on-parent-commit \
         desync=true composite=NOT_VERIFIED",
        state.generation,
        now.duration_since(state.child_created).as_micros(),
        state.first_present.is_some(),
    );
}

/// Report the current native/alpha arrangement for the regression fixture.
///
/// On Wayland this is the app-owned child surface under the GDK toplevel; the
/// GTK parent's alpha is cleared unconditionally by the owner's draw handler.
/// The X11 branch is unreachable in production (see the module docs).
pub(super) fn establish(widget: &gtk::Widget, parent: &gtk::Widget) {
    if crate::wayland_surface::is_wayland_display(&widget.display()) {
        if let Some(window) = widget.toplevel().and_then(|top| top.window()) {
            let visual = window.visual();
            report(format!(
                "wayland GTK-parent depth={} visual={:?} webview_has_window={} webview_native={} \
                 alpha_pixels=NOT_VERIFIED opaque_region_policy=clear-via-GTK-draw \
                 actual_protocol_region=NOT_OBSERVABLE composite=NOT_VERIFIED",
                visual.depth(),
                visual.visual_type(),
                widget.has_window(),
                widget.window().is_some_and(|window| window.has_native()),
            ));
        }
        return;
    }
    // X11 native-below is two top-level windows: the managed CAD window is
    // stacked immediately below the owner's root-level frame; the WebView is
    // the transparent GDK toplevel above it. This reports the observed native
    // relation only; whether the compositor blends the pixels stays NOT_VERIFIED.
    let Some(overlay) = parent.downcast_ref::<gtk::Overlay>() else {
        report("x11 Unsupported: WebView parent is not the intended GTK overlay".into());
        return;
    };
    let _ = overlay;
    let Some(web) = widget.window() else {
        report("x11 arrangement=pending WebView GdkWindow not realized".into());
        return;
    };
    let Ok(web_x) = web.clone().downcast::<gdkx11::X11Window>() else {
        report("x11 Unsupported: WebView GdkWindow is not X11".into());
        return;
    };
    let web_id = web_x.xid();
    let Some(live) = crate::gtk_bridge::x11_surface::live_arrangement() else {
        report(
            "x11 arrangement=pending CAD top-level not created yet composite=NOT_VERIFIED".into(),
        );
        return;
    };
    report(format!(
        "x11 arrangement={} web_xid={web_id:#x} cad_xid={:#x} owner_xid={:#x} cad_viewable={} cad_immediately_below_owner={} alpha_pixels=NOT_VERIFIED composite=NOT_VERIFIED",
        if live.immediately_below_owner {
            "established-native-top-level-below-dom"
        } else {
            "Unsupported-native-top-level-stacking-not-established"
        },
        live.cad_xid,
        live.owner_xid,
        live.viewable,
        live.immediately_below_owner,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn above(children: &[u64], web: u64, cad: u64) -> bool {
        matches!(
            (children.iter().position(|id| *id == web), children.iter().position(|id| *id == cad)),
            (Some(web), Some(cad)) if web > cad
        )
    }

    #[test]
    fn the_stacking_gate_closes_on_a_child_generation_and_opens_on_the_parent_commit() {
        child_created(3);
        assert!(
            !stacking_applied(),
            "a fresh child must not present before place_below is applied"
        );
        assert!(stacking_wait_elapsed().is_some());
        note_parent_commit();
        assert!(stacking_applied());
        assert!(stacking_wait_elapsed().is_none());
        // A replacement generation re-applies `place_below`, so the gate closes
        // again: a present in between would land on top of the DOM parent.
        child_created(4);
        assert!(!stacking_applied());
        note_parent_commit();
        // Repeated commits are no-ops and never close the gate again.
        note_parent_commit();
        assert!(stacking_applied());
    }

    #[test]
    fn x11_root_stacking_order_helper_compares_positions() {
        // Pure helper: higher index in XQueryTree's bottom-to-top child list is
        // above. This pins the comparison rule, not a compositing capability.
        assert!(above(&[10, 20], 20, 10));
        assert!(!above(&[10, 20], 10, 20));
        assert!(!above(&[10], 10, 10));
        assert!(!above(&[10], 20, 10));
    }

    #[test]
    fn wayland_child_is_always_placed_below_the_dom_parent() {
        // The shim contract, asserted at the source level so a reintroduced mode
        // switch fails loudly without a compositor run.
        let shim = include_str!("../../native/wayland_shim.c");
        assert!(shim.contains("wl_subsurface_place_below(subsurface, parent);"));
        assert!(
            !shim.contains("below_parent"),
            "there is no optional stacking mode any more"
        );
        assert!(shim.contains("wl_subsurface_set_desync(subsurface)"));
        assert!(shim.contains("yacr_wl_shim_set_empty_input(shim)"));
        assert!(shim.contains("if (child == parent)"));
        assert!(!shim.contains("wl_surface_commit(parent)"));
        assert!(!shim.contains("wl_surface_attach(parent"));
    }
}
