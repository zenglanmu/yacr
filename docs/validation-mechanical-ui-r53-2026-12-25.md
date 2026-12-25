# 机械设计域 UI 复刻第 53 轮验收（2026-12-25）

本轮落地：CommandManager Customize 对话框新增“工具栏”页签（部分官方 Toolbars 页）：
迁移 Real Context Toolbar 设置，并新增真实 Quick Access Toolbar 检查项；无新命令/IPC/存储。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `d9cf97170` | Customize Toolbars 页签：tablist 扩为 `CommandManager → Commands → Toolbars`（新 key `ribbon.customize_toolbars_tab` zh 工具栏/en Toolbars；默认仍 CommandManager）；Toolbars 页迁移原 CommandManager 页的 Context Toolbar 段落（store/`mechanical.context_toolbar.show_on_selection` 语义不变），新增 Quick Access Toolbar checkbox（`draw.kind.toolbar`，checked=`shell.toolbarVisible`，disabled=`shell.viewerMode`，点击 `shell.runCommand(shell.toolbarVisible ? '-TOOLBAR HIDE' : 'TOOLBAR')`，与 QatCustomizeMenu 同一真实路径）；原 CommandManager 页其余内容、Commands 搜索/Run/键盘/ARIA/focus/Escape/backdrop 保持；无新命令/IPC/storage/i18n（仅 1 tab key） |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r53-2026-12-25/` |

## 2. 本轮界面与行为变化

- Customize 对话框 tabs：`CommandManager（默认）/ 命令 / 工具栏`；工具栏页两个真实 checkbox：
  - `在选择时显示上下文工具栏`（原 Context Toolbar 设置，checked=true）；
  - `显示快速访问工具栏`（`draw.kind.toolbar`，checked=true，走真实 TOOLBAR/-TOOLBAR HIDE）。
- 无伪造项；Toolbars 页只纳入已有真实设置。Commands 页和 CommandManager 页行为未变；
  QAT 检查项与 QatCustomizeMenu 使用同一真实命令路径，不新增存储。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6025 passed / 0 failed（含 tsc 多 tsconfig；第 52 轮 6023，本轮 +2）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DhkrxNxd.css 791.28 kB
  dist/assets/index-BgzGYR-g.js 4,562.45 kB
python3 scripts/check-i18n.py       PASS: 10637 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6952 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.52s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r53-2026-12-25/`。

- 右键 CommandManager tab→`自定义 CommandManager...` 打开对话框：
  tabs=`CommandManager(selected=true), 命令(false), 工具栏(false)`；切“工具栏”后
  2 个真实 checkbox：`在选择时显示上下文工具栏`(checked=true,enabled)、
  `显示快速访问工具栏`(checked=true,enabled)；context/QAT 分区均存在。
- 截图 `customize-toolbars-tab-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；真实点击 QAT checkbox 后工具栏显隐、Context Toolbar
checkbox 后上下文工具栏隐藏、禁用/焦点状态未在宿主逐项点验；Toolbars 页只含
Context Toolbar + QAT 两项，其余官方 Toolbars 设置（Lock CommandManager、Quick Access
位置等）未实现/未伪造；Help Center 未变。

## 5. 与参考的剩余差距（下一轮候选）

1. Toolbars 页仅 2 个真实设置；官方 Reset to Defaults 分组、Lock CommandManager and
   toolbars、Quick Access Tools Show in Menu Bar/CommandManager 未实现（不伪造）。
2. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺；View > Workspace 子菜单已实现。
3. CommandManager 浮动/停靠、Toolbars 拖放、Context toolbar Quick Configurations/Mates
   与 Show in shortcut menu 未实现。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
