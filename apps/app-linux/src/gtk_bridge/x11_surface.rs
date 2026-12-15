//! App-owned X11 native CAD window placed directly below the transparent GTK
//! WebView toplevel.
//!
//! **Why a separate top-level window:** on X11, sibling child windows inside the
//! same GDK toplevel cannot alpha-composite with each other. A transparent
//! WebView child overwrites the CAD child's pixels in the parent drawable
//! (alpha is ignored between siblings), so the compositor receives an empty
//! hole and shows whatever is behind the app. Two **top-level** windows are
//! blended by the compositor: the CAD window is opaque and stacked immediately
//! below the GTK client/frame window; the GTK window is ARGB (transparent clear)
//! and its opaque DOM chrome covers the CAD where needed while transparent pixels
//! reveal the CAD window below.
//!
//! The window is **managed but undecorated**: an override-redirect window is
//! composited by Mutter above managed windows regardless of X11 root stacking
//! (observed 2026-12-15), so the CAD window uses normal WM management with
//! Motif no-decoration hints, skip-taskbar/pager states and `WM_HINTS.input =
//! False`. Its root-level window is re-stacked immediately below the owner's
//! root-level ancestor every sync; geometry follows the drawing area's root
//! origin and the accepted physical CAD size. It is unmapped when the owner is
//! minimized/not viewable.
//!
//! All methods are main-thread only; the type is `!Send`/`!Sync`.

#![allow(unused_imports, unused_macros)]
use std::cell::{Cell, RefCell};
use std::ffi::c_int;
use std::marker::PhantomData;
use std::rc::Rc;

use x11::xlib;

thread_local! {
    /// Live X11 CAD surface for the owner (main thread only). Used by the GTK
    /// map/unmap hooks so minimizing/unmapping the owner hides the independent
    /// override-redirect window immediately, even while the tick loop pauses.
    static LIVE_SURFACE: RefCell<Option<Rc<X11Surface>>> = const { RefCell::new(None) };
}

/// Register the live main-thread surface for GTK map/unmap hooks.
pub(crate) fn register(surface: Rc<X11Surface>) {
    let _ = LIVE_SURFACE.try_with(|slot| *slot.borrow_mut() = Some(surface));
}

/// Drop the main-thread registration if it still points at `surface`.
pub(crate) fn unregister(surface: &Rc<X11Surface>) {
    let _ = LIVE_SURFACE.try_with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot
            .as_ref()
            .is_some_and(|live| std::ptr::eq(Rc::as_ptr(live), Rc::as_ptr(surface)))
        {
            *slot = None;
        }
    });
}

/// Hide the live CAD window (owner GTK window unmapped/minimized).
pub(crate) fn hide_live() {
    let _ = LIVE_SURFACE.try_with(|slot| {
        if let Some(surface) = slot.borrow().as_ref() {
            surface.hide();
        }
    });
}

/// Snapshot of the live X11 CAD window's stacking relation, for the opt-in
/// regression fixture's diagnostics (not a compositing proof).
pub(crate) struct LiveArrangement {
    pub cad_xid: xlib::Window,
    pub owner_xid: xlib::Window,
    pub viewable: bool,
    pub immediately_below_owner: bool,
}

/// Inspect the live X11 CAD surface's current root stacking order.
pub(crate) fn live_arrangement() -> Option<LiveArrangement> {
    LIVE_SURFACE
        .try_with(|slot| {
            let surface = slot.borrow().clone()?;
            let mut attrs: xlib::XWindowAttributes = unsafe { std::mem::zeroed() };
            // SAFETY: live display and XID owned by the live surface.
            let viewable = unsafe {
                xlib::XGetWindowAttributes(surface.display, surface.xid, &mut attrs) != 0
                    && attrs.map_state == xlib::IsViewable
            };
            let sibling = root_ancestor(surface.display, surface.owner_xid, surface.root);
            let cad_root =
                root_ancestor(surface.display, surface.xid, surface.root).unwrap_or(surface.xid);
            // SAFETY: live Xlib display and root window; query_children copies/frees.
            let children = query_children(surface.display, surface.root)?;
            let cad_pos = children.iter().position(|id| *id == cad_root);
            let owner_pos =
                sibling.and_then(|sibling| children.iter().position(|id| *id == sibling));
            let immediately_below_owner =
                matches!((cad_pos, owner_pos), (Some(cad), Some(owner)) if cad + 1 == owner);
            Some(LiveArrangement {
                cad_xid: surface.xid,
                owner_xid: surface.owner_xid,
                viewable,
                immediately_below_owner,
            })
        })
        .ok()
        .flatten()
}

