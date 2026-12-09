# Command conformance status

> **Generated file.** Regenerate with `node scripts/command-conformance.cjs --update-status`.
> This is behaviour-level verification against the official command reference, not an acceptance
> of a platform or a GPU. It starts a fresh document for every requirement and drives the real
> chrome on the `dom-canvas` carrier. The run below used software rasterisation; colour and
> geometry are pixel evidence from that software renderer only. Native Wayland/Windows/macOS/
> Android are **NOT RUN** by this harness. The full 981-name route smoke is in
> `catalog-status.md`; the two deep specs here are the behaviour-level checks.

- Generated: `2026-12-09T08:24:13.798Z`
- Commit: `d6f7f65ed439cdaf80318ea6a34432716abe3e41`
- Carrier: web:dom-canvas (apps/app-web/dist-ui, Chromium + WebGL2)
- Renderer: software (ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver))
- Screenshot contract: Playwright page.screenshot clipped to #cad-canvas (the same contract as web-ui-smoke/canvas-pixels); no system screenshot tool

## Summary

| Command | Official reference | Pass | Fail | Blocked | Verdict |
| --- | --- | ---: | ---: | ---: | --- |
| CIRCLE | <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-C60B6D5D-AAEB-420F-917F-6E6B47E92F48> | 7 | 5 | 0 | PARTIAL |
| LINE | <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-E8C1190C-A26C-484C-ADDD-DDF81666F69F> | 3 | 9 | 0 | PARTIAL |

