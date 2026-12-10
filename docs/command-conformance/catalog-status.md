# Command catalog smoke status

> **Generated file.** Regenerate with `node scripts/command-conformance.cjs --catalog --update-status`.
> This is the **full official-command smoke** profile: every name in the 981-command index
> is checked either through the shared router (`shell_command`) or, for a chrome-local
> selector, through the real command line. It proves the name is routed/refused by the
> declared path, **not** that the command is behaviourally complete. The deep checks for
> LINE/CIRCLE and later specs live in `status.md`.
>
> Native Wayland/Windows/macOS/Android, a real GPU and a real vendor file are **NOT RUN**.

- Generated: `2026-12-10T01:34:57.906Z`
- Commit: `08437f930cbbbf3285cbb5532cb1272b2cd6d0e5`
- Carrier: web:dom-canvas (apps/app-web/dist-ui, Chromium + WebGL2)
- Renderer: software (ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver))
- Screenshot contract: Playwright page.screenshot clipped to #cad-canvas (the same contract as web-ui-smoke/canvas-pixels); no system screenshot tool

## Summary

Official index: **981** · smoke rows: **911** · deep specs excluded: ALIGN, ARC, ARRAYPATH, ARRAYPOLAR, ARRAYRECT, BLOCK, BOUNDARY, BOX, BREAK, BREAKATPOINT, CHAMFER, CHPROP, CIRCLE, CONE, COPY, CYLINDER, DIMALIGNED, DIMANGULAR, DIMBASELINE, DIMCENTER, DIMCONTINUE, DIMDIAMETER, DIMEDIT, DIMLINEAR, DIMORDINATE, DIMRADIUS, DIMROTATED, DIMTEDIT, DIVIDE, DONUT, ELLIPSE, ERASE, EXPLODE, EXTEND, FILLET, HATCH, HATCHEDIT, INSERT, JOIN, LEADER, LENGTHEN, LINE, MATCHPROP, MIRROR, MLEADER, MLINE, MOVE, MTEXT, OFFSET, PEDIT, PLINE, POINT, POLYGON, QLEADER, RAY, RECTANG, ROTATE, SCALE, SCALETEXT, SOLID, SPHERE, SPLINE, STRETCH, TEXT, TEXTEDIT, TORUS, TRIM, WEDGE, WIPEOUT, XLINE

Smoke: PASS **911** · FAIL **0** · BLOCKED **0**

| Declared status | Commands | PASS | FAIL | BLOCKED |
| --- | ---: | ---: | ---: | ---: |
| 部分实现 | 678 | 678 | 0 | 0 |
| 完整实现 | 154 | 154 | 0 | 0 |
| 已实现 | 77 | 77 | 0 | 0 |
| 未实现（同名不同义） | 2 | 2 | 0 | 0 |

## Failures and blocked measurements

None in this run.

## Scope

- `router-smoke` calls the session's own `shell_command` after a `CANCEL` + `NEW`; an
  accepted answer or a session-side named refusal both prove the name is routed. A
  `unsupported-runtime: cad_command` refusal means the name is not in the vocabulary.
- `chrome-smoke` types the word through `#cad-command` and requires its exact completion
  row; it records the active tool, entity delta and visible alerts.
- File dialogs, native platform panels, dialogs that need a human and real vendor files are
  outside this profile. A pass is a route check, never a visual/behavioural acceptance.

The full row set (all 981 commands, not only the non-pass rows) is in `catalog-status.json`.

