# 机械设计域 UI 复刻第 51 轮验收（2026-12-25）

本轮落地：View 菜单新增真实“工作区”子菜单，收拢 6 个既有工作区开关并追加真实
`TOOLBAR`（显示/隐藏快速访问工具栏）命令，形成官方 `View > Workspace > Simplified
Interface` 层级；View > 显示只保留纯显示 3 项。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `0ec7946e8` | `mechanical/menu.ts` 新增 `VIEW_WORKSPACE`（`mechanical.panel.workspace` zh 工作区/en Workspace，7 项成为真实子菜单）：移动现有 `clean/tray/command_manager/task_pane/headsup_toolbar/simplified_interface`（原顺序）并追加既有共享命令 `TOOLBAR`（label `draw.kind.toolbar`，icon app）；`VIEW_DISPLAY` 仅保留 VSCURRENT/projection/grid；`VIEW_WORKSPACE` 位于 Display 后、Standard view 前；i18n 仅新增 panel key；Help Center 从真实菜单自然新增 TOOLBAR（155→156，候选 122→123，可见 hint 41→42，缺失候选仍 114）；无新命令/IPC/storage |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r51-2026-12-25/` |

## 2. 本轮界面与行为变化

- View 根菜单 labels：`视觉样式（VSCURRENT）/投影/网格/工作区/标准视图/范围缩放/...`；
  `显示` 仅 3 个纯显示项；`工作区` 为 7 项子菜单（6 个移动开关 + `显示快速访问工具栏`），
  包含 `简化界面`，层级与官方 `View > Workspace > Simplified Interface` 一致。
- 移动项保留各自真实 id/action/command/label/icon/checked 语义；`TOOLBAR` 是既有共享命令，
  未新造命令；Help Center 真实增加 TOOLBAR 条目。
- 其它菜单/ribbon/Heads-up/Task Pane/DisplayManager 行为未改。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6023 passed / 0 failed（含 tsc 多 tsconfig；第 50 轮 6019，本轮 +4）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DhkrxNxd.css 791.28 kB
  dist/assets/index-DUOSsMmn.js 4,560.67 kB
python3 scripts/check-i18n.py       PASS: 10636 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6950 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.60s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r51-2026-12-25/`。

- View 根 labels 含 `工作区`；点击后 submenu labels 包含
  `全屏显示/显示/隐藏面板/显示/隐藏 CommandManager/显示/隐藏任务窗格/视图工具栏/简化界面/
  显示快速访问工具栏`；`simplified=true`。
- 截图 `view-workspace-submenu-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；真实鼠标 hover/子菜单定位/键盘子菜单导航/checked 样式
未在宿主逐项测；`显示快速访问工具栏` 点击后的 QAT 显隐未点验；Help Center 156 条/候选
123/hint 42 仅由测试与真实菜单派生；不声称官方像素差。

## 5. 与参考的剩余差距（下一轮候选）

1. View > Workspace 子菜单已出现；真实 3DEXPERIENCE/Design Library 内容仍仅简化 pending；
   Basic Assembly/Drawing Tools、官方更多 Workspace 项未实现。
2. CommandManager Commands 页为真实浏览器+Run；Toolbars/Quick Access 位置/Lock/拖放自定义未实现。
3. 任务窗格资源/最近文件为真实扩展；File Explorer/Forum/官方默认项无真实内容。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
