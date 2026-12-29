# BIM round 4 screenshot (2026-12-29)

Probe: `scripts/lib/linux-bim/r4-evidence.js` (synthetic IPC + synthetic DOM
clicks on the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Real Linux Wayland session, Vulkan adapter Quadro P620
(`device_type=discrete_gpu`).

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`. The probe switches the
document to `bim`, runs `DUCT`×2, `PIPE`, `CABLETRAY`, `CONDUIT`,
`MECHANICALEQUIPMENT`, clicks the `系统` ribbon tab, clicks the `系统浏览器`
ribbon action to open the left-tray System Browser panel, reads its DOM counters
and clicks the first row's `选择` button (the host then selects that duct).

| File | State shown |
|---|---|
| `01-system-browser.png` | Left tray System Browser panel: hint, 6 MEP components, 机械 3 / 风管 2 (D1, D2), 机械设备 1 (AHU 1), 管道 1 (P1), 电气 2 (电缆桥架 T1, 线管 C1); each row has a 选择 button; the canvas shows the selected duct highlighted |

Log read-back facts: `entityBefore=4` → `entityAfter=10` (6 new MEP bodies);
`cad command rejected` count is 0; `browserPresent=true`,
`browserDisciplines=3`, `browserCategories=5`, `browserRows=6`,
`clickedBrowser=true`, `clickedSelect=true`, and `cad_status.selection.count=1`
after the row Select click. This PNG was re-captured after the ink-flip mesh shading fix
(`docs/validation-render-ink-2026-12-29.md`): the unselected solids now show
grey light/dark faces instead of black tops. It remains layout/behaviour
evidence only: no pixel diff, shading or performance claim is made.
