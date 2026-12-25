# 机械设计域 UI 复刻第 52 轮验收（2026-12-25）

本轮落地：Heads-up View Settings flyout 增加真实 Shadows/Fog 开关：通过既有
`cad_display` 读取当前状态，按状态派发真实 `SHADOWS ON|OFF` / `FOG ON|OFF` 命令，
无新命令/IPC/存储/key。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `a42b39b68` | View Settings 扩为 4 行（Grid → UCSICON → Shadows → Fog）：新稳定 id `headsup.shadows`/`headsup.fog`，label 复用 `concept.panel.shadows`/`concept.panel.fog`，icon sun/view；helper 接收真实 `DisplayAnswer | null`，checked 取真实 enabled，command 按当前状态取反 `SHADOWS ON/OFF`、`FOG ON/OFF`；无 display 时 command=null/enabled=false/checked=undefined，不猜测；HeadsUpToolbar 用既有 `readDisplay(invoke)` 读取 cad_display（随 documentLabel/entityCount/commandLog 变化刷新，无轮询/写盘），菜单/齿轮/点击均走共享 ContextMenu + shell.canCommand + shell.runCommand；无新命令/IPC/storage/i18n |
| `fca48a07d` | 主控测试报错后派发修正：`display(false,true)` 下 Fog 已开启应接受 `FOG OFF`，原测试误期望 `FOG ON` |
| `ddaa1767f` | 旧 orientation IPC 测试改为允许且仅允许 `readDisplay(invoke)` 这一 sanctioned 读取，继续禁止 storage/其它 invoke/cad_command/网络等 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r52-2026-12-25/` |

## 2. 本轮界面与行为变化

- Heads-up 齿轮“视图设置”菜单 4 行：
  `网格`、`UCS 图标（UCSICON）`、`阴影`、`雾`；当前 fixture 四项 checked=false、
  disabled=false（真实 cad_display 状态）。
- 阴影/雾行按真实 enabled 取反派发 `SHADOWS OFF/ON`、`FOG OFF/ON`；状态未知/无文档时
  行 disabled 且 checked undefined；admission 仍由真实 `shell.canCommand` 决定。
- 原有 Grid/UCSICON 行/命令/checked 语义保持；共享菜单单派发路径不变。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6023 passed / 0 failed（含 tsc 多 tsconfig；第 51 轮 6023，本轮新增断言并入既有文件，计数持平）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DhkrxNxd.css 791.28 kB
  dist/assets/index-BW3potTq.js 4,561.58 kB
python3 scripts/check-i18n.py       PASS: 10636 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6951 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.08s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r52-2026-12-25/`。

- 点击 Heads-up gear（title=`视图设置`）后菜单 4 项：
  `网格(checked=false,enabled)`、`UCS 图标（UCSICON）(false,enabled)`、
  `阴影(false,enabled)`、`雾(false,enabled)`。
- 截图 `viewsettings-shadows-fog-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；真实点击 Shadows/Fog 后命令执行、渲染变化、勾选/禁用状态
与跨文档刷新未在宿主点验；`readDisplay` 失败/无文档/disabled 状态仅单测/模型契约；
该四行不是官方全部 View Settings 项，只实现已有真实状态/命令的两项。

## 5. 与参考的剩余差距（下一轮候选）

1. View Settings 仅 Grid/UCS/Shadows/Fog 4 行；官方其它视图设置/显示样式项无真实命令未纳入。
2. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺；View > Workspace 子菜单已实现。
3. CommandManager Toolbars/Quick Access/Lock/拖放自定义未实现；Commands 页为真实浏览器+Run。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
