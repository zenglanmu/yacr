# 机械设计域 UI 复刻第 46 轮验收（2026-12-25）

本轮落地：Task Pane 增加真实“最近文件”内容面板（额外功能，复用 host `cad_recent_files` /
`cad_open_recent` / `cad_set_recent_pinned` 既有 IPC，不伪造数据），Task Pane 真实入口
8→9；简化界面仍只显示 View Palette/Appearance 两个真实入口。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `08d9a28b5` | Task Pane 最近文件：`taskpane.ts` 新增 content `recent`（fileinfo 后、options 前，labelKey `mechanical.taskpane.recent`，icon open；总 9 项，simplified 仍 2）；`RecentFilesBody` 使用 `useRecentFiles` 真实读取 `cad_recent_files`，loading/unsupported/failed/empty/supported 状态，最多 10 行真实 displayName/location/openedAtMs/recentFileType/recentLastOpened，Open 调 `recent.open` 按 `shell.loading || !canOpen` 禁用；pin 复用 `recent.pin`/pinBusy；新机械域 CSS；MechanicalTaskPane 渲染该 body；i18n 仅新增 `mechanical.taskpane.recent`；无新 IPC/命令/存储 |
| `64bc46c14` | 修正旧 customize hydration 测试的可见计数（隐藏 2 项后 6→7，真实 9 项） |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r46-2026-12-25/` |

## 2. 本轮界面与行为变化

- Task Pane rail 真实入口：`视图调色板, 外观, 属性, 参数管理器, 文件信息, 最近文件, 选项,
  动作录制器, 诊断`（9 项）；简化界面仍 `视图调色板, 外观`（2 项）。
- 打开“最近文件”抽屉，body 显示 host 真实最近项：当前 fixture 为
  `/tmp/sw26-r46-a.ymodel`，location `/tmp`，类型 `YMODEL`，最后打开 `2026-12-25 15:46`；
  Open/pin 复用真实 recent 控制器并受 loading/canOpen/pinBusy 门控。
- 该 extra 入口不加入 Simplified allowed IDs，不改 Heads-up/Manager/DisplayManager。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5993 passed / 0 failed（含 tsc 多 tsconfig；第 45 轮 5986，本轮 +7）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-CEx-stHq.css 786.13 kB
  dist/assets/index-D_DYk4wf.js 4,553.31 kB
python3 scripts/check-i18n.py       PASS: 10625 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6940 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.89s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r46-2026-12-25/`。

- Entries 9 项且含 `最近文件`；点击后 drawerTitle=`最近文件`、`.sw-taskpane__recent` 存在；
  文本显示真实 fixture 文件 `/tmp/sw26-r46-a.ymodel /tmp YMODEL 2026-12-25 15:46`。
- 截图 `taskpane-recent-files-full.png`、日志 `capture-taskpane-recent.log`、探针
  `probe-taskpane-recent.js`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；真实点击 Open/pin/unsupported/error/empty 状态未在宿主
逐项测；recent list 真实 pin/open 往返未点验；额外 9 项入口不等于官方默认 8 项，仅作为
本构建额外功能；simplified 仍只 2 真实入口。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane “最近文件”是额外功能（host recent IPC 真实），官方默认 8 项/简化 4 项
   （3DEXPERIENCE/Design Library 等）仍缺真实内容；不伪造。
2. Simplified Interface 仍缺官方 3DEXPERIENCE/Design Library 真实内容页、Basic Assembly/
   Drawing Tools、View > Workspace 入口。
3. CommandManager/Context toolbar 自定义（Commands/Toolbars/Quick Access 位置等）未完整；
   Heads-up/Task Pane/Manager Pane 子集仍需真实指针/多平台/物理重启验收。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
