# 机械设计域 UI 复刻第 33 轮验收（2026-12-25）

本轮落地：Task Pane 增加固定/取消固定按钮（默认固定，保持旧行为）；未固定时点击
绘图画布自动折叠（忽略 Heads-up/Corner/对话框/菜单/ViewCube/输入等覆盖）；Manager Pane
当前 active 页签持久化到 localStorage，跨进程重启恢复。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `30b528cdc` | Task Pane pin：`taskpane-pin-store` session pinned 默认 true；rail 新增 pin 按钮（icon pin、aria-pressed、新 key `mechanical.taskpane.pin`/`unpin`、折叠时仍可用）；`taskpane-autocollapse` 纯分类/监听（仅 `.workspace__canvas` 的 pointerdown、非主键/覆盖忽略；pinned/collapsed/隐藏门控；自移除/幂等清理）；未固定画布点击 `setCollapsed(true)`；既有折叠/宽度/默认页签/顺序/自定义/拖拽/View 保持 |
| `b0aa4b247` | Manager active 持久化：`manager-store` 使用 `yacr.mechanical.managerActive` v1 `{version:1,active}`；hydrate/真实 id 集（4 primary + mates + `__drawing`）/坏数据/未知/空/抛错回退 `mechanical.tree`；set 变化写、重复不写、reset 清键；`storageOverride`/reload 测试 seam；无新命令/IPC/React/DOM import |
| `01b46ca5b`、`2f9bd00a7` | 修正 manager active 测试对实现形态/globalThis 的过窄断言；保留单 key、无 IPC/命令/React/DOM、其它 store 约束，未放宽 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r33-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Task Pane 固定**：pin 按钮初始 `aria-pressed=true`（固定）；点击后 false（未固定）。
  在未固定状态下点击 `.workspace__canvas` 的 pointerdown 后，Task Pane dock 变为
  `sw-taskpane-dock is-collapsed`；点击 rail toggle 可再次展开回
  `sw-taskpane-dock`。固定状态/点击覆盖（Heads-up、Corner、dialog、context menu、
  navdock、ViewCube、输入控件等）不自动折叠（分类器/单测覆盖）。
- **Manager active**：点击左管理器“显示管理器”后 active 为 `显示管理器`，存储
  `{"version":1,"active":"mechanical.display"}`；同一 profile 重启后（仅读取）
  active 仍为 `显示管理器`，DisplayManager 内容仍可见；hidden/显隐顺序不相关行为保持。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5835 passed / 0 failed（含 tsc 多 tsconfig；第 32 轮 5811，本轮 +24）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DCGElU5n.css 772.76 kB
  dist/assets/index-BrvgJtdP.js 4,524.17 kB
python3 scripts/check-i18n.py       PASS: 10618 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6889 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.73s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r33-2026-12-25/`。

- **Task Pane pin**：
  - pin 按钮存在，aria-pressed true→false；对 `.workspace__canvas` 派发 pointerdown 后
    dock class=`sw-taskpane-dock is-collapsed`；点击 `.sw-taskpane__toggle` 后恢复
    `sw-taskpane-dock`。
- **Manager active**（同一 profile 连续两次启动）：
  - Run 1：active=`显示管理器`，存储 v1 active=mechanical.display；
  - Run 2：存储仍在，active 仍 `显示管理器`，`.sw-display-manager` 存在。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r33-2026-12-25/taskpane-pin-collapsed-restored-full.png`
    （pin 探测后恢复的 Task Pane）
  - `docs/evidence/mechanical-ui-r33-2026-12-25/manager-active-after-restart-full.png`
    （重启后仍为显示管理器）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；pin 自动折叠是合成 pointerdown，未用真实指针/触摸；
覆盖列表以外的新 overlay 未穷举；pin 为 session-only，不持久化；Task Pane 浮动/
拖动标题栏仍缺；Manager active 为同一有界 profile 连续进程重启，非物理安装级重启。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane 浮动、拖动标题栏、未停靠再停靠未实现；pin 目前只控制“点击图形区是否
   自动折叠”，不持久化。
2. Manager Pane 仍无拖动重排/Default；active 持久化只覆盖当前选中页签，不影响
   隐藏/顺序已有设置。
3. Heads-up 内部按钮仍只做拖动重排，未做 drag in/out/自定义弹窗/隐藏单按钮；
   Manager Pane 仍只有 4 个真实管理器（无 DimXpertManager）。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
