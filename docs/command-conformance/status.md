# Command conformance status

> **Generated file.** Regenerate with `node scripts/command-conformance.cjs --update-status`.
> This is behaviour-level verification against the official command reference, not an acceptance
> of a platform or a GPU. It starts a fresh document for every requirement and drives the real
> chrome on the `dom-canvas` carrier. The run below used software rasterisation; colour and
> geometry are pixel evidence from that software renderer only. Native Wayland/Windows/macOS/
> Android are **NOT RUN** by this harness. The full 981-name route smoke is in
> `catalog-status.md`; the deep specs here are the behaviour-level checks.

- Generated: `2026-12-09T14:31:07.617Z`
- Commit: `df59bc1a12c80955dd84a6d66632b308c928304a`
- Carrier: web:dom-canvas (apps/app-web/dist-ui, Chromium + WebGL2)
- Renderer: software (ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver))
- Screenshot contract: Playwright page.screenshot clipped to #cad-canvas (the same contract as web-ui-smoke/canvas-pixels); no system screenshot tool

## Summary

| Command | Official reference | Pass | Fail | Blocked | Verdict |
| --- | --- | ---: | ---: | ---: | --- |
| ARC | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-30ECFD30-A1D6-4D60-9DD1-B487603F6772.htm> | 5 | 0 | 0 | PASS |
| CIRCLE | <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-C60B6D5D-AAEB-420F-917F-6E6B47E92F48> | 12 | 0 | 0 | PASS |
| DIMLINEAR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E908848F-4621-43D2-B377-FD3FBC2B8848.htm> | 5 | 0 | 0 | PASS |
| ERASE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-040C580C-63A2-4C98-9964-4573EF8C9514.htm> | 1 | 0 | 0 | PASS |
| LINE | <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-E8C1190C-A26C-484C-ADDD-DDF81666F69F> | 12 | 0 | 0 | PASS |
| MOVE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-47CE7325-84C0-4414-80A3-29DC98392709.htm> | 1 | 0 | 0 | PASS |
| PLINE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-11883C70-6435-4F80-8FB4-F6E933B8FD94.htm> | 5 | 0 | 0 | PASS |
| RECTANG | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-188B2DDA-6CD8-4D37-BF26-E6CF27C34C75.htm> | 4 | 0 | 0 | PASS |

## ARC

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-30ECFD30-A1D6-4D60-9DD1-B487603F6772.htm>

