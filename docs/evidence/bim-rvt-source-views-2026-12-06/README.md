# Evidence — RVT source views/sheets in the BIM project browser (2026-12-06)

Real Linux GNOME/Mutter **Wayland** run with the release host; the app log reports
`vulkan adapter=Quadro P620 device_type=discrete_gpu` (real GPU, not software).

Document: `fixtures/unpublic/rmeadvancedsampleproject.rvt` (local, untracked).
Input: AT-SPI accessibility actions (open a section, press a source row), not synthetic DOM
events and not a fake marker.

| Frame | Fact |
|---|---|
| `01-rvt-source-views.png` | RVT opened in the BIM domain; the project browser reports **167 views**: model space + **9 imported named views** (`RVT · 3D Duct & Equipment`, `RVT · 3D Plumbing`, `RVT · Room 53 3D Fire Protection`, `RVT · WSHP 2-3 System View`, `RVT · Plumbing Isometric - Domestic …`, `RVT · Plumbing Isometric - Sanitary W…`, `RVT · Typical Make Up Air Isometric D…`, `RVT · Toilet Room`, `RVT · {3D}`) + **157 source views** (`North - Mech`, `East - Mech`, `West - Mech`, `Architectural Plan`, …). |
| `02-rvt-source-sheets.png` | Collapsing Views reveals **8 imported source sheets**: `E601 · Panel Schedules`, `E301 · North Level 1 - Lighting Plan`, `M601 · Duct Sections`, `M701 · Mechanical Schedules`, `E201 · Unnamed`, `M100 · MECHANICAL LEGEND`, `E101` / `E102 · Electrical Power Riser Diagram`, each meta-tagged `源图纸` and carrying its viewport children. |
| `03-rvt-source-restore.png` | Pressing the source row `3D Duct & Equipment` (meta `源三维视图 · 带相机`) applied its named view: the 3D camera moved from the exterior overview to the saved interior duct view. The source row's `restore` link is real and dispatches the ordinary `VIEW RESTORE`; no local camera mirror is involved. |

Boundaries: these are layout/run frames, not pixel/golden acceptance. Source rows are metadata.
A 3D source view with a readable camera **and target** becomes a named view with a documented 45°
FOV default and a fitted plan fallback; rows without a target are informational. The 22 placed
viewports are children; internal viewports (161 records total) are deliberately skipped.
Windows/macOS/Android/Web runtime is **NOT VERIFIED**.
