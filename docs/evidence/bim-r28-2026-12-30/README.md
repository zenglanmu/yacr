# BIM round 28 screenshots (2026-12-30)

Probe: `scripts/lib/linux-bim/r28-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Mode from prelude
`window.__YACR_R28_MODE` (`rename` / `worksets`). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-rename.png` | After erase + KEYNOTE + SELECTALL: 装配 panel creates `Tower A`, row inline rename opened (prefill `Tower A`), changed to `Tower B` and confirmed (`applyDisabled=false`); host `assemblies=[{"name":"Tower B","memberCount":1}]`; row shows `Tower B` + `1 个成员` + 重命名装配/删除装配 |
| `02-worksets.png` | 协作 → 工作集 panel: name `Team ASSIGN`, 分配所选对象 unchecked; Apply disabled and `role=alert` shows “请输入 1–64 个字符且不含控制字符的工作集名称。” |

Log read-back: `cad command rejected` count 0 in both logs; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
