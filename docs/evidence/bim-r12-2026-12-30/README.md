# BIM round 12 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r12-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R12_MODE` (`ui` / `family`). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-ui.png` | Architecture tab with the 148-icon color set (`coloredInline=93`) and the status bar active-workset `<select>`; after `WORKSETS Main Model` then `WORKSETS Architecture`, `activeWorkset="Architecture"`, `worksets=["Main Model","Architecture"]`, select value Architecture options Main Model/Architecture |
| `02-family.png` | After `LOADFAMILY …/synthetic-family.rfa` and expanding the 族 more-panel / clicking Type A: 编辑类型参数 section with four inputs pre-filled Family A / Type A / W / 800.00 and 更新参数 button (`familyEditPresent=true`) |

Log read-back: `cad command rejected` count 0 in both logs; `done:true`;
`01` `worksetSelect={"value":"Architecture","options":["Main Model","Architecture"]}`;
`02` `familySelect=[{"value":"Family A","name":"族"},{"value":"Type A","name":"类型"},{"value":"W","name":"参数"},{"value":"800.00","name":"值"}]`.
Layout/behaviour evidence only: no pixel diff, real RVT geometry or performance
claim.
