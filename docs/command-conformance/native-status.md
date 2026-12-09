# Native Wayland command conformance

> **Generated file.** Regenerate with `node scripts/command-conformance-native.cjs --update-status`.
> Real native Wayland host: Tauri/WebKitGTK shell + native `native-below` CAD session. The
> scenario is evaluated by the app's own `YACR_PROBE_CAD_SCRIPT_FILE` evidence driver and
> calls the production `cad_command`/`cad_status`/pointer-event paths. The pointer and key
> events are **synthetic DOM/IPC events, not a real mouse**. No system screenshot tool is used.
>
> Only Linux Wayland is covered. Windows, macOS and Android are **NOT RUN**.

- Generated: `2026-12-09T09:54:28.462Z`
- Carrier: native-below (Linux Wayland, real Tauri/WebKitGTK + native CAD session)
- Input: synthetic IPC/DOM pointer events through YACR_PROBE_CAD_SCRIPT_FILE (not a real mouse)
- Binary: `target/release/yacr`
- Fixture: `fixtures/dwg/synthetic-four-lines.dwg`

## Summary

| Command | Official reference | Pass | Fail | Blocked | Verdict |
| --- | --- | ---: | ---: | ---: | --- |
| ARC | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-30ECFD30-A1D6-4D60-9DD1-B487603F6772.htm> | 3 | 1 | 0 | PARTIAL |
| CIRCLE | <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-C60B6D5D-AAEB-420F-917F-6E6B47E92F48> | 4 | 5 | 0 | PARTIAL |
| DIMLINEAR | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-E908848F-4621-43D2-B377-FD3FBC2B8848.htm> | 4 | 0 | 0 | PASS |
| ERASE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-040C580C-63A2-4C98-9964-4573EF8C9514.htm> | 2 | 0 | 0 | PASS |
| LINE | <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-E8C1190C-A26C-484C-ADDD-DDF81666F69F> | 3 | 3 | 0 | PARTIAL |
| MOVE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-47CE7325-84C0-4414-80A3-29DC98392709.htm> | 3 | 0 | 0 | PASS |
| PLINE | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-11883C70-6435-4F80-8FB4-F6E933B8FD94.htm> | 3 | 2 | 0 | PARTIAL |
| RECTANG | <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-188B2DDA-6CD8-4D37-BF26-E6CF27C34C75.htm> | 3 | 1 | 0 | PARTIAL |

## ARC

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-30ECFD30-A1D6-4D60-9DD1-B487603F6772.htm>

Exit: stopped after read-back · 3/4 pass · 1 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `arc.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.arc"}] |
| FAIL | `arc.native.2` | [{"id":"promptContainsAny","ok":false,"observed":{"text":"圆弧\n0 个点\n—, —","found":[]}}] |
| PASS | `arc.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `arc.native.4` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":4,"after":5}}] |

### Gaps

#### FAIL `arc.native.2`

```json
{
  "assert": {
    "promptContainsAny": [
      "指定圆弧的起点",
      "起点",
      "start point"
    ]
  },
  "checks": [
    {
      "id": "promptContainsAny",
      "ok": false,
      "observed": {
        "text": "圆弧\n0 个点\n—, —",
        "found": []
      }
    }
  ]
}
```

## CIRCLE

Official reference: <https://help.autodesk.com/view/ACD/2024/CHS/?guid=GUID-C60B6D5D-AAEB-420F-917F-6E6B47E92F48>

