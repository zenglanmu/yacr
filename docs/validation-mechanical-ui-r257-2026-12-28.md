# 机械设计域 UI / 证据第 257 轮验收（2026-12-28）

本轮无 lane（主控直接做真实宿主 DOM 探针，验证 Note 面板旋转角度输入与 `DRAWNOTE ANGLE` 的界面连通）；无代码改动。

## 1. 证据与结果

- 探针脚本：`docs/evidence/mechanical-ui-r257-2026-12-28/probe-r257-note-angle.js`
- 探针日志：`docs/evidence/mechanical-ui-r257-2026-12-28/r257-note-angle.log`
- 运行环境：Linux 原生 Wayland（Weston headless 1600×1000）、软件 Vulkan/CPU adapter（`YACR_PROBE_ALLOW_CPU_ADAPTER=1`）、`scripts/capture-full.sh --no-build` 起真实 `app-linux` 宿主打开 `docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel`；探针 `YACR_PROBE_CAD_SCRIPT_AT=8`、`READBACK=6`，通过真实 WebView 的 synthetic IPC 执行（非真实鼠标）。
- 交互路径：点击 Sheet 布局标签 → 工程图 ribbon → 更多管理器 → 图纸（drawing manager 面板组）→ 读取 `.drawing-note` 字段 → 填旋转角度 30 → 点击“添加注释”。
- 结果（探针 JSON）：`notePanel=true`；`fields=[{text:"X",value:"35"},{text:"Y",value:"200"},{text:"引线目标 X（可选）",value:""},{text:"引线目标 Y（可选）",value:""},{text:"文字",value:"ROUGH MACHINED FINISH"},{text:"文字高度（毫米，可选）",value:""},{text:"旋转角度（度，可选）",value:""},{text:"边框",type:"checkbox",value:"on"}]`；`angleValue="30"`；`addButton=true`；`panelText` 显示提示 `DRAWNOTE 35 200 ANGLE 30 ROUGH MACHINED FINISH`；`cad_status.error="no error"`。证明 r256 面板旋转角度输入组合出的命令含 `ANGLE 30` 且被真实宿主接受。

## 2. 截图尝试（未产出 PNG）

- 使用项目自带截图基础设施 `scripts/capture-full.sh`，在 `--at 20`、`22`、`24`、`32` 四次尝试中，宿主均以 `fullCapture.snapshot_stalled: the WebView painted no frame within 2400 ms ...` 拒绝写 PNG；该失败发生在展开 drawing manager（`图纸` 托盘多 section）/滚动后。此前 r245 的 View Palette 场景同基础设施可正常截图。按宿主拒绝语义，本轮**没有**写入截图，也不以旧 PNG 冒充；本轮证据仅为真实宿主 DOM 探针日志。
- 期间曾有一次临时 PNG 文件生成于旧日志（首个失败尝试），已删除；最终证据目录仅保留 `probe-r257-note-angle.js` 与 `r257-note-angle.log`。

## 3. 边界

- 本轮无 Rust/前端代码改动，未运行 cargo test/check/clippy/fmt（沿用 r255/r256 基线：`cad-app --lib` 5477、`cad-ui-core --lib` 1614、`npm test` 6763）；本轮以既有 r256 构建的 debug 二进制运行宿主探针（`--no-build` 下 cargo run 检测并编译当前源码）；无命令 ID/schema/minor/i18n 变更。
- 探针为 synthetic IPC（非真实鼠标）；环境为 Wayland + 软件 Vulkan 有界环境，仅 DOM/命令结果证据，不是真实 GPU/像素/性能/真机验收。
- 截图失败原因未进一步定位（可能与该托盘多 section 展开后的 WebView 帧提交/快照等待窗口有关）；记录为 NOT VERIFIED（截图缺失），不声称视觉验收。

```text
(cd apps/desktop-ui && npm test)  沿用 r256：6763 passed / 0 failed
python3 scripts/check-i18n.py     沿用 r256：11105 keys
```