Retrieved: 2026-12-09 · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `arc.command` ARC starts the default three-point capture | “使用圆弧周线上的三个指定点绘制圆弧。第一个点 (1) 为起点。” | {"command":"ARC","toolKey":"draw.arc","points":0,"entityCountBefore":0} |
| PASS | `arc.prompt.start` The first prompt asks for the arc start point | “起点 … 指定圆弧的起点。” | {"command":"ARC","clicks":[],"promptText":"Arc\nSpecify start point of arc\n0 points \n Specify start point of arc","matchedPatterns":["start\\s+point\|指定圆弧的起点\|起点"]} |
| PASS | `arc.prompt.second` After the start point the prompt asks for the second point | “第二点 指定第二个点 (2)，它是圆弧周线上的一个点。” | {"command":"ARC","clicks":[[0.34,0.36]],"promptText":"Arc\nSpecify second point of arc\n1 points \n Specify second point of arc \n Specify second point of arc\n-204.800, 75.460 \n -204.800, 75.460","matchedPatterns":["second\\s+point\|第二点\|指定第二个点"]} |
| PASS | `arc.create` Three points create one arc | “端点 指定圆弧上的最后一个点 (3)。” | {"command":"ARC","toolKey":"draw.arc","pointsBeforeConfirm":3,"clicks":[[0.34,0.36],[0.64,0.48],[0.46,0.62]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `arc.preview.visible` The arc preview follows the third point | The reference figure shows the in-progress arc. | {"command":"ARC","firstPick":[0.34,0.36],"secondPick":[0.64,0.48],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":2858,"saturatedPixels":587,"redPixels":489,"redShare":0.833,"mean":{"r":178,"g":75,"b":75},"samples":[[158,65,65],[118,47,47],[207,89,89],[229,99,99],[248,108,108],[231,100,100],[210,90,90],[185,78,78],[155,64,64],[115,46,46],[113,45,45],[154,64,64]],"minChangedPixels":20}} |

## CIRCLE

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-C60B6D5D-AAEB-420F-917F-6E6B47E92F48>

Retrieved: 2026-12-09 · 12/12 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `circle.command` CIRCLE starts the default centre-radius capture | “圆心 … 基于圆心和半径或直径值创建圆。” | {"command":"CIRCLE","toolKey":"draw.circle","points":0,"entityCountBefore":0} |
| PASS | `circle.prompt.center` The first prompt asks for the centre point | “圆心 … 指定圆心” is the default method's first prompt. | {"command":"CIRCLE","clicks":[],"promptText":"Circle\nSpecify center point or [3P/2P/Ttr (tan tan radius)]\n0 points \n Specify center point or [3P/2P/Ttr (tan tan radius)]","matchedPatterns":["specify\\s+(the\\s+)?cent(er\|re)\\s+point"]} |
| PASS | `circle.methods.advertised` The command prompt advertises the other creation methods | The reference lists 圆心/半径、3P、2P and Ttr (and Tan, Tan, Tan) as selectable methods; the active prompt must tell the user they exist. | {"command":"CIRCLE","promptText":"Circle\nSpecify center point or [3P/2P/Ttr (tan tan radius)]\n0 points \n Specify center point or [3P/2P/Ttr (tan tan radius)]","foundTokens":["3P","2P","Ttr"]} |
| PASS | `circle.method.3p` Typing 3P at the prompt starts the three-point method | “三点 (3P) … 基于圆周上的三点创建圆。” | {"command":"CIRCLE","option":"3P","baseToolKey":"draw.circle","toolKeyAfterOption":"draw.circle3p","pointsAfterOption":0} |
| PASS | `circle.method.2p` Typing 2P at the prompt starts the two-point (diameter) method | “两点（2P）… 基于直径上的两个端点创建圆。” | {"command":"CIRCLE","option":"2P","baseToolKey":"draw.circle","toolKeyAfterOption":"draw.circle2p","pointsAfterOption":0} |
| PASS | `circle.method.ttr` Typing Ttr at the prompt starts the tangent-tangent-radius method | “切点、切点、半径 … 基于指定半径和两个相切对象创建圆。” | {"command":"CIRCLE","option":"Ttr","baseToolKey":"draw.circle","toolKeyAfterOption":"draw.circlettr","pointsAfterOption":0} |
| PASS | `circle.prompt.diameter` The centre prompt offers a Diameter entry | “半径 … 直径 … 输入值，或指定第二个点。” The radius prompt must expose the diameter alternative. | {"command":"CIRCLE","clicks":[[0.45,0.45]],"promptText":"Circle\nSpecify radius or [Diameter]\n1 points \n Specify radius or [Diameter] \n Specify radius or [Diameter]\n-64.000, 26.950 \n -64.000, 26.950","matchedPatterns":["\\bdiameter\\b"]} |
| PASS | `circle.mode.3p` CIRCLE 3P creates a circle through three picked points | “三点 (3P) … 基于圆周上的三点创建圆。” | {"command":"CIRCLE 3P","toolKey":"draw.circle3p","pointsBeforeConfirm":3,"clicks":[[0.34,0.36],[0.64,0.48],[0.46,0.62]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `circle.mode.2p` CIRCLE 2P creates a circle from two diameter endpoints | “两点（2P）… 基于直径上的两个端点创建圆。” | {"command":"CIRCLE 2P","toolKey":"draw.circle2p","pointsBeforeConfirm":2,"clicks":[[0.34,0.42],[0.64,0.55]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `circle.mode.diameter` CIRCLE D creates a circle from a centre and a diameter point | “直径 … 输入值，或指定第二个点。” | {"command":"CIRCLE D","toolKey":"draw.circlediameter","pointsBeforeConfirm":2,"clicks":[[0.45,0.45],[0.62,0.55]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `circle.typed.radius` Typing a radius value at the radius prompt creates the circle | “半径 … 输入值” — a numeric value is an accepted radius entry. | {"command":"CIRCLE","clicks":[[0.45,0.45]],"pointsBeforeValue":1,"value":"2.5","toolAfterValue":null,"entityCountBefore":0,"entityCountAfter":1,"selectionRows":[{"key":"id","value":"1","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"handle","value":"none","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"type","value":"AcDbCircle","group":"entit... |
| PASS | `circle.preview.visible` A live circle preview is drawn while the radius point is pending | The reference figures show the in-progress circle following the cursor. | {"command":"CIRCLE","firstPick":[0.45,0.45],"secondPick":[0.65,0.55],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":5163,"saturatedPixels":2607,"redPixels":2182,"redShare":0.837,"mean":{"r":179,"g":75,"b":75},"samples":[[81,30,30],[219,94,94],[239,103,103],[225,97,97],[176,74,74],[94,36,36],[94,36,36],[176,74,74],[225,97,97],[239,103,103],[219,94,94],[85,32,32]],"minChangedPixels":20}} |

## DIMLINEAR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E908848F-4621-43D2-B377-FD3FBC2B8848.htm>

Retrieved: 2026-12-09 · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `dimlinear.command` DIMLINEAR starts its three-pick capture | “创建线性标注 … 第一条和第二条尺寸界线的原点 … 尺寸线位置”. | {"command":"DIMLINEAR","toolKey":"draw.dimlinear","points":0,"entityCountBefore":0} |
| PASS | `dimlinear.prompt.first` The first prompt asks for the first extension-line origin | “第一条和第二条尺寸界线的原点 … 提示输入第一条和第二條尺寸界线的原点。” | {"command":"DIMLINEAR","clicks":[],"promptText":"Linear dimension\nSpecify first extension line origin\n0 points \n Specify first extension line origin","matchedPatterns":["first\\s+extension\|第一条尺寸界线\|指定第一条"]} |
| PASS | `dimlinear.prompt.location` After two origins the prompt asks for the dimension-line location | “尺寸线位置 … 使用指定点定位尺寸线并且确定绘制尺寸界线的方向。” | {"command":"DIMLINEAR","clicks":[[0.3,0.34],[0.58,0.4]],"promptText":"Linear dimension\nSpecify dimension line location (horizontal or vertical)\n2 points \n Specify dimension line location (horizontal or vertical) \n Specify dimension line location (horizontal or vertical)\n102.400, 53.900 \n 102.400, 53.900","matchedPatterns":["dimension\\s+line\\s+location\|尺寸线位置\|指定尺寸线位置"]} |
| PASS | `dimlinear.create` Two origins and a location create one linear dimension | “尺寸线位置 … 使用指定点定位尺寸线并且确定绘制尺寸界线的方向。” | {"command":"DIMLINEAR","toolKey":"draw.dimlinear","pointsBeforeConfirm":3,"clicks":[[0.3,0.34],[0.58,0.4],[0.44,0.58]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":["post-commit state sync failed: Unsupported(\"unsupported-resources: fonts: 0 requested face(s), text_shaping=true; no font package was staged before this session started (text is drawn unshaped)\"... |
| PASS | `dimlinear.preview.visible` The dimension preview is drawn while the location is pending | The reference figure shows the in-progress dimension. | {"command":"DIMLINEAR","firstPick":[0.3,0.34],"secondPick":[0.58,0.4],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":3393,"saturatedPixels":534,"redPixels":444,"redShare":0.831,"mean":{"r":177,"g":75,"b":75},"samples":[[166,70,70],[148,61,61],[127,51,51],[100,39,39],[58,19,19],[200,85,85],[212,91,91],[224,96,96],[235,101,101],[245,106,106],[243,105,105],[233,100,100]],"minChangedPixels":20}} |

## ERASE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-040C580C-63A2-4C98-9964-4573EF8C9514.htm>

Retrieved: 2026-12-09 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `erase.preselected` ERASE removes a pre-selected object | “可以从图形中删除选定的对象。” | {"command":"ERASE","entityCountBefore":1,"selectionBefore":{"count":1,"empty":false,"rows":[{"key":"id","value":"1","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"handle","value":"none","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"type","value":"AcDbLine","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"l... |

## LINE

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-E8C1190C-A26C-484C-ADDD-DDF81666F69F>

Retrieved: 2026-12-09 · 12/12 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `line.command` LINE starts a line capture from the command line | “创建一系列连续的直线段。” The command prompt starts a line-segment capture. | {"command":"LINE","toolKey":"draw.line","points":0,"entityCountBefore":0} |
| PASS | `line.prompt.first` The first prompt asks for the first point | “指定第一个点” — the prompt names the starting point and accepts a click or coordinates. | {"command":"LINE","clicks":[],"promptText":"Line\nSpecify first point\nMore points accepted; press Enter to finish","matchedPatterns":["specify\\s+(the\\s+)?first\\s+point"]} |
| PASS | `line.prompt.next` The next prompt asks for the next point | “指定下一个点” — after the first point the prompt asks for the segment endpoint. | {"command":"LINE","clicks":[[0.32,0.34]],"promptText":"Line\nSpecify next point or [Close/Undo]\nMore points accepted; press Enter to finish \n Specify next point or [Close/Undo]\n-230.400, 86.240 \n Specify next point or [Close/Undo] \n -230.400, 86.240","matchedPatterns":["specify\\s+(the\\s+)?next\\s+point"]} |
| PASS | `line.options.close-undo` The next-point prompt offers Close and Undo | “闭合 … 连接第一个和最后一个线段” and “放弃 … 删除直线序列中最近创建的线段”. | {"command":"LINE","clicks":[[0.32,0.34]],"promptText":"Line\nSpecify next point or [Close/Undo]\nMore points accepted; press Enter to finish \n Specify next point or [Close/Undo]\n-230.400, 86.240 \n Specify next point or [Close/Undo] \n -230.400, 86.240","matchedPatterns":["\\bclose\\b","\\bundo\\b"]} |
| PASS | `line.statusbar.coordinate` The status bar shows the live world coordinate | Coordinate entry requires a live cursor coordinate; this check isolates the existing status-bar readout from the near-cursor dynamic input. | {"probes":[{"fx":0.32,"fy":0.36},{"fx":0.66,"fy":0.58}],"cursorWorld":[[-230.39999389648438,75.45999145507812,0],[204.79998779296875,-43.1199951171875,0]],"text":["-230.400, 75.460","204.800, -43.120"]} |
| PASS | `line.dynamic-input.coordinate` Dynamic input shows the coordinate next to the crosshair | “动态输入” repeats the active prompt and accepts coordinate/length/angle values near the crosshair. The status-bar readout is not this affordance. | {"command":"LINE","probes":[{"fx":0.34,"fy":0.4},{"fx":0.64,"fy":0.56}],"nearCursorLabels":[[{"text":"-204.800, 53.900","x":509.46875,"y":434.859375,"distance":86.5}],[{"text":"179.200, -32.340","x":893.46875,"y":521.09375,"distance":86.5}]],"statusbarCoords":["-204.800, 53.900","179.200, -32.340"],"maxDistance":180} |
| PASS | `line.coordinate.dynamic-input` With dynamic input on, #x,y is absolute and a bare x,y is relative | “如果动态输入已启用：依次键入井号 (#)、X 值和 Y 值 … 相对坐标是默认设置。” Example: #4.0,6.75 then 4.0,6.75. | {"command":"LINE","inputs":["#4.0,6.75","2,1"],"points":[1,2],"expectedPoints":[1,2],"entityCountBefore":0,"entityCountAfter":1,"confirm":true,"selectionRows":[{"key":"id","value":"1","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"handle","value":"none","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"type","value":"AcDbLine","group":"entity",... |
| PASS | `line.coordinate.command-line` With dynamic input off, x,y is absolute and @x,y is relative | “如果动态输入已禁用：依次键入 X 值、逗号和 Y 值 … @4.0,6.75。” Example: 4.0,6.75 then @2,1. | {"command":"LINE","inputs":["4.0,6.75","@2,1"],"points":[1,2],"expectedPoints":[1,2],"entityCountBefore":0,"entityCountAfter":1,"confirm":true,"selectionRows":[{"key":"id","value":"1","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"handle","value":"none","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"type","value":"AcDbLine","group":"entity",... |
| PASS | `line.option.close` C at the next-point prompt closes the line back to the start | “闭合 … 连接第一个和最后一个线段”. | {"command":"LINE","clicks":[[0.32,0.34],[0.54,0.42]],"input":"C","pointsBeforeOption":2,"toolAfterOption":null,"pointsAfterOption":null,"entityCountBefore":0,"entityCountAfter":2,"alerts":[]} |
| PASS | `line.option.undo` U at the next-point prompt removes the most recent segment | “放弃 … 删除直线序列中最近创建的线段”. | {"command":"LINE","clicks":[[0.32,0.34],[0.54,0.42]],"input":"U","pointsBeforeOption":2,"toolAfterOption":"draw.line","pointsAfterOption":1,"entityCountBefore":0,"entityCountAfter":0,"alerts":[]} |
| PASS | `line.preview.visible` A rubber-band preview is drawn while the next point is pending | The official figures show the in-progress segment following the cursor. | {"command":"LINE","firstPick":[0.34,0.36],"secondPick":[0.64,0.56],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":3344,"saturatedPixels":604,"redPixels":504,"redShare":0.834,"mean":{"r":178,"g":75,"b":75},"samples":[[236,102,102],[200,85,85],[154,64,64],[74,27,27],[110,43,43],[172,72,72],[213,91,91],[246,106,106],[221,95,95],[182,77,77],[127,51,51],[141,58,58]],"minChangedPixels":20}} |
| PASS | `line.preview.red` The LINE preview is red | The official LINE reference figure shows the preview segment in red; the user-facing reproduction reports it as magenta today. | {"command":"LINE","firstPick":[0.34,0.36],"secondPick":[0.64,0.56],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":3344,"saturatedPixels":604,"redPixels":504,"redShare":0.834,"mean":{"r":178,"g":75,"b":75},"samples":[[236,102,102],[200,85,85],[154,64,64],[74,27,27],[110,43,43],[172,72,72],[213,91,91],[246,106,106],[221,95,95],[182,77,77],[127,51,51],[141,58,58]],"minChangedPixels":20}} |

## MOVE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-47CE7325-84C0-4414-80A3-29DC98392709.htm>

Retrieved: 2026-12-09 · 1/1 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `move.preselected` MOVE translates a pre-selected object by two points | “基点 … 指定移动的起点。第二点 … 与第一个点结合，指定一个矢量，指示选定对象的移动距离和方向。” | {"command":"MOVE","entityCountBefore":1,"selectionBefore":{"count":1,"empty":false,"rows":[{"key":"id","value":"1","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"handle","value":"none","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"type","value":"AcDbLine","group":"entity","mixed":false,"editable":false,"kind":"text","options":[]},{"key":"la... |

## PLINE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-11883C70-6435-4F80-8FB4-F6E933B8FD94.htm>

Retrieved: 2026-12-09 · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `pline.command` PLINE starts a connected polyline capture | “创建二维多段线，它是由直线段和圆弧段组成的单个对象。” | {"command":"PLINE","toolKey":"draw.polyline","points":0,"entityCountBefore":0} |
| PASS | `pline.prompt.start` The first prompt asks for the start point | “指定起点 设置多段线的起点。” | {"command":"PLINE","clicks":[],"promptText":"Polyline\nSpecify start point\nMore points accepted; press Enter to finish","matchedPatterns":["start\\s+point\|指定起点\|起点"]} |
| PASS | `pline.prompt.next` The next prompt asks for the next point | “指定下一点 … 如果指定第二个点，则创建直线段。” | {"command":"PLINE","clicks":[[0.3,0.34]],"promptText":"Polyline\nSpecify next point (press Enter to finish)\nMore points accepted; press Enter to finish \n Specify next point (press Enter to finish)\n-256.000, 86.240 \n Specify next point (press Enter to finish) \n -256.000, 86.240","matchedPatterns":["next\\s+point\|下一点\|指定下一点"]} |
| PASS | `pline.create` Three picks and Enter create one connected polyline | “按 Enter 键结束命令，或选择闭合以将多段线闭合到其原始起点。” | {"command":"PLINE","toolKey":"draw.polyline","pointsBeforeConfirm":3,"clicks":[[0.3,0.34],[0.54,0.42],[0.6,0.62]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `pline.preview.visible` The polyline preview follows the next point | The reference figure shows the in-progress connected segments. | {"command":"PLINE","firstPick":[0.3,0.34],"secondPick":[0.54,0.42],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":3580,"saturatedPixels":435,"redPixels":363,"redShare":0.834,"mean":{"r":177,"g":75,"b":75},"samples":[[141,58,58],[103,40,40],[216,93,93],[234,101,101],[249,108,108],[233,100,100],[215,92,92],[196,83,83],[173,73,73],[145,60,60],[109,43,43],[106,42,42]],"minChangedPixels":20}} |

## RECTANG

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-188B2DDA-6CD8-4D37-BF26-E6CF27C34C75.htm>

Retrieved: 2026-12-09 · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Requirement | Official-document basis | Observed |
| --- | --- | --- | --- |
| PASS | `rectang.command` RECTANG starts a rectangular-polyline capture | “创建矩形多段线 … 指定第一个角点”. | {"command":"RECTANG","toolKey":"draw.rectang","points":0,"entityCountBefore":0} |
| PASS | `rectang.prompt.first` The first prompt asks for the first corner | “指定第一个角点或 [倒角(C)/标高(E)/圆角(F)/厚度(T)/宽度(W)]”. | {"command":"RECTANG","clicks":[],"promptText":"Rectangle\nSpecify first corner point or [Chamfer/Elevation/Fillet/Thickness/Width]\n0 points \n Specify first corner point or [Chamfer/Elevation/Fillet/Thickness/Width]","matchedPatterns":["first\\s+corner\|指定第一个角点\|第一个角点"]} |
| PASS | `rectang.create` Two diagonal corners create one rectangular polyline | “另一个角点 使用指定的点作为对角点创建矩形。” | {"command":"RECTANG","toolKey":"draw.rectang","pointsBeforeConfirm":2,"clicks":[[0.3,0.34],[0.62,0.56]],"confirmEndedTool":true,"entityCountBefore":0,"entityCountAfter":1,"toolAfterConfirm":null,"alerts":[]} |
| PASS | `rectang.preview.visible` The rectangle preview follows the second corner | The reference figure shows the in-progress rectangle between the two corners. | {"command":"RECTANG","firstPick":[0.3,0.34],"secondPick":[0.62,0.56],"analysis":{"ok":true,"width":1280,"height":539,"changedPixels":4071,"saturatedPixels":1773,"redPixels":1695,"redShare":0.956,"mean":{"r":178,"g":75,"b":75},"samples":[[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54],[134,54,54]],"minChangedPixels":20}} |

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