/// The app-owned top-level X11 CAD window.
pub(crate) struct X11Surface {
    display: *mut xlib::Display,
    screen: c_int,
    root: xlib::Window,
    xid: xlib::Window,
    owner_xid: xlib::Window,
    mapped: Cell<bool>,
    last_geometry: Cell<Option<(c_int, c_int, u32, u32)>>,
    _not_send_sync: PhantomData<Rc<()>>,
}

impl X11Surface {
    /// Create the override-redirect CAD top-level window (initially unmapped).
    ///
    /// `display` is the GDK-owned Xlib display pointer; the surface never owns
    /// or closes it. `owner_xid` is the GTK client window the CAD window must
    /// sit beneath.
    pub(crate) fn new(
        display: *mut xlib::Display,
        screen: c_int,
        owner_xid: xlib::Window,
    ) -> Result<Self, String> {
        if display.is_null() {
            return Err("Xlib Display is null".into());
        }
        if owner_xid == 0 {
            return Err("owner X11 window id is zero".into());
        }
        // SAFETY: `display` is a live GDK-owned Xlib display on this thread.
        let (root, visual, depth) = unsafe {
            (
                xlib::XDefaultRootWindow(display),
                xlib::XDefaultVisual(display, screen),
                xlib::XDefaultDepth(display, screen),
            )
        };
        if root == 0 || visual.is_null() || depth <= 0 {
            return Err(format!(
                "invalid X11 default screen {screen} (root={root:#x} depth={depth})"
            ));
        }
        let mut attrs: xlib::XSetWindowAttributes = unsafe { std::mem::zeroed() };
        attrs.background_pixel = 0;
        // Managed (not override-redirect): Mutter composites override-redirect
        // windows above managed windows, regardless of X11 root stack order. A
        // managed, undecorated window can be kept below the app's window.
        attrs.override_redirect = xlib::False;
        let mask = xlib::CWBackPixel;
        // SAFETY: valid display/root/visual/attributes; the window is 1x1 until
        // the first layout sync sizes and maps it.
        let xid = unsafe {
            xlib::XCreateWindow(
                display,
                root,
                0,
                0,
                1,
                1,
                0,
                depth,
                xlib::InputOutput as u32,
                visual,
                mask,
                &mut attrs,
            )
        };
        if xid == 0 {
            return Err("XCreateWindow returned 0 for the CAD surface".into());
        }
        // SAFETY: set WM properties on the freshly created, unmapped window.
        unsafe {
            apply_window_hints(display, xid);
            xlib::XFlush(display);
        }
        Ok(Self {
            display,
            screen,
            root,
            xid,
            owner_xid,
            mapped: Cell::new(false),
            last_geometry: Cell::new(None),
            _not_send_sync: PhantomData,
        })
    }

    pub(crate) fn xid(&self) -> xlib::Window {
        self.xid
    }

    pub(crate) fn screen(&self) -> c_int {
        self.screen
    }

    pub(crate) fn display_ptr(&self) -> *mut xlib::Display {
        self.display
    }

    /// Whether the X server currently reports the CAD window viewable (mapped
    /// and managed by the window manager).
    pub(crate) fn is_viewable(&self) -> bool {
        let mut attrs: xlib::XWindowAttributes = unsafe { std::mem::zeroed() };
        // SAFETY: live display + valid XID owned by this surface.
        let ok = unsafe { xlib::XGetWindowAttributes(self.display, self.xid, &mut attrs) };
        ok != 0 && attrs.map_state == xlib::IsViewable
    }

