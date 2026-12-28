# 机械设计域 UI / 能力复刻第 245 轮验收（2026-12-28）

本轮无 lane（主控直接完成小范围 UI 润色 + 真实宿主证据）：View Palette 两个字段标签单行化，并用项目自带截图基础设施在真实 `native-below` 宿主里验证旋转输入。

## 1. 本轮改动与证据

| 提交 | 内容 |
|---|---|
| （本轮） | `apps/desktop-ui/src/domains/drawing/drawing-view-palette.css` 新增 `.drawing-view-palette .drawing-view-palette__scale > span { flex: 0 0 auto; white-space: nowrap; }`（标签不再折行；输入框仍 flex shrink 可编辑）；`apps/desktop-ui/test/drawing-view-palette.test.ts` 旋转样式测试追加该规则断言；`docs/evidence/mechanical-ui-r245-2026-12-28/`（force-add）含 `probe-r245-viewpalette-rotate.js`、`r245-viewpalette-rotate.log`、`r245-viewpalette-rotate.png`；本文件 + 台账/兼容性。 |

## 2. 本轮用户可见变化

- 视图调色板左侧托盘里的“视图比例”“旋转角度（度，可选）”标签保持单行显示，不再被挤成两行；比例输入
  仍为 1，旋转输入为空（显示为可选），可填任意有限角度后点视图按钮生成带旋转的视图。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)                     PASS 6761 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                PASS（含插件 bundle）
python3 scripts/check-i18n.py                        PASS 11097 keys, 2 catalogs
python3 scripts/check-file-size.py                   PASS 7492 files, limit 1000
python3 scripts/check-file-naming.py                 PASS
python3 scripts/check-command-docs.py                PASS 0 mismatches
python3 scripts/check-architecture.py                PASS 42 packages
```

真实宿主探针（`scripts/capture-full.sh --dwg .../drawing-mechanical.ymodel --out .../r245-viewpalette-rotate.png --at 20 --timeout 900 --no-build`，Weston headless 1600×1000，`YACR_PROBE_ALLOW_CPU_ADAPTER=1`，探针 `YACR_PROBE_CAD_SCRIPT_AT=8`/`READBACK=6`）：

```text
[probe] cad script: t=14s window.__yacr_cad_script -> {"label":".../drawing-mechanical.ymodel","paletteButton":true,"fields":[{"text":"视图比例","value":"1"},{"text":"旋转角度（度，可选）","value":""}],"rotationValueAfterEdit":"90","frontTile":true,"error":"no error","panelText":"标准视图\n视图比例\n\n旋转角度（度，可选）\n\n\n前视\n\n右视\n\n左视\n\n后视\n\n仰视\n\n等轴测\n\n二轴测\n\n三轴测\n\n标准三视图\n..."}
[probe] full capture: wrote=.../r245-viewpalette-rotate.png width=1600 height=931 bytes=128810
```

- 目视（read_image）确认：视图调色板 9 个 tile、两个输入框单行标签、旋转输入显示 90、前视图标题栏与图纸可见；探针点击“前视”（frontTile=true）后 `cad_status.error="no error"`。
- 说明：探针通过真实 WebView 的 synthetic IPC 执行（非真实鼠标）；首次 `--no-maximize` 在 960×600 下进入移动布局导致无 ribbon（未作为证据，重跑 maximized 后替换）；界面证据仅为 Wayland + 软件 Vulkan 有界环境下的布局/DOM 证据，不是真实 GPU/像素/性能验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建与真实宿主截图的布局/DOM 证据；不能推广为真实 GPU、真机、物理输入或其它平台验收。本轮无 Rust 改动，未运行 `cargo check/test/clippy`（沿用上一轮 `cad-app --lib` 5433 / `cad-ui-core --lib` 1612 等基线）；未运行 `cargo build -p app-linux`（`capture-full.sh` 内部 `cargo run` 完成调试二进制构建/运行）；未运行 web/wasm 构建、其它平台交叉编译、`cargo test --workspace --locked` 全量、全量 clippy。无新增命令名（新命令 ID 计数保持 **36/100**；能力计数保持 **249**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：截图仅证明 View Palette 面板中两个标签单行、旋转输入存在并可填 90、点击前视后宿主未报错；不证明旋转后视图几何的像素效果（旋转几何由 r238 的 `view_rotate.rs` 测试钉住；本轮点击时当前夹具可能已有额外视图，`drawing.view_limit` 之类结果未在探针中进一步读取）；CSS 规则只作用于 View Palette 的 `.drawing-view-palette__scale > span`；`drawing-view-palette.css` 156 行、`drawing-view-palette.test.ts` 334 行?（读实际）、`ViewPalette.tsx` 208 行；无渲染/像素/性能结论。