Exit: stopped after read-back · 4/9 pass · 5 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `circle.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.circle"}] |
| FAIL | `circle.native.2` | [{"id":"promptContainsAny","ok":false,"observed":{"text":"圆\n0 个点\n—, —","found":[]}}] |
| FAIL | `circle.native.3` | [{"id":"promptContainsAny","ok":false,"observed":{"text":"圆\n0 个点\n—, —","found":[]}}] |
| FAIL | `circle.native.4` | [{"id":"promptContainsAny","ok":false,"observed":{"text":"圆\n0 个点\n—, —","found":[]}}] |
| FAIL | `circle.native.5` | [{"id":"promptContainsAny","ok":false,"observed":{"text":"圆\n0 个点\n—, —","found":[]}}] |
| PASS | `circle.native.6` | [{"id":"toolKey","ok":true,"observed":"draw.circle3p"}] |
| PASS | `circle.native.7` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":4,"after":5}}] |
| FAIL | `circle.native.8` | [{"id":"entityDeltaMin","ok":false,"observed":{"before":5,"after":5}}] |
| PASS | `circle.native.preview` | [{"id":"previewPixels","ok":true,"observed":{"width":1853,"height":1011,"colored":1204,"red":0,"magenta":997,"preview":997,"redShare":0,"mean":{"r":216,"g":156,"b":212},"samples":[[51,63,78],[51,63,78],[42,51,62],[49,58,67],[51,63,78],[51,63,78],[39,47,58],[46,55,65],[48,57,66],[33,41,52],[60,72,86],[60,72,86]]}}] |

### Gaps

#### FAIL `circle.native.2`

```json
{
  "assert": {
    "promptContainsAny": [
      "指定圆心",
      "Specify center point",
      "圆心"
    ]
  },
  "checks": [
    {
      "id": "promptContainsAny",
      "ok": false,
      "observed": {
        "text": "圆\n0 个点\n—, —",
        "found": []
      }
    }
  ]
}
```

#### FAIL `circle.native.3`

```json
{
  "assert": {
    "promptContainsAny": [
      "3P"
    ]
  },
  "checks": [
    {
      "id": "promptContainsAny",
      "ok": false,
      "observed": {
        "text": "圆\n0 个点\n—, —",
        "found": []
      }
    }
  ]
}
```

#### FAIL `circle.native.4`

```json
{
  "assert": {
    "promptContainsAny": [
      "2P"
    ]
  },
  "checks": [
    {
      "id": "promptContainsAny",
      "ok": false,
      "observed": {
        "text": "圆\n0 个点\n—, —",
        "found": []
      }
    }
  ]
}
```

#### FAIL `circle.native.5`

```json
{
  "assert": {
    "promptContainsAny": [
      "Ttr"
    ]
  },
  "checks": [
    {
      "id": "promptContainsAny",
      "ok": false,
      "observed": {
        "text": "圆\n0 个点\n—, —",
        "found": []
      }
    }
  ]
}
```

#### FAIL `circle.native.8`

```json
{
  "assert": {
    "entityDeltaMin": 1
  },
  "checks": [
    {
      "id": "entityDeltaMin",
      "ok": false,
      "observed": {
        "before": 5,
        "after": 5
      }
    }
  ]
}
```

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

Exit: stopped after read-back · 3/6 pass · 3 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `line.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.line"}] |
| FAIL | `line.native.2` | [{"id":"promptContainsAny","ok":false,"observed":{"text":"直线\n0 个点\n—, —","found":[]}}] |
| PASS | `line.native.3` | [{"id":"points","ok":true,"observed":1}] |
| FAIL | `line.native.4` | [{"id":"points","ok":false,"observed":1}] |
| PASS | `line.native.preview` | [{"id":"previewPixels","ok":true,"observed":{"width":1853,"height":1011,"colored":473,"red":0,"magenta":266,"preview":266,"redShare":0,"mean":{"r":165,"g":128,"b":171},"samples":[[51,63,78],[51,63,78],[42,51,62],[49,58,67],[51,63,78],[51,63,78],[39,47,58],[46,55,65],[48,57,66],[33,41,52],[60,72,86],[60,72,86]]}}] |
| FAIL | `line.native.preview.red` | [{"id":"redShare","ok":false,"observed":{"redShare":0,"red":0,"magenta":266,"mean":{"r":165,"g":128,"b":171}}}] |

### Gaps

#### FAIL `line.native.2`

```json
{
  "assert": {
    "promptContainsAny": [
      "指定第一个点",
      "Specify first point",
      "第一个点"
    ]
  },
  "checks": [
    {
      "id": "promptContainsAny",
      "ok": false,
      "observed": {
        "text": "直线\n0 个点\n—, —",
        "found": []
      }
    }
  ]
}
```