    /// Hide (unmap) the CAD window.
    pub(crate) fn hide(&self) {
        if self.mapped.replace(false) {
            // SAFETY: live display + valid XID owned by this surface.
            unsafe {
                xlib::XUnmapWindow(self.display, self.xid);
                xlib::XFlush(self.display);
            }
            self.last_geometry.set(None);
        }
    }

    /// Position/size the CAD window at the owner-relative drawing-area origin
    /// (logical px, `scale` device px per logical px) and stack it immediately
    /// below the owner's root-level window.
    pub(crate) fn sync(
        &self,
        area_origin: Option<(i32, i32)>,
        scale: i32,
        physical_size: Option<(u32, u32)>,
        owner_viewable: bool,
    ) {
        let Some((area_x, area_y)) = area_origin else {
            self.hide();
            return;
        };
        let Some((width, height)) = physical_size else {
            self.hide();
            return;
        };
        if width == 0 || height == 0 || !owner_viewable {
            self.hide();
            return;
        }
        let Some((owner_x, owner_y)) = translate_origin(self.display, self.owner_xid, self.root)
        else {
            self.hide();
            return;
        };
        let scale = scale.max(1);
        let x = owner_x + area_x.saturating_mul(scale);
        let y = owner_y + area_y.saturating_mul(scale);
        let w = c_int::try_from(width).unwrap_or(c_int::MAX);
        let h = c_int::try_from(height).unwrap_or(c_int::MAX);
        if w <= 0 || h <= 0 {
            self.hide();
            return;
        }
        // SAFETY: live display and valid XID owned by this surface.
        unsafe {
            if !self.mapped.get() {
                xlib::XMapWindow(self.display, self.xid);
                self.mapped.set(true);
            }
            let geometry = (x, y, w as u32, h as u32);
            if self.last_geometry.get() != Some(geometry) {
                xlib::XMoveResizeWindow(self.display, self.xid, x, y, w as u32, h as u32);
                self.last_geometry.set(Some(geometry));
            }
            self.restack_below_owner();
            xlib::XFlush(self.display);
        }
    }

    /// Put the CAD window immediately below the owner's root-level ancestor.
    ///
    /// Must be called with the Xlib display lock held by this thread (all
    /// callers here are the single GTK main thread).
    unsafe fn restack_below_owner(&self) {
        let Some(sibling) = root_ancestor(self.display, self.owner_xid, self.root) else {
            return;
        };
        let cad_root = root_ancestor(self.display, self.xid, self.root).unwrap_or(self.xid);
        if cad_root == sibling {
            return;
        }
        let Some(children) = query_children(self.display, self.root) else {
            return;
        };
        let cad_pos = children.iter().position(|id| *id == cad_root);
        let owner_pos = children.iter().position(|id| *id == sibling);
        if let (Some(cad), Some(owner)) = (cad_pos, owner_pos) {
            if cad + 1 == owner {
                return;
            }
        }
        if cad_pos.is_none() || owner_pos.is_none() {
            return;
        }
        let mut changes: xlib::XWindowChanges = std::mem::zeroed();
        changes.sibling = sibling;
        changes.stack_mode = xlib::Below;
        xlib::XConfigureWindow(
            self.display,
            cad_root,
            (xlib::CWSibling | xlib::CWStackMode) as _,
            &mut changes,
        );
    }
}

impl Drop for X11Surface {
    fn drop(&mut self) {
        if self.display.is_null() || self.xid == 0 {
            return;
        }
        // SAFETY: the XID was created by this surface and is not used after
        // destruction; the display is still alive because GDK owns it.
        unsafe {
            xlib::XDestroyWindow(self.display, self.xid);
            xlib::XFlush(self.display);
        }
    }
}

