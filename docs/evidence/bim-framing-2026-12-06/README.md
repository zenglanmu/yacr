# Evidence — BIM framing + component schedule (2026-12-06)

Frames from a real Linux GNOME/Mutter **Wayland** session on a
**Vulkan `Quadro P620` (`device_type=discrete_gpu`)** presenter. Same-UID
Mutter ScreenCast; no X11 read-back, no headless browser, no software renderer.

Input note: this session's `ydotool` pointer button/keyboard events were not
accepted by the WebView (pointer motion reached it; buttons/keys did not). The
UI was driven through the **AT-SPI accessibility action** interface instead
(`doAction` on the real push buttons/page tabs/row select buttons). That is a
real GUI activation path, not a synthetic DOM event and not a fake marker; the
frames show the real rendered result. The app was started with `--open` on real
fixtures.

| Frame | Fact |
|---|---|
| `01-ifc-bim-open.png` | `fixtures/ifc/synthetic-wall-semantics.ifc` opened; the domain is BIM (Revit-style ribbon + left Properties/Project Browser + schedule tray) and two walls are shaded by the real GPU presenter. |
| `02-schedule-walls.png` | Live component schedule: 2 components; `IfcWall` category count 2; `Wall A` (Level 0) and `Wall B` (Level 1) rows with the per-row select control. |
| `03-structure-ribbon.png` | Structure tab with the live `梁` / `支撑` / `柱` rows (the truss row remains explicitly pending). |
| `04-schedule-select-wall.png` | Pressing a schedule row's `选择` selected that component: `Wall A` is highlighted in the 3D view and Properties reports `1 个图元`, type `IfcTessellatedMesh`. |
| `05-beam-created.png` | A one-line DXF, `SELECTALL`, BIM domain, Structure → `梁`: the beam body is created from the selected LINE (thick solid over the line) while the line stays selected. |
| `06-schedule-beam.png` | The same document's live schedule now reports 1 component: category `beam`, name `Beam 1`, with the pager `第 1-1 个，共 1 个`. |

Boundaries: frames are **layout/run evidence**, not golden-image or pixel
acceptance. `BRACE`/`COLUMN` GUI clicks were not completed in this session (the
six `cad-app::drawing::framing` contracts cover their geometry/refusal paths);
no Windows/macOS/Android/Web runtime evidence exists.
