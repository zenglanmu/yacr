# UI round 35 screenshot (2026-12-30)

Probe: `scripts/lib/linux-bim/r35-evidence.js` (synthetic IPC + synthetic DOM
clicks in the real WebView — not an OS mouse/keyboard). Capture driver:
`scripts/capture-full.sh --no-build` (app-owned `cad_capture_full`, never a
system screenshot tool). Linux Wayland + Vulkan adapter Quadro P620.

Opened drawing: `fixtures/dwg/synthetic-four-lines.dwg`; domain `bim`.

| File | State shown |
|---|---|
| `01-commandline.png` | Command line typed `lin` in the BIM domain: input `role=combobox`, `aria-expanded=true`, `aria-controls=command-suggestions`, `aria-activedescendant=completion-LINE`; suggestion listbox shows LINE 直线 / LINETYPE 线型 / LINKIFC / LINKREVIT / LINKREVITMODEL / BREAKLINE etc.; after ArrowDown `aria-activedescendant=completion-LINETYPE` and the highlighted option moves |

Note: an attempted no-document capture for the StartPanel (capture-full without
`--dwg`) still opened `synthetic-four-lines.dwg` in the cad2d profile, so that
shot was removed; the StartPanel audit has source/model tests only this round.

Log read-back: `cad command rejected` count 0; `done:true`.
Layout/behaviour evidence only: no pixel diff, real boolean or performance claim.
