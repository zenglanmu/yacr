# Native Wayland command conformance

> **Generated file.** Regenerate with `node scripts/command-conformance-native.cjs --update-status`.
> Real native Wayland host: Tauri/WebKitGTK shell + native `native-below` CAD session. The
> scenario is evaluated by the app's own `YACR_PROBE_CAD_SCRIPT_FILE` evidence driver and
> calls the production `cad_command`/`cad_status`/pointer-event paths. The pointer and key
> events are **synthetic DOM/IPC events, not a real mouse**. No system screenshot tool is used.
>
> Only Linux Wayland is covered. Windows, macOS and Android are **NOT RUN**.

- Generated: `2026-12-09T14:33:51.150Z`
- Carrier: native-below (Linux Wayland, real Tauri/WebKitGTK + native CAD session)
- Input: synthetic IPC/DOM pointer events through YACR_PROBE_CAD_SCRIPT_FILE (not a real mouse)
- Binary: `target/release/yacr`
- Fixture: `fixtures/dwg/synthetic-four-lines.dwg`

## Summary

| Command | Official reference | Pass | Fail | Blocked | Verdict |
| --- | --- | ---: | ---: | ---: | --- |
| ARC | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-30ECFD30-A1D6-4D60-9DD1-B487603F6772.htm> | 4 | 0 | 0 | PASS |
| CIRCLE | <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-C60B6D5D-AAEB-420F-917F-6E6B47E92F48> | 9 | 0 | 0 | PASS |
| DIMLINEAR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E908848F-4621-43D2-B377-FD3FBC2B8848.htm> | 4 | 0 | 0 | PASS |
| ERASE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-040C580C-63A2-4C98-9964-4573EF8C9514.htm> | 2 | 0 | 0 | PASS |
| LINE | <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-E8C1190C-A26C-484C-ADDD-DDF81666F69F> | 6 | 0 | 0 | PASS |
| MOVE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-47CE7325-84C0-4414-80A3-29DC98392709.htm> | 3 | 0 | 0 | PASS |
| PLINE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-11883C70-6435-4F80-8FB4-F6E933B8FD94.htm> | 5 | 0 | 0 | PASS |
| RECTANG | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-188B2DDA-6CD8-4D37-BF26-E6CF27C34C75.htm> | 4 | 0 | 0 | PASS |

## ARC

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-30ECFD30-A1D6-4D60-9DD1-B487603F6772.htm>

