# Validation: mechanical UI round 97 — DisplayManager Cameras page (lane `cameras`)

Branch: `solidworks/r97-cameras` (worktree
`/home/zenglanmu/sources/rust/yacr-worktrees/r97-cameras`, based on main
`8790f9fa4` with all round 96 work).

## Scope

The mechanical DisplayManager gains the official **Cameras** page between
Appearances and Scenes. The page lists the document's real saved named views
from `cad_status.views[]` (`tables/views.json`): view name, 2D/3D kind, drawing
space and the stored camera's read-only eye/target summary. It also offers
real Save Current View / Set Current / Delete actions and an explicit empty /
no-document state. It does not create or edit a camera object.

Tab order is now `appearance, cameras, scenes, shadows, fog`;
`DISPLAY_MANAGER_DEFAULT_TAB` remains `appearance`. The page selection store
(`yacr.mechanical.displayPage`, version 1) is unchanged, and its hydration
validates against `DISPLAY_MANAGER_TABS` (so `cameras` is legal and any unknown
tab still falls back to `appearance`). No new storage key is introduced.

## Data source and reuse

- Rows come only from `shell.status?.views` (`CadViewStatus[]`), the host's
  projected saved named views. No rows are synthesized when the host reports
  none or when no document is open.
- Command grammar and local validation reuse
  `apps/desktop-ui/src/cad/named-views.ts`:
  - `namedViewNameErrorKey` for the save input (`named_views.error.*` keys);
  - `namedViewSpaceKey` for model/paper/block space labels;
  - `namedViewPointText` for the read-only eye/target camera summary;
  - `namedViewSuccessKey` for saved/restored/deleted notices.
- Save / restore / delete are submitted through the shipped
  `useNamedViewActionController()` from
  `apps/desktop-ui/src/cad/use-named-view-actions.ts`, which sends
  `VIEW SAVE "<name>"`, `VIEW RESTORE "<name>"` and `VIEW DELETE "<name>"` via
  the existing command funnel and decides success only from a fresh host
  status / command answer. Failure text shows the host's own words in
  `named_views.error.failed` with `role="alert"`; success shows
  `named_views.notice.*` with `role="status"`.
- Delete uses the existing inline confirmation copy
  `named_views.delete_confirm` with Delete / Cancel buttons; the row action is
  not a placeholder. All actions and the save form are disabled while the
  controller is busy or no document is open.
- The save input clears only after the controller reports a successful save;
  a failed save keeps the typed name.
- Camera metadata is display-only (eye/target, projection kind); no camera
  coordinates are editable and no camera entity is added.

## Files changed

UI source:

- `apps/desktop-ui/src/domains/mechanical/display-manager.ts` — `cameras` tab
  type and strip order.
- `apps/desktop-ui/src/domains/mechanical/display-manager-store.ts` — comments
  updated; hydration already derives from `DISPLAY_MANAGER_TABS`.
- `apps/desktop-ui/src/domains/mechanical/MechanicalDisplayManager.tsx` —
  renders `<DisplayCamerasBody />` for `tab === 'cameras'`.
- `apps/desktop-ui/src/domains/mechanical/DisplayCamerasBody.tsx` — new page.
- `apps/desktop-ui/src/domains/mechanical/mechanical-display.css` — mechanical
  domain-scoped Cameras page styles using existing theme tokens.

i18n (`crates/cad-ui-core/i18n/{zh-CN,en}.json`, key sets identical):

| Key | zh-CN | en |
|---|---|---|
| `mechanical.manager.cameras` | 相机 | Cameras |
| `mechanical.cameras.list_label` | 已保存的相机 | Saved cameras |
| `mechanical.cameras.empty` | 本文档没有已保存的相机。 | This document has no saved cameras. |
| `mechanical.cameras.name_label` | 视图名称 | View name |
| `mechanical.cameras.name_placeholder` | 输入新视图名称 | Enter a new view name |
| `mechanical.cameras.save` | 保存当前视图 | Save Current View |
| `mechanical.cameras.camera_summary` | 视点 {eye}，目标 {target} | Eye {eye}, target {target} |
| `mechanical.cameras.no_camera` | 无相机数据 | No camera data |

Tests:

- `apps/desktop-ui/test/mechanical-display-cameras.test.ts` (new) — exact
  quoted command strings (including names with spaces), name validation
  (empty / control / double quote), tab wiring, source reuse of the named-view
  controller/helpers, no new IPC/storage/command token, host failure verbatim
  display, busy/no-document/empty states, bilingual key parity and CSS scope.
- `apps/desktop-ui/test/mechanical-display-manager.test.ts` — five-tab order,
  keyboard model (Home/End/Left/Right with Cameras), Cameras body render/source
  assertions, new label keys and CSS tokens, file-size list.
- `apps/desktop-ui/test/mechanical-manager-drag.test.ts` — exact
  `mechanical.manager.*` key list now includes `mechanical.manager.cameras`.

## Explicit boundaries

- No Rust code, command-catalog token, IPC channel, storage key or `.ymodel`
  format change. Only the existing `VIEW` command and `displayPage` preference
  are used.
- No camera object creation/editing, lens/fov editing, thumbnails, viewport
  association or camera animation. The page only manages saved named views.
- Older hosts that omit a view's `camera` show the explicit `no_camera` label
  instead of inventing coordinates. A document with no saved views shows
  `mechanical.cameras.empty`; no document shows `named_views.no_document`.
- Visual appearance, real host command round-trips, the real named-view list
  and camera projection read-back are **NOT VERIFIED** in this lane.

## Main-controller verification (all NOT RUN in this lane)

This lane edited source/tests/docs only and ran no build, type-check, test or
screenshot command. Suggested commands for the parent controller:

```text
(cd apps/desktop-ui && node --test test/mechanical-display-cameras.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-display-manager.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-manager-drag.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-scene-manager-action.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

All of the above are **NOT RUN** by this lane.
