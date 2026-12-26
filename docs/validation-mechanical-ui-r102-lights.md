# Validation: mechanical UI round 102 — DisplayManager Lights page (lane `lights`)

Branch: `solidworks/r102-lights` (worktree
`/home/zenglanmu/sources/rust/yacr-worktrees/r102-lights`, based on main
`ac2c79de5` with all round 101 work).

## Scope

The mechanical DisplayManager gains the official **Lights** page between
Appearances and Cameras. It shows the document's two real light sources read
from the existing `cad_display` projection (`DisplayAnswer.shadows`):
the directional light (the sun) and the read-only camera headlight. It adds no
light source, intensity, colour or colour-temperature field.

Tab order is now `appearance, lights, cameras, scenes, shadows, fog`;
`DISPLAY_MANAGER_DEFAULT_TAB` remains `appearance`. The page selection store
(`yacr.mechanical.displayPage`, version 1) is unchanged and its hydration still
derives legal tabs from `DISPLAY_MANAGER_TABS` (so `lights` is legal and any
unknown tab still falls back to `appearance`). No new storage key is
introduced.

## Real data source

`DisplayLightsBody.tsx` reads the one real record with the shipped
`readDisplay(invoke)` helper from
`apps/desktop-ui/src/domains/concept/display.ts` (invokes `cad_display`;
`DisplayAnswer.shadows` = `enabled`, `cast`, `azimuth`, `elevation`). It reuses
the same refresh shape as the shipped `DisplayBody` (`useEffect` keyed on
`documentLabel`, `entityCount`, `commandCount`, local `nonce`; loading keeps
the previous answer; read failure shows the host's reason verbatim).

Two real light rows only, derived from that record:

| Row | Data | Control |
|---|---|---|
| Directional Light (Sun) | `shadows.enabled`, `shadows.azimuth`, `shadows.elevation`; `shadows.cast` as a read-only summary | on/off checkbox + azimuth/elevation number fields + Apply |
| Camera Headlight | renderer's camera-relative key light (always on, follows the view; the fallback when the sun is off) | read-only status + note; no control |

`shadows.cast` is shown read-only on this page; its switch stays on the
existing Shadows page (`shadowsCastCommand` is not imported or used here).

## Command reuse and funnel

- `shadowsToggleCommand(enabled)` → `SHADOWS ON|OFF`.
- `shadowsSunCommand(azimuthText, elevationText)` → `SHADOWS SUN <azimuth> <elevation>`
  (validated with `shadowsSunValues`; same ranges and unchanged-value skip as
  the shipped Shadows body).
- Every write goes through `shell.runCommand(...)`, the existing single
  `cad_command` funnel; the body has no direct `invoke('cad_command')` call,
  no new IPC, no new command token and no storage access.
- Labels/aria/apply/error/invalid reuse existing `concept.shadows.*` and
  `concept.display.error` keys where possible.
- `DisplayBody` (shadows/fog) and `tray-display-bodies.tsx` are untouched.

## Files changed

UI source:

- `apps/desktop-ui/src/domains/mechanical/display-manager.ts` — `DisplayManagerTab`
  adds `'lights'`; `DISPLAY_MANAGER_TABS` inserts `lights` after `appearance`
  and before `cameras`; default stays `appearance`; comments updated.
- `apps/desktop-ui/src/domains/mechanical/display-manager-store.ts` — comments
  updated (hydrate/validate already derive from `DISPLAY_MANAGER_TABS`).
- `apps/desktop-ui/src/domains/mechanical/MechanicalDisplayManager.tsx` —
  renders `<DisplayLightsBody />` for `tab === 'lights'` under the same
  `concept-tray--default .concept-tray__body` style ancestors as
  Materials/Shadows/Fog.
- `apps/desktop-ui/src/domains/mechanical/DisplayLightsBody.tsx` — new page.
- `apps/desktop-ui/src/domains/mechanical/mechanical-display.css` — adds the
  `sw-display-manager__lights` wrapper to the existing mechanical-scoped
  display-manager rules; no new conceptual style rule.

i18n (`crates/cad-ui-core/i18n/{zh-CN,en}.json`, key sets identical):

| Key | zh-CN | en |
|---|---|---|
| `mechanical.manager.lights` | 灯光 | Lights |
| `mechanical.lights.title` | 灯光 | Lights |
| `mechanical.lights.hint` | 方向光（太阳）控制模型表面的明暗，相机头灯随视图方向照明。 | The directional light (sun) controls model shading; the camera headlight lights the model from the view direction. |
| `mechanical.lights.directional` | 方向光（太阳） | Directional Light (Sun) |
| `mechanical.lights.headlight` | 相机头灯 | Camera Headlight |
| `mechanical.lights.status` | 状态 | Status |
| `mechanical.lights.on` | 开启 | On |
| `mechanical.lights.off` | 关闭 | Off |
| `mechanical.lights.use_sun` | 使用太阳光 | Use sun light |
| `mechanical.lights.always_on` | 始终开启 | Always on |
| `mechanical.lights.headlight_note` | 跟随视图方向，始终开启，不能在灯光页单独关闭。 | Follows the view direction and is always on; it cannot be turned off separately on the Lights page. |
| `mechanical.lights.no_document` | 打开图纸后才能使用灯光 | Open a drawing to use lights |

Reused existing keys: `concept.shadows.azimuth`,
`concept.shadows.azimuth_label`, `concept.shadows.elevation`,
`concept.shadows.elevation_label`, `concept.shadows.apply`,
`concept.shadows.invalid`, `concept.shadows.cast`, `concept.display.error`.

Tests:

- `apps/desktop-ui/test/mechanical-display-lights.test.ts` (new) — Lights tab
  order and position before Cameras; keyboard wrap/Home/End includes lights;
  manager branch/wrapper and DisplayLightsBody import; read is
  `readDisplay(invoke)` (`cad_display`) with the same refresh dependency list;
  exact helper reuse (`shadowsToggleCommand`, `shadowsSunCommand`,
  `shadowsSunValues`) and the single write funnel (`shell.runCommand`, no
  direct invoke, no literal command text); exactly two light sections,
  one checkbox, two number fields, no colour/intensity/temperature, no
  `shadowsCastCommand`, read-only headlight note; no-document/invalid/host
  refusal `role="alert"`; no storage/fetch/hard-coded Chinese; bilingual key
  parity and literal keys; mechanical-scoped CSS; ≤1000-line ceiling.
- `apps/desktop-ui/test/mechanical-display-manager.test.ts` — six-tab order,
  keyboard Left/Right/Home/End cycle through Lights, Lights branch render and
  component import, label key and CSS tokens, i18n key list, file-size list.
- `apps/desktop-ui/test/mechanical-display-cameras.test.ts` — shared tab id
  list now includes `lights` between `appearance` and `cameras`.
- `apps/desktop-ui/test/mechanical-manager-drag.test.ts` — exact
  `mechanical.manager.*` key list includes `mechanical.manager.lights`.

## Explicit boundaries

- No Rust code, command-catalog token, IPC channel, storage key or `.ymodel`
  format change. Only the existing `cad_display` read and `SHADOWS` command
  are used.
- Only the two real light sources this build renders are shown. No additional
  light source, intensity, colour, colour temperature, ambient, emissive or
  shadow-panel control is added.
- The camera headlight is read-only: it always follows the view and cannot be
  switched off separately; the note states this.
- `shadows.cast` is a read-only summary on Lights; the cast toggle remains on
  the Shadows page.
- Visual appearance, real host round-trips of `SHADOWS ON/OFF` and
  `SHADOWS SUN` from this page and read-back through `cad_display` are
  **NOT VERIFIED** in this lane.

## Main-controller verification (all NOT RUN in this lane)

This lane edited source/tests/docs only and ran no build, type-check, test or
screenshot command. Suggested commands for the parent controller:

```text
(cd apps/desktop-ui && node --test test/mechanical-display-lights.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-display-manager.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-display-cameras.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-manager-drag.test.ts)
(cd apps/desktop-ui && node --test test/mechanical-scene-manager-action.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

All of the above are **NOT RUN** by this lane.
