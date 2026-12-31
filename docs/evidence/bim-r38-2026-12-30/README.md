# BIM/UI round 38 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r38-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-project-sync.png` | After PROJECTINFO SET name/number/client/issue_date/author and MAKEDRAWING, titleFields are .../PS-2026-001/Acme Engineering/... (before); after PROJECTINFO SET number PS-2027-009 and client Harbor Works, titleFields become PS-2027-009 / Harbor Works while Project/Author/IssueDate stay; 管理 → 标题栏与尺寸 panel inputs show YACR DRAWING / SHEET 2/2 / SCALE 1:0.01 / Pump Station 2 / Jane Q. Public / PS-2027-009 / Harbor Works / 2026-12-30; the lower-right title block shows PS-2027-009 and Harbor Works |

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
