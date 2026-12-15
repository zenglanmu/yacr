# Linux X11 native-below validation (2026-12-15)

## Scope and environment

- Host: same real GNOME/Mutter Wayland session, XWayland on `DISPLAY=:0`,
  `GDK_BACKEND=x11`, primary `eDP-1` 1920x1080, `scale=1`, NVIDIA Quadro P620
  (`Vulkan` adapter `Quadro P620`, `discrete_gpu`, driver 580.196.07 per
  `nvidia-smi`).
- Binary: debug custom-protocol build
  `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked`;
  it embeds the existing `apps/desktop-ui/dist` (frontend was **not rebuilt**
  this round).
- Both real runs used `--open fixtures/dwg/synthetic-four-lines.dwg
  --fonts-dir fonts`; captured with the same-UID Mutter ScreenCast helper
  (`scripts/screencast-capture.py`) and cropped to the Yacr client window.
  The processes were closed with `WM_DELETE_WINDOW` and exited 0.

## Design researched / implemented

The earlier X11 failure had two separate causes, both confirmed on this host
during this round:

1. **Sibling child windows cannot alpha-composite on X11.** A transparent
   WebKit child window over a CAD child sibling overwrites the CAD pixels in
   the parent drawable (alpha is ignored between child windows); the compositor
   sees a hole and shows whatever is behind the app. Two **top-level** windows
   are blended by the compositor instead.
2. **Mutter composites override-redirect X11 windows above managed windows**
   regardless of X11 root stacking order (observed by moving an
   override-redirect CAD window over the owner: it covered the DOM chrome even
   though `XQueryTree` listed it below). In addition, a managed CAD window with
   `_NET_WM_STATE_BELOW` is below *all* normal windows, so another normal window
   behind Yacr shows through the transparent CAD region (observed with OpenCode
   behind Yacr, which made the CAD area black).

Implemented X11 carrier (`apps/app-linux/src/gtk_bridge/x11_surface.rs` +
`owner/x11_native.rs`):

- `ResolvedBackend::X11` selects `SurfaceMode::NativeBelow` (same React tree and
  single input funnel as Wayland); exit code 4 remains historical, and the
  `dom-canvas` carrier remains the browser path in `app-web`.
- The CAD surface is an app-owned **managed, undecorated top-level X11 window**
  (`_MOTIF_WM_HINTS` decorations=0, `_NET_WM_STATE_SKIP_TASKBAR`/`SKIP_PAGER`,
  `WM_HINTS.input=False`), sized/positioned from the accepted DOM CAD rect and
  re-stacked immediately below the owner's root-level ancestor on every sync.
  It is unmapped/hidden when minimized or not viewable; the drawing area in the
  GTK overlay is a pure non-native layout rectangle on both backends.
- The WebKit child window is depth-32 ARGB; on X11 a `connect_draw` hook clears
  it with cairo `Operator::Source` before WebKit paints. Without that clear, a
  semi-transparent DOM panel accumulated alpha on every repaint (measured via
  `XGetImage`: premultiplied `(16,51,70,140)` -> `(26,84,116,232)` at first
  paint -> `(29,92,126,253)`/`(29,92,127,255)` when the popup repainted the
  window, i.e. an `rgba(...,.55)` panel became opaque). With the clear, the same
  probe stays `(16,51,70,140)` across t+1/4/10/12 and transparent pixels remain
  `(0,0,0,0)`.

## Evidence (committed, real GPU screenshot)

Directory: `docs/evidence/linux-x11-native-2026-12-15/`.

### Production (`production/`)

- Log: `bridge x11 surface: cad_xid=... owner_xid=... override_redirect=false
  managed=true undecorated=true placement=top-level-below-owner`,
  `bridge x11 presenter ready generation=1 backend=vulkan adapter=Quadro P620
  device_type=discrete_gpu present_mode=Immediate`, presented frames of
  `synthetic-four-lines.dwg`.
- Window tree: `Yacr` frame/client plus managed `Yacr CAD` top-level at the CAD
  rect; screenshot `x11-native-production.png` visually inspected: desktop
  ribbon/tabs, ViewCube, command line and status bar (DOM) over the native CAD
  four-line drawing on white canvas; no blank/fallback frame.

### Stacking fixture (`stacking/`)

- Log:
  `[dom-on-top] x11 arrangement=established-native-top-level-below-dom
  web_xid=0xc00020 cad_xid=0xc00032 owner_xid=0xc00003 cad_viewable=true
  cad_immediately_below_owner=true alpha_pixels=NOT_VERIFIED
  composite=NOT_VERIFIED` and the same Vulkan/P620 presenter line.
- Frames `x11-stacking-initial.png`, `x11-stacking-popup-open.png`,
  `x11-stacking-after-synthetic-input.png` visually inspected:
  - native CAD lines are visible in the transparent workspace;
  - the opaque yellow DOM button covers native CAD;
  - the translucent blue DOM panel lets the native CAD background/line through
    (with the alpha bug fixed, its pixel is premultiplied alpha 140 and
    composites to the expected light blue);
  - the local DOM popup crosses the chrome/CAD edge and covers native CAD;
  - the synthetic input driver's pointer/wheel events are admitted
    (`input kind=... accepted=true`) and the native marker moves between frames.
  These are synthetic DOM/IPC inputs, not physical mouse/keyboard.

## Checks run this round

- `cargo test -p app-linux --lib --locked` — **220 passed, 0 failed**.
- `cargo check -p app-linux --all-targets --locked` — rc 0.
- `cargo clippy -p app-linux --all-targets --locked -- -D warnings` — rc 0.
- `python3 scripts/test-collect-evidence.py` — **31 tests OK**.
- `cargo fmt -p app-linux -- --check` — rc 0.
- `python3 scripts/check-file-size.py` — OK (limit 1000 lines, 5502 files).
- **NOT RUN**: full workspace test/gates, release build,
  `scripts/collect-evidence.sh` end-to-end (its x11 descriptions/tests were
  updated to `native-below`, and `--backend x11 --dry-run` is covered by the
  script contract test), standalone Xorg session, other WMs/compositors,
  Windows/macOS/Android/Web runtime, real physical input, performance.

## Boundary

- This is **X11/XWayland inside GNOME/Mutter**, not an independent Xorg server.
  Other X11 WMs/compositors and a real Xorg session are **NOT VERIFIED**.
- One GPU/driver (Quadro P620), one scale (`scale=1`), one synthetic fixture,
  one session. No DPI/fractional scale, multi-monitor, performance or
  pixel-accuracy claim.
- The screen capture is the compositor's full-monitor frame cropped to the Yacr
  client window; unrelated desktop windows were present in the full frame and
  are not committed.
- The prior `docs/validation-gui-x11-2026-11-28.md` `dom-canvas` WebGL2 refusal
  remains history for the 2026-10-24..2026-12-15 X11 carrier; it is superseded
  by this validation and ADR-0120.
