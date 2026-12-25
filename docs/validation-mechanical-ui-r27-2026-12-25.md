# 机械设计域 UI 复刻第 27 轮验收（2026-12-25）

本轮按官方参考补齐两个层级的页签自定义：

- Manager Pane（左侧管理器）：右键页签 → 自定义… → `Customize Manager Pane Tabs` 复选弹窗。
- Task Pane（右侧任务窗格）：右键页签/抽屉标题 → 自定义… → `Customize Task Pane Tabs` 复选弹窗。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `7fbd3cf50` | Task Pane 页签自定义：`taskpane-tabs-store` session hidden set（默认 8 项全可见、至少留 1 项、隐藏当前内容关闭抽屉）；`MechanicalTaskPane` 只渲染可见项，右键任一页签/抽屉标题弹 shared ContextMenu 单项“自定义…”；`TaskPaneTabsDialog` 8 项真实复选框、最后可见项禁用、role/aria/焦点/Escape/backdrop/关闭；新增 `mechanical.taskpane.customize` 与 `customize_tabs` 两 key；无持久化 |
| `a0ca4c8dc` | Manager Pane 页签自定义：新增 `manager-tabs.ts`（4 个真实主管理器 FeatureManager/PropertyManager/ConfigurationManager/DisplayManager；不伪造 DimXpertManager）与 `manager-tabs-store`（隐藏集合、至少留 1、隐藏 active 时切首个可见 primary；secondary 不抢占）；DomainTray primary 由数据/可见性渲染，右键主页签弹 shared ContextMenu 单项“自定义…”；`ManagerPaneTabsDialog` 4 项复选框、关闭/焦点/aria；新增 `mechanical.manager.customize` 与 `customize_tabs` 两 key |
| `7c6d6b6d8` | manager 子轮验证文档 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r27-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Manager Pane**：左侧管理器页签右键出现“自定义…”菜单，点击打开“自定义管理器窗格选项卡”；
  4 行真实复选框，取消勾选 ConfigurationManager 后该页签即时消失，剩下
  FeatureManager / PropertyManager / 显示管理器；最后一项不可隐藏；隐藏当前激活页签会切到
  首个可见主管理器；secondary/More/drawing 面板行为保持。
- **Task Pane**：右侧任务窗格页签右键/抽屉标题右键出现“自定义…”菜单，点击打开
  “自定义任务窗格选项卡”；8 行真实入口（视图调色板/外观/属性/参数管理器/文件信息/选项/
  动作录制器/诊断）；取消“诊断”后 rail 即时变为 7 项；最后一项不可隐藏；隐藏当前打开内容
  会关闭抽屉；session 级，不持久化。
- 两者均沿用 shared ContextMenu（Escape/Tab 关闭恢复焦点）、role=dialog/aria-modal、
  关闭按钮与 backdrop；无新 CAD 命令/IPC/存储。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5711 passed / 0 failed（含 tsc 多 tsconfig；第 26 轮 5686，本轮 +25）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DzI0RM41.css 768.32 kB
  dist/assets/index-Bif5B_yl.js 4,507.64 kB
python3 scripts/check-i18n.py       PASS: 10614 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6862 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.82s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r27-2026-12-25/`。

- **Manager Pane**：
  - 右键 FeatureManager 页签菜单仅 `自定义…`；点击后 dialog title `自定义管理器窗格选项卡`；
    4 项 `FeatureManager/PropertyManager/ConfigurationManager/显示管理器` 初始全勾选；
    取消 ConfigurationManager 后 `.sw-tray__tab` 为 `FeatureManager/PropertyManager/显示管理器`，
    复选框 checked=false。
- **Task Pane**：
  - 右键任一页签菜单仅 `自定义…`；dialog title `自定义任务窗格选项卡`；
    8 项全部 checked；取消“诊断”后 `.sw-taskpane__entries .sw-taskpane__button` 为 7 项，
    诊断 checked=false。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r27-2026-12-25/manager-pane-tabs-dialog-full.png`
    （自定义管理器窗格选项卡，ConfigurationManager 未勾选，3 个页签）
  - `docs/evidence/mechanical-ui-r27-2026-12-25/taskpane-tabs-dialog-full.png`
    （自定义任务窗格选项卡，8 项入口）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；弹窗在窄窗口/深色主题/键盘 Tab 循环/Escape/backdrop
焦点完整路径未在真实宿主逐项测（单测/源码覆盖）；Task Pane 自定义不持久化（官方说明跨重启
保留，本轮为 session，记录为差距）；未做拖动页签重排/Default 页签/浮动/固定；Manager Pane
无 DimXpertManager（真实不存在，未伪造）。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane 自定义为 session 级，不持久化；未实现拖动重排、Default 按钮设默认页签、
   Task Pane 浮动/固定/调整大小等 §8.4 行为。
2. Manager Pane 只有 4 个真实管理器（无 DimXpertManager）；无拖动重排/Default；只支持
   至少一个可见；未做右键菜单“Customize”之外的官方扩展项。
3. 两个弹窗样式/遮挡/焦点路径需真机/多主题验收；当前仅有软件渲染/合成测试。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