## CIRCLE

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-C60B6D5D-AAEB-420F-917F-6E6B47E92F48>  
Retrieved: 2026-12-09 · 7/12 pass · 5 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `circle.command` CIRCLE starts the default centre-radius capture | “圆心 … 基于圆心和半径或直径值创建圆。” | {"command":"CIRCLE","toolKey":"draw.circle","points":0,"entityCountBefore":0} |
| FAIL | `circle.prompt.center` The first prompt asks for the centre point | “圆心 … 指定圆心” is the default method's first prompt. | {"command":"CIRCLE","clicks":[],"promptText":"Circle\n0 points","matchedPatterns":[]} |
| FAIL | `circle.methods.advertised` The command prompt advertises the other creation methods | The reference lists 圆心/半径、3P、2P and Ttr (and Tan, Tan, Tan) as selectable methods; the active prompt must tell the user they exist. | {"command":"CIRCLE","promptText":"Circle\n0 points","foundTokens":[]} |
| PASS | `circle.method.3p` Typing 3P at the prompt starts the three-point method | “三点 (3P) … 基于圆周上的三点创建圆。” | {"command":"CIRCLE","option":"3P","baseToolKey":"draw.circle","toolKeyAfterOption":"draw.circle3p","pointsAfterOption":0} |
| PASS | `circle.method.2p` Typing 2P at the prompt starts the two-point (diameter) method | “两点（2P）… 基于直径上的两个端点创建圆。” | {"command":"CIRCLE","option":"2P","baseToolKey":"draw.circle","toolKeyAfterOption":"draw.circle2p","pointsAfterOption":0} |
| FAIL | `circle.method.ttr` Typing Ttr at the prompt starts the tangent-tangent-radius method | “切点、切点、半径 … 基于指定半径和两个相切对象创建圆。” | {"command":"CIRCLE","option":"Ttr","baseToolKey":"draw.circle","toolKeyAfterOption":"draw.circle","pointsAfterOption":0} |
| FAIL | `circle.prompt.diameter` The centre prompt offers a Diameter entry | “半径 … 直径 … 输入值，或指定第二个点。” The radius prompt must expose the diameter alternative. | {"command":"CIRCLE","clicks":[[0.45,0.45]],"promptText":"Circle\n1 points","matchedPatterns":[]} |
| PASS | `circle.mode.3p` CIRCLE 3P creates a circle through three picked points | “三点 (3P) … 基于圆周上的三点创建圆。” | {"command":"CIRCLE 3P","toolKey":"draw.circle3p","pointsBeforeConfirm":3,"clicks":[[0.34,0.36],[0.64,0.48],[0.46,0.62]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `circle.mode.2p` CIRCLE 2P creates a circle from two diameter endpoints | “两点（2P）… 基于直径上的两个端点创建圆。” | {"command":"CIRCLE 2P","toolKey":"draw.circle2p","pointsBeforeConfirm":2,"clicks":[[0.34,0.42],[0.64,0.55]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `circle.mode.diameter` CIRCLE D creates a circle from a centre and a diameter point | “直径 … 输入值，或指定第二个点。” | {"command":"CIRCLE D","toolKey":"draw.circlediameter","pointsBeforeConfirm":2,"clicks":[[0.45,0.45],[0.62,0.55]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| FAIL | `circle.typed.radius` Typing a radius value at the radius prompt creates the circle | “半径 … 输入值” — a numeric value is an accepted radius entry. | {"command":"CIRCLE","clicks":[[0.45,0.45]],"pointsBeforeValue":1,"value":"2.5","toolAfterValue":"draw.circle","entityCountBefore":0,"entityCountAfter":0,"selectionRows":null,"alerts":[]} |
| PASS | `circle.preview.visible` A live circle preview is drawn while the radius point is pending | The reference figures show the in-progress circle following the cursor. | {"command":"CIRCLE","firstPick":[0.45,0.45],"secondPick":[0.65,0.55],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":2696,"saturatedPixels":2604,"redPixels":0,"redShare":0,"mean":{"r":179,"g":113,"b":170},"samples":[[81,49,77],[219,140,208],[239,152,227],[225,144,215],[176,111,167],[94,57,89],[94,57,89],[176,111,167],[225,144,215],[239,153,227],[219,140,209],[85,51,80]],"minChangedPixels":20}} |

### Gaps and blocked measurements

#### FAIL `circle.prompt.center` — The first prompt asks for the centre point

Official-document basis: “圆心 … 指定圆心” is the default method's first prompt.

Expected:
```json
{
  "patterns": [
    "specify\\s+(the\\s+)?cent(er|re)\\s+point"
  ],
  "match": "all"
}
```
Observed:
```json
{
  "command": "CIRCLE",
  "clicks": [],
  "promptText": "Circle\n0 points",
  "matchedPatterns": []
}
```
#### FAIL `circle.methods.advertised` — The command prompt advertises the other creation methods

Official-document basis: The reference lists 圆心/半径、3P、2P and Ttr (and Tan, Tan, Tan) as selectable methods; the active prompt must tell the user they exist.

Expected:
```json
{
  "tokens": [
    "3P",
    "2P",
    "Ttr"
  ]
}
```
Observed:
```json
{
  "command": "CIRCLE",
  "promptText": "Circle\n0 points",
  "foundTokens": []
}
```
#### FAIL `circle.method.ttr` — Typing Ttr at the prompt starts the tangent-tangent-radius method

Official-document basis: “切点、切点、半径 … 基于指定半径和两个相切对象创建圆。”

Expected:
```json
{
  "toolPattern": "^draw\\.circle.*(ttr|tangent)"
}
```
Observed:
```json
{
  "command": "CIRCLE",
  "option": "Ttr",
  "baseToolKey": "draw.circle",
  "toolKeyAfterOption": "draw.circle",
  "pointsAfterOption": 0
}
```
#### FAIL `circle.prompt.diameter` — The centre prompt offers a Diameter entry

Official-document basis: “半径 … 直径 … 输入值，或指定第二个点。” The radius prompt must expose the diameter alternative.

Expected:
```json
{
  "patterns": [
    "\\bdiameter\\b"
  ],
  "match": "all"
}
```
Observed:
```json
{
  "command": "CIRCLE",
  "clicks": [
    [
      0.45,
      0.45
    ]
  ],
  "promptText": "Circle\n1 points",
  "matchedPatterns": []
}
```
#### FAIL `circle.typed.radius` — Typing a radius value at the radius prompt creates the circle

Official-document basis: “半径 … 输入值” — a numeric value is an accepted radius entry.

Expected:
```json
{
  "saveValue": "2.5",
  "toolEnds": true,
  "row": {
    "key": "radius",
    "value": 2.5
  }
}
```
Observed:
```json
{
  "command": "CIRCLE",
  "clicks": [
    [
      0.45,
      0.45
    ]
  ],
  "pointsBeforeValue": 1,
  "value": "2.5",
  "toolAfterValue": "draw.circle",
  "entityCountBefore": 0,
  "entityCountAfter": 0,
  "selectionRows": null,
  "alerts": []
}
```
## LINE

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-E8C1190C-A26C-484C-ADDD-DDF81666F69F>  
Retrieved: 2026-12-09 · 3/12 pass · 9 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `line.command` LINE starts a line capture from the command line | “创建一系列连续的直线段。” The command prompt starts a line-segment capture. | {"command":"LINE","toolKey":"draw.line","points":0,"entityCountBefore":0} |
| FAIL | `line.prompt.first` The first prompt asks for the first point | “指定第一个点” — the prompt names the starting point and accepts a click or coordinates. | {"command":"LINE","clicks":[],"promptText":"Line\n0 points","matchedPatterns":[]} |
| FAIL | `line.prompt.next` The next prompt asks for the next point | “指定下一个点” — after the first point the prompt asks for the segment endpoint. | {"command":"LINE","clicks":[[0.32,0.34]],"promptText":"Line\n1 points","matchedPatterns":[]} |
| FAIL | `line.options.close-undo` The next-point prompt offers Close and Undo | “闭合 … 连接第一个和最后一个线段” and “放弃 … 删除直线序列中最近创建的线段”. | {"command":"LINE","clicks":[[0.32,0.34]],"promptText":"Line\n1 points","matchedPatterns":[]} |
| PASS | `line.statusbar.coordinate` The status bar shows the live world coordinate | Coordinate entry requires a live cursor coordinate; this check isolates the existing status-bar readout from the near-cursor dynamic input. | {"probes":[{"fx":0.32,"fy":0.36},{"fx":0.66,"fy":0.58}],"cursorWorld":[[-230.39999389648438,75.45999145507812,0],[204.79998779296875,-43.1199951171875,0]],"text":["-230.400, 75.460","204.800, -43.120"]} |
| FAIL | `line.dynamic-input.coordinate` Dynamic input shows the coordinate next to the crosshair | “动态输入” repeats the active prompt and accepts coordinate/length/angle values near the crosshair. The status-bar readout is not this affordance. | {"command":"LINE","probes":[{"fx":0.34,"fy":0.4},{"fx":0.64,"fy":0.56}],"nearCursorLabels":[[],[]],"statusbarCoords":["—, —","—, —"],"maxDistance":180} |
| FAIL | `line.coordinate.dynamic-input` With dynamic input on, #x,y is absolute and a bare x,y is relative | “如果动态输入已启用：依次键入井号 (#)、X 值和 Y 值 … 相对坐标是默认设置。” Example: #4.0,6.75 then 4.0,6.75. | {"command":"LINE","inputs":["#4.0,6.75","2,1"],"points":[0],"expectedPoints":[1,2],"entityCountBefore":0,"entityCountAfter":null,"confirm":null,"selectionRows":null,"alerts":[],"toolAfterInput":"draw.line"} |
| FAIL | `line.coordinate.command-line` With dynamic input off, x,y is absolute and @x,y is relative | “如果动态输入已禁用：依次键入 X 值、逗号和 Y 值 … @4.0,6.75。” Example: 4.0,6.75 then @2,1. | {"command":"LINE","inputs":["4.0,6.75","@2,1"],"points":[0],"expectedPoints":[1,2],"entityCountBefore":0,"entityCountAfter":null,"confirm":null,"selectionRows":null,"alerts":[],"toolAfterInput":"draw.line"} |
| FAIL | `line.option.close` C at the next-point prompt closes the line back to the start | “闭合 … 连接第一个和最后一个线段”. | {"command":"LINE","clicks":[[0.32,0.34],[0.54,0.42]],"input":"C","pointsBeforeOption":2,"toolAfterOption":"draw.line","pointsAfterOption":2,"entityCountBefore":0,"entityCountAfter":0,"alerts":["cal.unsupported: no expression evaluator is implemented"]} |
| FAIL | `line.option.undo` U at the next-point prompt removes the most recent segment | “放弃 … 删除直线序列中最近创建的线段”. | {"command":"LINE","clicks":[[0.32,0.34],[0.54,0.42]],"input":"U","pointsBeforeOption":2,"toolAfterOption":"draw.line","pointsAfterOption":2,"entityCountBefore":0,"entityCountAfter":0,"alerts":["ucs.unsupported: this build has no UCS model"]} |
| PASS | `line.preview.visible` A rubber-band preview is drawn while the next point is pending | The official figures show the in-progress segment following the cursor. | {"command":"LINE","firstPick":[0.34,0.36],"secondPick":[0.64,0.56],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":622,"saturatedPixels":602,"redPixels":0,"redShare":0,"mean":{"r":178,"g":113,"b":169},"samples":[[236,151,224],[200,127,191],[154,97,147],[74,44,70],[110,68,104],[172,108,163],[213,136,203],[246,157,234],[221,141,210],[182,115,173],[127,79,121],[141,88,134]],"minChangedPixels":20}} |
| FAIL | `line.preview.red` The LINE preview is red | The official LINE reference figure shows the preview segment in red; the user-facing reproduction reports it as magenta today. | {"command":"LINE","firstPick":[0.34,0.36],"secondPick":[0.64,0.56],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":622,"saturatedPixels":602,"redPixels":0,"redShare":0,"mean":{"r":178,"g":113,"b":169},"samples":[[236,151,224],[200,127,191],[154,97,147],[74,44,70],[110,68,104],[172,108,163],[213,136,203],[246,157,234],[221,141,210],[182,115,173],[127,79,121],[141,88,134]],"minChangedPixels":20}} |

### Gaps and blocked measurements

#### FAIL `line.prompt.first` — The first prompt asks for the first point

Official-document basis: “指定第一个点” — the prompt names the starting point and accepts a click or coordinates.

Expected:
```json
{
  "patterns": [
    "specify\\s+(the\\s+)?first\\s+point"
  ],
  "match": "all"
}
```
Observed:
```json
{
  "command": "LINE",
  "clicks": [],
  "promptText": "Line\n0 points",
  "matchedPatterns": []
}
```
#### FAIL `line.prompt.next` — The next prompt asks for the next point

Official-document basis: “指定下一个点” — after the first point the prompt asks for the segment endpoint.

Expected:
```json
{
  "patterns": [
    "specify\\s+(the\\s+)?next\\s+point"
  ],
  "match": "all"
}
```
Observed:
```json
{
  "command": "LINE",
  "clicks": [
    [
      0.32,
      0.34
    ]
  ],
  "promptText": "Line\n1 points",
  "matchedPatterns": []
}
```
#### FAIL `line.options.close-undo` — The next-point prompt offers Close and Undo

Official-document basis: “闭合 … 连接第一个和最后一个线段” and “放弃 … 删除直线序列中最近创建的线段”.

Expected:
```json
{
  "patterns": [
    "\\bclose\\b",
    "\\bundo\\b"
  ],
  "match": "all"
}
```
Observed:
```json
{
  "command": "LINE",
  "clicks": [
    [
      0.32,
      0.34
    ]
  ],
  "promptText": "Line\n1 points",
  "matchedPatterns": []
}
```
#### FAIL `line.dynamic-input.coordinate` — Dynamic input shows the coordinate next to the crosshair

Official-document basis: “动态输入” repeats the active prompt and accepts coordinate/length/angle values near the crosshair. The status-bar readout is not this affordance.

Expected:
```json
{
  "nearCursorLabelAtEachProbe": true,
  "labelChanges": true
}
```
Observed:
```json
{
  "command": "LINE",
  "probes": [
    {
      "fx": 0.34,
      "fy": 0.4
    },
    {
      "fx": 0.64,
      "fy": 0.56
    }
  ],
  "nearCursorLabels": [
    [],
    []
  ],
  "statusbarCoords": [
    "—, —",
    "—, —"
  ],
  "maxDistance": 180
}
```
#### FAIL `line.coordinate.dynamic-input` — With dynamic input on, #x,y is absolute and a bare x,y is relative

Official-document basis: “如果动态输入已启用：依次键入井号 (#)、X 值和 Y 值 … 相对坐标是默认设置。” Example: #4.0,6.75 then 4.0,6.75.

Expected:
```json
{
  "points": 1,
  "input": "#4.0,6.75"
}
```
Observed:
```json
{
  "command": "LINE",
  "inputs": [
    "#4.0,6.75",
    "2,1"
  ],
  "points": [
    0
  ],
  "expectedPoints": [
    1,
    2
  ],
  "entityCountBefore": 0,
  "entityCountAfter": null,
  "confirm": null,
  "selectionRows": null,
  "alerts": [],
  "toolAfterInput": "draw.line"
}
```
#### FAIL `line.coordinate.command-line` — With dynamic input off, x,y is absolute and @x,y is relative

Official-document basis: “如果动态输入已禁用：依次键入 X 值、逗号和 Y 值 … @4.0,6.75。” Example: 4.0,6.75 then @2,1.

Expected:
```json
{
  "points": 1,
  "input": "4.0,6.75"
}
```
Observed:
```json
{
  "command": "LINE",
  "inputs": [
    "4.0,6.75",
    "@2,1"
  ],
  "points": [
    0
  ],
  "expectedPoints": [
    1,
    2
  ],
  "entityCountBefore": 0,
  "entityCountAfter": null,
  "confirm": null,
  "selectionRows": null,
  "alerts": [],
  "toolAfterInput": "draw.line"
}
```
#### FAIL `line.option.close` — C at the next-point prompt closes the line back to the start

Official-document basis: “闭合 … 连接第一个和最后一个线段”.

Expected:
```json
{
  "input": "C",
  "tool": "none",
  "points": null,
  "minEntityDelta": 1,
  "maxEntityDelta": null
}
```
Observed:
```json
{
  "command": "LINE",
  "clicks": [
    [
      0.32,
      0.34
    ],
    [
      0.54,
      0.42
    ]
  ],
  "input": "C",
  "pointsBeforeOption": 2,
  "toolAfterOption": "draw.line",
  "pointsAfterOption": 2,
  "entityCountBefore": 0,
  "entityCountAfter": 0,
  "alerts": [
    "cal.unsupported: no expression evaluator is implemented"
  ]
}
```
#### FAIL `line.option.undo` — U at the next-point prompt removes the most recent segment

Official-document basis: “放弃 … 删除直线序列中最近创建的线段”.

Expected:
```json
{
  "input": "U",
  "tool": "active",
  "points": 1,
  "minEntityDelta": null,
  "maxEntityDelta": 0
}
```
Observed:
```json
{
  "command": "LINE",
  "clicks": [
    [
      0.32,
      0.34
    ],
    [
      0.54,
      0.42
    ]
  ],
  "input": "U",
  "pointsBeforeOption": 2,
  "toolAfterOption": "draw.line",
  "pointsAfterOption": 2,
  "entityCountBefore": 0,
  "entityCountAfter": 0,
  "alerts": [
    "ucs.unsupported: this build has no UCS model"
  ]
}
```
#### FAIL `line.preview.red` — The LINE preview is red

Official-document basis: The official LINE reference figure shows the preview segment in red; the user-facing reproduction reports it as magenta today.

Expected:
```json
{
  "previewVisible": true,
  "previewRedShareAtLeast": 0.55
}
```
Observed:
```json
{
  "command": "LINE",
  "firstPick": [
    0.34,
    0.36
  ],
  "secondPick": [
    0.64,
    0.56
  ],
  "analysis": {
    "ok": true,
    "width": 1280,
    "height": 539,
    "changedPixels": 622,
    "saturatedPixels": 602,
    "redPixels": 0,
    "redShare": 0,
    "mean": {
      "r": 178,
      "g": 113,
      "b": 169
    },
    "samples": [
      [
        236,
        151,
        224
      ],
      [
        200,
        127,
        191
      ],
      [
        154,
        97,
        147
      ],
      [
        74,
        44,
        70
      ],
      [
        110,
        68,
        104
      ],
      [
        172,
        108,
        163
      ],
      [
        213,
        136,
        203
      ],
      [
        246,
        157,
        234
      ],
      [
        221,
        141,
        210
      ],
      [
        182,
        115,
        173
      ],
      [
        127,
        79,
        121
      ],
      [
        141,
        88,
        134
      ]
    ],
    "minChangedPixels": 20
  }
}
```
## How to run

```bash
# build the browser bundle once
bash scripts/build-web-ui.sh
# install Playwright outside the repo; point NODE_PATH at it
(cd /tmp/opencode/pw && npm i playwright@1.64.1)
NODE_PATH=/tmp/opencode/pw/node_modules \
  node scripts/command-conformance.cjs --update-status --verbose
```

Exit code `0` means every selected requirement passed, `1` means at least one gap was
measured, and `2` means the harness itself could not run. A gap is a real finding, never a
skipped test.

