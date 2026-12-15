#![allow(unused_imports, unused_macros)]
use super::*;

/// Production top-level alpha policy for DOM-on-top (no probe gate).
///
/// The GDK toplevel **is** the WebView surface, and it is opaque by default.
/// Since the native CAD child is always placed *below* it, an opaque parent would
/// hide the CAD rendering completely. GTK owns this drawable and every commit, so
/// the clear happens inside GTK's own draw cycle — never by attaching or
/// submitting a Vulkan buffer to the borrowed parent `wl_surface` — and the
/// opaque region is dropped on the same pass.
///
/// The same handler records the first GTK-owned parent commit after a child
/// (re)creation: `place_below` + the position are parent-relative double-buffered
/// state and only take effect on that commit. X11 also needs a transparent ARGB
/// toplevel so the compositor blends the managed CAD top-level below it; the
/// handler runs unconditionally on both backends.
pub(crate) fn install_parent_alpha_clear(top: &gtk::ApplicationWindow) {
    top.connect_draw(|widget, context| {
        super::super::stacking_regression::note_parent_commit();
        if let Some(window) = widget.window() {
            window.set_opaque_region(None);
        }
        context.save().ok();
        context.set_operator(gdk::cairo::Operator::Source);
        context.set_source_rgba(0.0, 0.0, 0.0, 0.0);
        context.paint().ok();
        context.restore().ok();
        gtk::glib::Propagation::Proceed
    });
    eprintln!(
        "[dom-on-top] parent GTK clear=transparent opaque_region=none-on-draw app_paintable={} rgba_visual_available={} composite=NOT_VERIFIED",
        top.is_app_paintable(),
        gtk::prelude::WidgetExt::screen(top).is_some_and(|screen| screen.rgba_visual().is_some()),
    );
}
