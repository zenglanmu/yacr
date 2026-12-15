# Linux X11/XWayland native-below evidence (2026-12-15)

Real same-UID GNOME/Mutter Wayland session with **XWayland on `DISPLAY=:0`**
(`GDK_BACKEND=x11`), primary monitor `eDP-1` 1920x1080, scale 1, NVIDIA
Quadro P620 (Vulkan adapter `Quadro P620`, `discrete_gpu`). This is X11/XWayland
inside Mutter, **not** a standalone Xorg server; see the boundary below.

Both captures come from the compositor's own same-UID Mutter ScreenCast stream
(`scripts/screencast-capture.py`) and are cropped to the Yacr client window. The
full-monitor frames are not committed (they contain unrelated desktop windows).

## Build / launch used

The desktop UI bundle was the existing `apps/desktop-ui/dist` from this tree;
it was **not rebuilt** in this round. The host binary was the debug
custom-protocol build:

```bash
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
```

Environment (woken screen saver, same UID):

```bash
export XDG_RUNTIME_DIR=/run/user/1000
export DISPLAY=:0 WAYLAND_DISPLAY=wayland-0
export XAUTHORITY=/run/user/1000/.mutter-Xwaylandauth.H1PG03
export DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus
```

Production run:

```bash
GDK_BACKEND=x11 YACR_PROBE_CAD_LOG=1 \
  ./target/debug/yacr --open fixtures/dwg/synthetic-four-lines.dwg --fonts-dir fonts
```

Stacking-regression fixture run (real `--open`, synthetic host input driver):

```bash
GDK_BACKEND=x11 YACR_PROBE_NO_MAXIMIZE=1 \
  YACR_PROBE_STACKING=1 YACR_PROBE_EVIDENCE=1 YACR_PROBE_CAD_LOG=1 \
  ./target/debug/yacr --open fixtures/dwg/synthetic-four-lines.dwg --fonts-dir fonts
```

Both runs were closed with a `WM_DELETE_WINDOW` client message and exited with
status 0 (no SIGTERM/SIGKILL during the captured runs).

## Artifacts

### `production/`

- `x11-native-production.png` — 1853x1011 client crop of the maximized window.
  DOM ribbon / tabs / ViewCube / command line / status bar are drawn by
  React/WebKit; the CAD workspace is the native wgpu Vulkan surface (four-line
  fixture) visible through the transparent DOM partition.
- `run-excerpt.log` — `display backend policy=X11`, bridge layout, managed X11
  CAD top-level, `bridge x11 presenter ready ... backend=vulkan adapter=Quadro
  P620`, presented frames and exit events.
- `x11-window-tree.txt` — `Yacr` owner frame/client plus `Yacr CAD` managed
  top-level geometry.
- `gpu-identity.txt` — `nvidia-smi` (Quadro P620, driver 580.196.07).

### `stacking/`

Opt-in DOM-on-top fixture (`apps/desktop-ui/src/stacking-regression/`) over the
same real drawing:

- `x11-stacking-initial.png` — dark DOM chrome top/bottom, translucent blue
  DOM panel, opaque yellow DOM button, transparent dashed comparison region over
  the native CAD lines.
- `x11-stacking-popup-open.png` — local DOM popup crossing the chrome/CAD edge
  above the native CAD surface.
- `x11-stacking-after-synthetic-input.png` — after `YACR_PROBE_EVIDENCE`
  synthetic pointer/wheel input was admitted (`input kind=... accepted=true`);
  the native marker moved. This is synthetic IPC input, not a physical mouse.
- `run-excerpt.log` — `[dom-on-top] x11 arrangement=established-native-top-level-below-dom
  ... cad_immediately_below_owner=true`, `bridge x11 presenter ready
  ... backend=vulkan adapter=Quadro P620`, accepted synthetic inputs, exit.
- `x11-window-tree.txt`, `gpu-identity.txt`.

## What this proves / does not prove

- Proves (bounded, real GPU): on X11/XWayland under this GNOME/Mutter session
  with `GDK_BACKEND=x11`, the host creates an app-owned managed undecorated
  top-level CAD window, presents the native wgpu/Vulkan frames on the Quadro
  P620, stacks it immediately below the transparent GTK/WebView toplevel, and
  composites React DOM (opaque chrome, semi-transparent panel, popup) above the
  native CAD pixels in the real compositor output.
- Does **not** prove standalone Xorg / other X11 WMs / other compositors, DPI
  scale != 1, multi-monitor, other GPUs/drivers, physical input, performance,
  pixel accuracy, or the browser `dom-canvas` carrier. Full workspace gates and
  the release `scripts/collect-evidence.sh` build were **NOT RUN** in this
  round; see `docs/validation-x11-native-below-2026-12-15.md`.
