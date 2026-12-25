# 机械设计域 UI 复刻第 29 轮验收（2026-12-25）

本轮落地：Task Pane 页签在自定义对话框中支持 HTML5 拖动重排并持久化顺序（v2 schema）；
View 菜单新增“视图工具栏”整体显示/隐藏（官方 Heads-Up 整体开关语义），隐藏时 Confirmation
Corner 仍独立渲染。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `3159166c7` | Task Pane 拖动重排：`taskpane-tabs-store` 写 v2 `{version:2,hidden,order}`（兼容 v1 hidden-only；未知/重复/缺失 order 回退默认并保留 hidden；全隐藏回退；`moveTaskPaneTab(id,beforeId|null)`、`taskPaneTabOrderSnapshot`）；rail 按 order 过滤 hidden 渲染；`TaskPaneTabsDialog` 8 行可拖动（dragstart/dragover/dragleave/drop/dragend、dataTransfer、上/下半区、拖拽态/放置线、防 checkbox 误触）；CSS 拖拽态；无新命令/IPC；新增 i18n 无 |
| `d95b80d7b` | View 菜单“视图工具栏”整体开关：`headsup-visible-store` session visible 默认 true；`SHELL_ACTIONS.headsupToolbar` + shell-value toggle；VIEW_DISPLAY 在 task_pane 后新增 `mechanical.menu.headsup_toolbar`（label `mechanical.headsup.label`、icon view、action）；menu checked 跟随；DomainMenuBar 机械订阅；HeadsUpToolbar gate；Help Center 真实条目 151→152（新增 action）；无新 CAD 命令/IPC/存储/i18n key |
| `fb7fa7702` | 修正：隐藏 Heads-up 工具栏只隐藏 13 项 toolbar 与三个 portal 菜单，`MechanicalConfirmationCorner` 保持独立门控渲染；非机械/无文档整组件门控保持 |
| `af21de3b0` | 修正真实宿主 bug：`useSyncExternalStore` 的 `headsupVisibleSnapshot` 是 `{visible}` 对象，truthy 导致工具栏永远显示；新增布尔 selector `headsupToolbarVisible()`，component 使用 boolean；测试防回归 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r29-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Task Pane 拖动重排**：自定义任务窗格对话框中 8 行均可拖动（`draggable=true`），
  拖动第一项 `视图调色板` 放到 `诊断` 之后，rows 顺序变为
  `appearance, properties, parameters, fileinfo, options, action_recorder, diagnostics, view_palette`，
  并写入 localStorage v2：
  `{"version":2,"hidden":[],"order":["appearance","properties","parameters","fileinfo","options","action_recorder","diagnostics","view_palette"]}`；
  拖动过程中目标行 `is-drop-after` 样式可见；未被勾选状态误触。
- **Heads-up 整体开关**：View > 显示 → `视图工具栏` 为 `menuitemcheckbox`，初始
  checked=true；点击后 checked=false 且 `.sw-headsup[role=toolbar]` 从 DOM 移除（count=0），
  再次点击恢复 count=1；Confirmation Corner 独立渲染（源/测试断言，Corner 自身门控）。
- **修复验证**：此前真实宿主探针发现隐藏后仍 count=1/可见宽 395（对象 truthy bug）；
  修为 boolean selector 后复测 afterCount=0、rowChecked=false、restored=1。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5746 passed / 0 failed（含 tsc 多 tsconfig；第 28 轮 5725，本轮 +21）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-WmxiY2jy.css 769.04 kB
  dist/assets/index-CwjE9cyA.js 4,512.36 kB
python3 scripts/check-i18n.py       PASS: 10614 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6868 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.95s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 18 --timeout 80`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r29-2026-12-25/`。

- **Heads-up 开关**（修复后）：
  - 初始 `视图工具栏` menuitemcheckbox checked=true；点击后 `.sw-headsup` count=0、
    afterHtml=null、rowChecked=false；再次点击 restored=1。
- **Task Pane 拖动重排**：
  - 8 rows 初始 order 为 `view_palette, appearance, properties, parameters, fileinfo,
    options, action_recorder, diagnostics`，`draggable` 均为 true；dragstart → dragover
    (目标下半区) → drop 后 order 为 `appearance, properties, parameters, fileinfo, options,
    action_recorder, diagnostics, view_palette`，目标行有 `is-drop-after`；localStorage
    写入 v2 order。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r29-2026-12-25/taskpane-drag-reordered-full.png`
    （拖动后重新排序的自定义任务窗格选项卡）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；拖动是合成 HTML5 DragEvent（未用真实鼠标指针手势）；
Task Pane 拖动只在自定义对话框中，不在右侧 rail 直接拖；Confirmation Corner 真实渲染在
无活动编辑时形态未测（源/单测）；Heads-up 开关为 session-only，不持久化；移动端/窄屏
行为未逐项测。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane 拖动重排仅在自定义对话框行上，未在 rail 直接拖；未实现 Default 页签、
   Task Pane 浮动/固定/调整大小。
2. Manager Pane 仍无拖动重排/Default（官方未明确要求拖动；不伪造）；
3. Heads-up 整体开关为 session-only；Heads-up 自身的按钮拖入/拖出/重排/自定义与
   Hide/Show Items/View Settings 的完整 flyout 自定义仍未实现。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
