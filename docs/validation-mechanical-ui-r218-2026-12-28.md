# 机械设计域 UI / 能力复刻第 218 轮：高分辨率图纸文字渲染验证（2026-12-28）

本轮无代码改动；主控用项目自带截图基础设施在更高分辨率下重跑图纸内注释探针，纠正 r217 的“文字截断”疑点，并记录新的观察。能力计数保持 224、新命令 ID 保持 33/100、`.ymodel` minor 97、i18n 11079、file-size 7448。

## 1. 截图证据

环境：`scripts/capture-full.sh`（CAD readback + WebKitGTK snapshot），`weston --backend=headless --width=2400 --height=1500` + `YACR_PROBE_ALLOW_CPU_ADAPTER=1`（lavapipe 软件 Vulkan），内容区 **2400×1431**，`YACR_PROBE_CAD_SCRIPT_FILE` 驱动页面内合成 IPC（非 OS 键鼠），`AT=8`、`READBACK=5`，`--at 17 --no-build`；输入 `/tmp/sw26-r94-a.ymodel`（3D 零件）。
证据：`docs/evidence/mechanical-ui-r218-2026-12-28/r218-annotations-inside-2400.png/.log`、`probe-r218-inside-annotations-2400.js`（与 r217 `probe-r217-inside-annotations.js` 相同命令序列）。

探针命令：`MAKEDRAWING`、`DRAWVIEW FRONT`、`BALLOON 60 150 1`、`DATUMFEATURE 100 175 A`、`GEOMTOL 75 125 Flatness 0.05`、`SURFACEFINISH 140 160 Ra 3.2`、`HOLECALLOUT 150 100 Ø10 H7`、`DRAWNOTE 60 70 LEADER 150 135 Surface finish 3.2`（均在 A4 横向 297×210 内）；读回：全部 accepted、`error=no error`、`entityCount=43`、`activeSpace={paper,1}`、`documentKind=drawing`。

观察：
- **标题栏文字清晰正常**：`YACR DRAWING`、`SHEET 1/1`、`SCALE 1:0.05`（与 1600×931 下看到的截断/错位不同）。
- **注释文字清晰可读**：形位公差框内 `Flatness 0.05`、表面粗糙度 `Ra 3.2`（带短线）、孔标注 `Ø10 H7`（带引线）、注释 `Surface finish 3.2`（带引线与箭头）；图纸边框、投影视图轮廓（矩形/水平线）、标题栏分隔线均正常。
- 未见白色实心矩形（r217 中在 1600×931 下部分运行出现）。
- **未见到 `BALLOON` (60,150) 与 `DATUMFEATURE` (100,175) 的图元**（其命令 accepted、总 entityCount=43 含其图元计数；画面该区域为空黑）。

## 2. 结论

1. r217 记录的“多 TEXT 时标题栏/注释文字截断/错位”在 2400×1431 下消失 → **属于 1600×931 小字号下 SHX 笔画的软件光栅化取整/抗锯齿效果**，不是字形集容量、裁剪矩形或合成逻辑 bug；r216 截图中标题栏“截断”同理解释（r216 截图也是 1600×931 且命令序列在纸外/纸内混合）。不修改渲染逻辑。
2. 白色实心矩形仅 1600×931 的某些运行出现、2400 未出现：疑与窗口尺寸/首帧重绘时序或软件渲染路径相关，未证实。
3. **新观察（待查）**：`BALLOON`/`DATUMFEATURE` 纸面符号在该截图不可见（同批 `GEOMTOL`/`SURFACEFINISH`/`HOLECALLOUT`/`DRAWNOTE` 可见）；可能被模型视口裁剪/遮挡、绘制顺序、或 `paper_symbol_target` 坐标/图元类型相关，需下一轮结合 Rust 测试与探针隔离（单独只发 BALLOON/DATUMFEATURE 并读 entity 列表/是否在纸面范围）。

## 3. 验证

本轮无代码改动，未运行 cargo test/clippy/fmt/前端测试（沿用 r216 通过基线：cad-app 5307、cad-ui-core 1583、cad-domain 403、cad-db 608、cad-constraint 72、cad-connector-acadrust 712、cad-host 744；clippy 10 crate、fmt、门禁 i18n 11079 / file-size 7448 通过）。截图运行退出 0 并写出 PNG（软件渲染证据，不是真实 GPU/像素/性能验收）。

## 4. 证据边界

截图均为 Weston headless + lavapipe（软件 Vulkan）+ WebKitGTK snapshot，`cad_capture_full` 合成，内容区 2400×1431，页面内合成 IPC；不能推广为真实 GPU、真机、物理输入、像素 golden 或其它平台验收。16-entry point 的“BALLOON/DATUMFEATURE 不可见”为截图观察，根因未证实。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送。