#### FAIL `line.native.4`

```json
{
  "assert": {
    "points": 2
  },
  "checks": [
    {
      "id": "points",
      "ok": false,
      "observed": 1
    }
  ]
}
```

#### FAIL `line.native.preview.red`

```json
{
  "checks": [
    {
      "id": "redShare",
      "ok": false,
      "observed": {
        "redShare": 0,
        "red": 0,
        "magenta": 266,
        "mean": {
          "r": 165,
          "g": 128,
          "b": 171
        }
      }
    }
  ]
}
```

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

Exit: stopped after read-back · 3/5 pass · 2 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `pline.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.polyline"}] |
| FAIL | `pline.native.2` | [{"id":"promptContainsAny","ok":false,"observed":{"text":"多段线\n可继续添加点，按回车结束\n—, —","found":[]}}] |
| PASS | `pline.native.3` | [{"id":"points","ok":true,"observed":1}] |
| FAIL | `pline.native.4` | [{"id":"promptContainsAny","ok":false,"observed":{"text":"多段线\n可继续添加点，按回车结束\n0.748, 0.743","found":[]}}] |
| PASS | `pline.native.5` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":4,"after":5}}] |

### Gaps

#### FAIL `pline.native.2`

```json
{
  "assert": {
    "promptContainsAny": [
      "指定起点",
      "起点",
      "start point"
    ]
  },
  "checks": [
    {
      "id": "promptContainsAny",
      "ok": false,
      "observed": {
        "text": "多段线\n可继续添加点，按回车结束\n—, —",
        "found": []
      }
    }
  ]
}
```

#### FAIL `pline.native.4`

```json
{
  "assert": {
    "promptContainsAny": [
      "指定下一点",
      "下一点",
      "next point"
    ]
  },
  "checks": [
    {
      "id": "promptContainsAny",
      "ok": false,
      "observed": {
        "text": "多段线\n可继续添加点，按回车结束\n0.748, 0.743",
        "found": []
      }
    }
  ]
}
```

## RECTANG

Official reference: <https://help.autodesk.com/cloudhelp/2024/CHS/AutoCAD-Core/files/GUID-188B2DDA-6CD8-4D37-BF26-E6CF27C34C75.htm>

Exit: stopped after read-back · 3/4 pass · 1 gap(s) · 0 blocked

| Status | Check | Assertions |
| --- | --- | --- |
| PASS | `rectang.native.1` | [{"id":"toolKey","ok":true,"observed":"draw.rectang"}] |
| FAIL | `rectang.native.2` | [{"id":"promptContainsAny","ok":false,"observed":{"text":"矩形\n0 个点\n—, —","found":[]}}] |
| PASS | `rectang.native.3` | [{"id":"points","ok":true,"observed":1}] |
| PASS | `rectang.native.4` | [{"id":"toolNull","ok":true,"observed":null},{"id":"entityDeltaMin","ok":true,"observed":{"before":4,"after":5}}] |

### Gaps

#### FAIL `rectang.native.2`

```json
{
  "assert": {
    "promptContainsAny": [
      "指定第一个角点",
      "第一个角点",
      "first corner"
    ]
  },
  "checks": [
    {
      "id": "promptContainsAny",
      "ok": false,
      "observed": {
        "text": "矩形\n0 个点\n—, —",
        "found": []
      }
    }
  ]
}
```

## Scope

- The app is launched under `GDK_BACKEND=wayland` with the `native-below` carrier; an
  X11/XWayland carrier is never substituted.
- Pointer clicks are `PointerEvent` dispatches on `.native-input`; commands are typed into
  the production `#cad-command` input. These are synthetic inputs, not OS-level events.
- The harness reads the host's own `cad_status` after every assertion; it does not invent
  an outcome. A crash or missing read-back is `BLOCKED`, never a pass.
- The catalog route smoke and the web deep specs are separate: see `catalog-status.md` and
  `status.md`.