Exit: stopped after read-back · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `arc.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.arc"}] |
| PASS | `arc.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"圆弧\n指定圆弧的起点\n0 个点\n指定圆弧的起点\n—, —","found":["指定圆弧的起点","起点"]}}] |
| PASS | `arc.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `arc.native.4` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":4,"after":5}}] |

## CIRCLE

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-C60B6D5D-AAEB-420F-917F-6E6B47E92F48>

Exit: stopped after read-back · 9/9 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `circle.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.circle"}] |
| PASS | `circle.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"圆\n指定圆心或 [三点(3P)/两点(2P)/切点、切点、半径(Ttr)]\n0 个点\n指定圆心或 [三点(3P)/两点(2P)/切点、切点、半径(Ttr)]\n—, —","found":["指定圆心","圆心"]}}] |
| PASS | `circle.native.3` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"圆\n指定圆心或 [三点(3P)/两点(2P)/切点、切点、半径(Ttr)]\n0 个点\n指定圆心或 [三点(3P)/两点(2P)/切点、切点、半径(Ttr)]\n—, —","found":["3P"]}}] |
| PASS | `circle.native.4` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"圆\n指定圆心或 [三点(3P)/两点(2P)/切点、切点、半径(Ttr)]\n0 个点\n指定圆心或 [三点(3P)/两点(2P)/切点、切点、半径(Ttr)]\n—, —","found":["2P"]}}] |
| PASS | `circle.native.5` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"圆\n指定圆心或 [三点(3P)/两点(2P)/切点、切点、半径(Ttr)]\n0 个点\n指定圆心或 [三点(3P)/两点(2P)/切点、切点、半径(Ttr)]\n—, —","found":["Ttr"]}}] |
| PASS | `circle.native.6` | [{"id":"toolKey","ok":true,"observed":"draw.circle3p"}] |
| PASS | `circle.native.7` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":4,"after":5}}] |
| PASS | `circle.native.8` | [{"id":"entityDeltaMin","ok":true,"observed":{"before":5,"after":6}}] |
| PASS | `circle.native.preview` | [{"id":"previewPixels","ok":true,"observed":{"width":1853,"height":1011,"colored":1984,"red":1777,"magenta":0,"preview":1777,"redShare":1,"mean":{"r":230,"g":144,"b":145},"samples":[[51,63,78],[51,63,78],[42,51,62],[49,58,67],[51,63,78],[51,63,78],[39,47,58],[46,55,65],[48,57,66],[33,41,52],[60,72,86],[60,72,86]]}}] |

## DIMLINEAR

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E908848F-4621-43D2-B377-FD3FBC2B8848.htm>

Exit: stopped after read-back · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `dimlinear.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.dimlinear"}] |
| PASS | `dimlinear.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"线性标注\n指定第一条尺寸界线原点\n0 个点\n指定第一条尺寸界线原点\n—, —","found":["第一条尺寸界线","指定第一条"]}}] |
| PASS | `dimlinear.native.3` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"线性标注\n指定尺寸线位置（水平或垂直）\n2 个点\n指定尺寸线位置（水平或垂直）\n1.801, 0.652","found":["尺寸线位置","指定尺寸线位置"]}}] |
| PASS | `dimlinear.native.4` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":4,"after":5}}] |

## ERASE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-040C580C-63A2-4C98-9964-4573EF8C9514.htm>

Exit: stopped after read-back · 2/2 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `erase.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `erase.native.2` | [{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":0}},{"id":"selectionCount","ok":true,"observed":0}] |

## LINE

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-E8C1190C-A26C-484C-ADDD-DDF81666F69F>

Exit: stopped after read-back · 6/6 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `line.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.line"}] |
| PASS | `line.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"直线\n指定第一个点\n可继续添加点，按回车结束\n指定第一个点\n—, —","found":["指定第一个点","第一个点"]}}] |
| PASS | `line.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `line.native.4` | [{"id":"points","ok":true,"observed":2}] |
| PASS | `line.native.preview` | [{"id":"previewPixels","ok":true,"observed":{"width":1853,"height":1011,"colored":688,"red":481,"magenta":0,"preview":481,"redShare":1,"mean":{"r":192,"g":127,"b":132},"samples":[[51,63,78],[51,63,78],[42,51,62],[49,58,67],[51,63,78],[51,63,78],[39,47,58],[46,55,65],[48,57,66],[33,41,52],[60,72,86],[60,72,86]]}}] |
| PASS | `line.native.preview.red` | [{"id":"redShare","ok":true,"observed":{"redShare":1,"red":481,"magenta":0,"mean":{"r":192,"g":127,"b":132}}}] |

## MOVE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-47CE7325-84C0-4414-80A3-29DC98392709.htm>

Exit: stopped after read-back · 3/3 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `move.native.1` | [{"id":"selectionCount","ok":true,"observed":1}] |
| PASS | `move.native.2` | [{"id":"toolKey","ok":true,"observed":"draw.move"}] |
| PASS | `move.native.3` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaExact","ok":true,"observed":{"before":1,"after":1}},{"id":"selectionRowChangedFrom","ok":true,"observed":{"before":"-370.599976, 120.000000, 0.000000","after":"55.590026, 29.999994, 0.000000"}}] |

## PLINE

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-11883C70-6435-4F80-8FB4-F6E933B8FD94.htm>

Exit: stopped after read-back · 5/5 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `pline.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.polyline"}] |
| PASS | `pline.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"多段线\n指定起点\n可继续添加点，按回车结束\n指定起点\n—, —","found":["指定起点","起点"]}}] |
| PASS | `pline.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `pline.native.4` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"多段线\n指定下一点（按回车结束）\n可继续添加点，按回车结束\n指定下一点（按回车结束）\n0.748, 0.743","found":["指定下一点","下一点"]}}] |
| PASS | `pline.native.5` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":4,"after":5}}] |

## RECTANG

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-188B2DDA-6CD8-4D37-BF26-E6CF27C34C75.htm>

Exit: stopped after read-back · 4/4 pass · 0 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `rectang.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.rectang"}] |
| PASS | `rectang.native.2` | [{"id":"promptContainsAny","ok":true,"observed":{"text":"矩形\n指定第一个角点或 [倒角(C)/标高(E)/圆角(F)/厚度(T)/宽度(W)]\n0 个点\n指定第一个角点或 [倒角(C)/标高(E)/圆角(F)/厚度(T)/宽度(W)]\n—, —","found":["指定第一个角点","第一个角点"]}}] |
| PASS | `rectang.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `rectang.native.4` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":4,"after":5}}] |

## Scope

- The app is launched under `GDK_BACKEND=wayland` with the `native-below` carrier; an
  X11/XWayland carrier is never substituted.
- Pointer clicks are `PointerEvent` dispatches on `.native-input`; commands are typed into
  the production `#cad-command` input. These are synthetic inputs, not OS-level events.
- The harness reads the host's own `cad_status` after every assertion; it does not invent
  an outcome. A crash or missing read-back is `BLOCKED`, never a pass.
- The catalog route smoke and the web deep specs are separate: see `catalog-status.md` and
  `status.md`.

