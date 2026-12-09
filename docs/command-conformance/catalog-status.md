# Command catalog smoke status

> **Generated file.** Regenerate with `node scripts/command-conformance.cjs --catalog --update-status`.
> This is the **full official-command smoke** profile: every name in the 981-command index
> is checked either through the shared router (`shell_command`) or, for a chrome-local
> selector, through the real command line. It proves the name is routed/refused by the
> declared path, **not** that the command is behaviourally complete. The deep checks for
> LINE/CIRCLE and later specs live in `status.md`.
>
> Native Wayland/Windows/macOS/Android, a real GPU and a real vendor file are **NOT RUN**.

- Generated: `2026-12-09T09:42:48.813Z`
- Commit: `5687f57329ba662ce49f0b8f21749535416d0afe`
- Carrier: web:dom-canvas (apps/app-web/dist-ui, Chromium + WebGL2)
- Renderer: software (ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver))
- Screenshot contract: Playwright page.screenshot clipped to #cad-canvas (the same contract as web-ui-smoke/canvas-pixels); no system screenshot tool

## Summary

Official index: **981** · smoke rows: **973** · deep specs excluded: ARC, CIRCLE, DIMLINEAR, ERASE, LINE, MOVE, PLINE, RECTANG

Smoke: PASS **966** · FAIL **7** · BLOCKED **0**

| Declared status | Commands | PASS | FAIL | BLOCKED |
| --- | ---: | ---: | ---: | ---: |
| 部分实现 | 693 | 688 | 5 | 0 |
| 完整实现 | 176 | 175 | 1 | 0 |
| 已实现 | 102 | 101 | 1 | 0 |
| 未实现（同名不同义） | 2 | 2 | 0 | 0 |

## Failures and blocked measurements

| Status | Command | Declared status | Mode | Detail |
| --- | --- | --- | --- | --- |
| FAIL | `EDITTIME` | 部分实现 | session-crash | RuntimeError: unreachable |
| FAIL | `JULIAN` | 完整实现 | session-crash | RuntimeError: unreachable |
| FAIL | `OPTIONS` | 已实现 | command-line-entry | {"command":"OPTIONS","mode":"command-line-entry","submitted":false,"completionRows":[{"id":"-INPUTSEARCHOPTIONS","selected":true},{"id":"ANALYSISOPTIONS","selected":false},{"id":"HYPERLINKOPTIONS","selected":false},{"id":"INPUTSEARCHOPTIONS","selected":false},{"id":"MESHOPTIONS","selected":false},{"id":"MESHPRIMITIVEOPTIONS","selected":false},{"id":"VTOPTIONS","selected":false}],"note":"the command line has no exact completion row for this name; Enter would submit a different command"} |
| FAIL | `QSAVE` | 部分实现 | session-crash | RuntimeError: unreachable |
| FAIL | `SAVE` | 部分实现 | session-crash | RuntimeError: unreachable |
| FAIL | `SAVEAS` | 部分实现 | session-crash | RuntimeError: unreachable |
| FAIL | `TIME` | 部分实现 | session-crash | RuntimeError: unreachable |

## Scope

- `router-smoke` calls the session's own `shell_command` after a `CANCEL` + `NEW`; an
  accepted answer or a session-side named refusal both prove the name is routed. A
  `unsupported-runtime: cad_command` refusal means the name is not in the vocabulary.
- `chrome-smoke` types the word through `#cad-command` and requires its exact completion
  row; it records the active tool, entity delta and visible alerts.
- File dialogs, native platform panels, dialogs that need a human and real vendor files are
  outside this profile. A pass is a route check, never a visual/behavioural acceptance.

The full row set (all 981 commands, not only the non-pass rows) is in `catalog-status.json`.

