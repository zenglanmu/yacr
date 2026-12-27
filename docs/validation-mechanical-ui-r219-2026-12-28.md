# 机械设计域 UI / 能力复刻第 219 轮：图纸符号截图观察的探针语法纠正（2026-12-28）

本轮无代码改动；主控用项目自带截图基础设施与隔离探针追查 r218 的“BALLOON/DATUMFEATURE 不可见”观察，确认是探针参数顺序错误，不是应用缺陷。能力计数保持 224、新命令 ID 保持 33/100、`.ymodel` minor 97、i18n 11079、file-size 7448。

## 1. 证据与结论

环境同前：`scripts/capture-full.sh`（CAD readback + WebKitGTK snapshot），Weston headless 1600×1000 + lavapipe 软件 Vulkan，内容区 1600×931，`YACR_PROBE_CAD_SCRIPT_FILE` 合成 IPC；输入 `/tmp/sw26-r94-a.ymodel`（3D 零件）。

| 证据 | 命令序列（`MAKEDRAWING` 后） | 读回 | 观察 |
|---|---|---|---|
| `docs/evidence/mechanical-ui-r219-2026-12-28/r219-balloon-datum.png/.log`（探针 `probe-r219-balloon-datum.js`） | `BALLOON 60 150 1`、`DATUMFEATURE 100 175 A` | 三条命令均 `accepted:true`；**`cad_status.error = drawing.datum_letter: a datum letter is 1..=2 ASCII uppercase letters/digits`**；`entityCount=24` | 说明 DATUMFEATURE 参数被拒；BALLOON 被按 `item=60, x=150, y=1` 解析（在图纸底缘） |
| `docs/evidence/mechanical-ui-r219-2026-12-28/r219-inside-corrected.png/.log`（探针 `probe-r219-inside-corrected.js`，逐步读 `status.error`） | `DRAWVIEW FRONT`、`BALLOON 1 60 150`、`DATUMFEATURE A 100 175`、`GEOMTOL 75 125 Flatness 0.05`、`SURFACEFINISH 140 160 Ra 3.2`、`HOLECALLOUT 150 100 Ø10 H7`、`DRAWNOTE 60 70 LEADER 150 135 Surface finish 3.2` | 全部 `ok` 且无 `statusError`；最终 `error=no error`；`entityCount=48`；`activeSpace={paper,1}` | A4 2D 图纸内：**气泡圆（内含 1）在 (60,150)、基准特征方框在 (100,175)、形位公差框 Flatness 0.05、表面粗糙度 Ra 3.2、孔标注 Ø10 H7、注释 Surface finish 3.2 + 引线** 均出现；1600×931 小字受软件光栅化影响（2400×1431 已在 r218 验证清晰） |

**结论**：
1. `BALLOON` 语法是 `BALLOON <item> <x> <y> [LEADER <tx> <ty>]`、`DATUMFEATURE` 语法是 `DATUMFEATURE <letter> <x> <y> [LEADER <tx> <ty>]`（id/letter 在前；`crates/cad-ui-core/src/session/drawing_arguments/symbols_argument.rs`）。r216/r217/r218 探针的 `BALLOON 60 150 1`（item=60、中心 (150,1) → 纸底边缘）与 `DATUMFEATURE 100 175 A`（被拒 `drawing.datum_letter`）是**探针写法错误**，不是应用缺陷；r218 的“BALLOON/DATUMFEATURE 不可见”观察关闭。
2. **`cad_command` 的 `{accepted:true}` 是解析前受理**；参数/语义错误在 `cad_status.error`。本轮探针已每步读 `status.error`（r216~r218 探针只在末尾读最终 error，容易漏掉中途失败）。后续探针应如此。
3. r216/r217 验证文档中沿用的 `BALLOON 60 215 1` / `DATUMFEATURE 100 260 A` 写法同属探针错误（坐标也在纸外），相关“注释在纸外/标题文字截断”的旧解释以 r217/r218/r219 为准：y 超界为探针放置错误、1600 小字截断为软件光栅化、BALLOON/DATUMFEATURE 未见为参数顺序错误；应用符号/图纸逻辑经 Rust 测试与正确语法截图均正常。

## 2. 验证

本轮无代码改动，未运行 cargo test/clippy/fmt/前端测试（沿用 r216 通过基线：cad-app 5307、cad-ui-core 1583、cad-domain 403、cad-db 608、cad-constraint 72、cad-connector-acadrust 712、cad-host 744；clippy 10 crate、fmt、门禁 i18n 11079 / file-size 7448 通过）。两次截图运行退出 0 并写出 PNG（软件渲染证据，非真实 GPU/像素/性能验收）。

## 3. 证据边界

截图均为 Weston headless + lavapipe（软件 Vulkan）+ WebKitGTK snapshot，`cad_capture_full` 合成，内容区 1600×931，页面内合成 IPC；不能推广为真实 GPU、真机、物理输入、像素 golden 或其它平台验收。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送。
