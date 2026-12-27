# 机械设计域 UI 级能力复刻第 217 轮：图纸空间截图探针隔离（2026-12-28）

本轮无代码 lane、无代码改动；主控用项目自带截图基础设施继续隔离 r216 截图观察，记录真实宿主软件渲染现象供后续修复。能力计数保持 224、新命令 ID 保持 33/100、`.ymodel` minor 97、i18n 11079、file-size 7448。

## 1. 本轮输入与探针

环境同 r216：`scripts/capture-full.sh`（CAD readback + WebKitGTK snapshot），Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931，`YACR_PROBE_CAD_SCRIPT_FILE` 驱动页面内合成 IPC（非 OS 键鼠），`YACR_PROBE_CAD_SCRIPT_AT=8`、`READBACK=4~5`、`--at 15~17`、`--no-build`；输入 `/tmp/sw26-r94-a.ymodel`（3D 零件）。

证据目录：`docs/evidence/mechanical-ui-r217-2026-12-28/`（17 文件：6 个探针脚本、5 组 png/log、1 个 corrected 注释探针 png/log）。

| 证据 | 探针（都在 `MAKEDRAWING` 后） | 读回 | 观察 |
|---|---|---|---|
| `r217-makedrawing-only.png/.log` | 无其它命令 | accepted；`documentKind=drawing`、`entityCount=22`、`activeSpace={paper,1}`、titleFields `YACR DRAWING`/`SHEET 1/1`/`SCALE 1:0.05` | A4 横向图纸 2D 可见；标题栏文字清晰正常；模型视口区域呈**白色实心矩形**（无投影线） |
| `r217-view-only.png/.log` | `DRAWVIEW FRONT` | 全部 accepted；`entityCount=28` | 标题栏文字正常；白色实心矩形仍在；图纸内多出投影视图轮廓线 |
| `r217-note-only.png/.log` | `DRAWNOTE 60 180 LEADER 95 205 Surface finish 3.2` | accepted；`entityCount=26` | 标题栏正常；注释位于 (60,180)，落在白色矩形范围内——画面**看不到注释文字**（白色矩形覆盖其上方），仅顶部可见引线箭头 |
| `r217-symbols-only.png/.log` | `BALLOON 60 215 1`、`DATUMFEATURE 100 260 A`、`GEOMTOL 75 245 Flatness 0.05`、`SURFACEFINISH 130 230 Ra 3.2`、`HOLECALLOUT 150 205 Ø10 H7`（y>210 在纸外，见下） | 全部 accepted；`entityCount=33` | 标题栏文字正常（此时尚无 8+ TEXT 在纸内？）；符号在纸外/顶部 |
| `r217-bom-only.png/.log` | `DRAWBOM` | `InvalidInput`；`entityCount=22` | 零件无 INSERT 块行（`DRAW BOM` 无行可写），预期拒绝且无写入 |
| `r217-annotations-inside.png/.log`（修正坐标） | `DRAWVIEW FRONT` + `BALLOON 60 150 1`、`DATUMFEATURE 100 175 A`、`GEOMTOL 75 125 Flatness 0.05`、`SURFACEFINISH 140 160 Ra 3.2`、`HOLECALLOUT 150 100 Ø10 H7`、`DRAWNOTE 60 70 LEADER 150 135 Surface finish 3.2`（全部在 A4 横向 297×210 内） | 全部 accepted；`error=no error`、`entityCount=43`、`activeSpace={paper,1}` | 图纸 2D 可见、注释位于纸内（气泡/基准框/引线/粗糙度/孔标注/注释可见）；**标题栏（YACR DRAWING / SHEET 1/1 / SCALE 1:0.05）与多数注释文字出现截断/错位**；白色实心矩形在此运行中不出现（黑色纸面） |

## 2. 本轮发现（如实记录，未在本轮修复）

1. **r216 探针放置错误**：r216 `probe-r216-drawing-annotations.js` 的注释 y 坐标 205..260 超出 A4 **横向**（297×210 mm）高度 210；这不是应用 bug。r217 已改用纸内坐标重截并保留 r216 原证据。
2. **多 TEXT 时文字渲染异常（疑点）**：MAKEDRAWING-only、DRAWVIEW-only、DRAWNOTE-only（仅 1 个额外 TEXT）时标题栏文字正常；5 符号 + 注释（8 个额外 TEXT）或 r216 全量命令时，标题栏与注释文字被截断/错位（如 `YACR DRAWING`→可见 `YACR DRAW`，`SHEET 1/1`→`SHEET 1:`，`SCALE 1:0.05`→末位缺失，`Flatness 0.05`/`Ø10 H7`/`Surface finish 3.2` 局部缺失）。可能原因：文本字形集容量/淘汰（text atlas）、文本裁剪矩形，或软件 Vulkan/WebKit 快照合成；**待下一轮排查**（可看 `cad-render-wgpu` 文本布局/atlas、`cad-ui-core` 文本图元生成与裁剪、`cad_capture_full` 合成）。
3. **白色实心矩形（疑点）**：部分运行（makedrawing-only/view-only/note-only）模型视口区域为白色实心矩形，覆盖了其上的纸面注释（note-only 的注释文字不可见）；另一些运行（inside-annotations）为正常黑色底。与视口背景绘制/排序或软件渲染合成有关；**待排查**。不排除与 r216 截图（修复后，annotations 缩放到看不清）是相关现象。

## 3. 验证

本轮无代码改动，未运行 cargo test/clippy/fmt/前端测试（沿用 r216 通过基线：cad-app 5307、cad-ui-core 1583、cad-domain 403、cad-db 608、cad-constraint 72、cad-connector-acadrust 712、cad-host 744；clippy 10 crate、fmt、门禁 i18n 11079 / file-size 7448 通过）。本轮仅新增证据文件与内部文档；`scripts/capture-full.sh` 运行 6 次全部退出 0 并写出 PNG（软件渲染证据，不是真实 GPU/像素/性能验收）。

## 4. 证据边界

截图均为 Weston headless + lavapipe（软件 Vulkan）+ WebKitGTK snapshot + `cad_capture_full`（CAD readback + WebView 合成），内容区 1600×931，页面内合成 IPC（非 OS 键鼠）；不能推广为真实 GPU、真机、物理输入、像素 golden 或其它平台验收。推测的“字形集容量/裁剪/视口绘制顺序”根因**尚未证实**，仅记录观察。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送。