/// Undecorated, non-focusable, skip-taskbar/pager managed window kept in the
/// below layer so the transparent app window composites over it.
///
/// SAFETY: `display` is live and `xid` is a valid unmapped InputOutput window.
unsafe fn apply_window_hints(display: *mut xlib::Display, xid: xlib::Window) {
    use std::ffi::CString;
    let atom = |name: &str| {
        let name = CString::new(name).expect("atom name has no NUL");
        xlib::XInternAtom(display, name.as_ptr(), xlib::False)
    };
    let set_atoms = |property: &str, values: &[xlib::Atom]| {
        let prop = atom(property);
        xlib::XChangeProperty(
            display,
            xid,
            prop,
            xlib::XA_ATOM,
            32,
            xlib::PropModeReplace,
            values.as_ptr().cast::<u8>(),
            values.len() as c_int,
        );
    };
    let window_type = [atom("_NET_WM_WINDOW_TYPE_NORMAL")];
    set_atoms("_NET_WM_WINDOW_TYPE", &window_type);
    let state = [
        atom("_NET_WM_STATE_SKIP_TASKBAR"),
        atom("_NET_WM_STATE_SKIP_PAGER"),
    ];
    set_atoms("_NET_WM_STATE", &state);

    // Motif hints: no window-manager decorations.
    let motif_prop = atom("_MOTIF_WM_HINTS");
    let motif_type = atom("_MOTIF_WM_HINTS");
    let motif_hints: [std::os::raw::c_ulong; 5] = [2, 0, 0, 0, 0];
    xlib::XChangeProperty(
        display,
        xid,
        motif_prop,
        motif_type,
        32,
        xlib::PropModeReplace,
        motif_hints.as_ptr().cast::<u8>(),
        motif_hints.len() as c_int,
    );

    // Never take keyboard focus.
    let mut wm_hints: xlib::XWMHints = std::mem::zeroed();
    wm_hints.flags = xlib::InputHint;
    wm_hints.input = xlib::False;
    xlib::XSetWMHints(display, xid, &mut wm_hints);
    let name = CString::new("Yacr CAD").expect("name has no NUL");
    xlib::XStoreName(display, xid, name.as_ptr());
}

/// Translate a window's (0,0) into root coordinates.
fn translate_origin(
    display: *mut xlib::Display,
    window: xlib::Window,
    root: xlib::Window,
) -> Option<(i32, i32)> {
    let mut x = 0;
    let mut y = 0;
    let mut child = 0;
    // SAFETY: live display; Xlib fills the output slots.
    let ok = unsafe {
        xlib::XTranslateCoordinates(display, window, root, 0, 0, &mut x, &mut y, &mut child)
    };
    if ok == 0 {
        None
    } else {
        Some((x, y))
    }
}

/// Climb from `window` to the direct child of `root` (the WM frame or the
/// client window itself).
fn root_ancestor(
    display: *mut xlib::Display,
    window: xlib::Window,
    root: xlib::Window,
) -> Option<xlib::Window> {
    let mut current = window;
    for _ in 0..32 {
        let (_, parent, _) = query_tree(display, current)?;
        if parent == 0 || parent == root {
            return Some(current);
        }
        current = parent;
    }
    None
}

fn query_children(display: *mut xlib::Display, window: xlib::Window) -> Option<Vec<xlib::Window>> {
    let (_, _, children) = query_tree(display, window)?;
    Some(children)
}

/// `XQueryTree` returning `(root, parent, children)` with the Xlib allocation
/// copied and freed.
fn query_tree(
    display: *mut xlib::Display,
    window: xlib::Window,
) -> Option<(xlib::Window, xlib::Window, Vec<xlib::Window>)> {
    let mut root = 0;
    let mut parent = 0;
    let mut count = 0;
    let mut children = std::ptr::null_mut();
    // SAFETY: live display; Xlib initializes the output slots.
    let ok = unsafe {
        xlib::XQueryTree(
            display,
            window,
            &mut root,
            &mut parent,
            &mut children,
            &mut count,
        )
    };
    let result = if ok == 0 {
        None
    } else if children.is_null() {
        Some((root, parent, Vec::new()))
    } else {
        // SAFETY: count entries were returned and copied before XFree.
        Some((
            root,
            parent,
            unsafe { std::slice::from_raw_parts(children, count as usize) }.to_vec(),
        ))
    };
    if !children.is_null() {
        // SAFETY: allocation from XQueryTree.
        unsafe {
            xlib::XFree(children.cast());
        }
    }
    result
}
