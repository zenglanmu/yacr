# 机械设计域 UI 复刻第 36 轮验收（2026-12-25）

本轮落地：Task Pane 支持浮动/停靠（拖动标题栏或双击进入浮动、浮动标题栏停靠按钮/双击
回靠右、拖动标题栏移动并 clamp）；Heads-up 按钮支持“拖出工具栏隐藏”（可经现有自定义
显隐弹窗恢复）。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `7a7047b32` | Task Pane 浮动：`taskpane-float-store`（session `{floating,x,y}` 默认 `{false,0,0}`）+ `taskpane-float.ts`（5px 阈值、clamp、拖动位置）；标题栏 pointer 拖动进入/移动浮动；`is-floating` fixed overlay、height auto/最大高度、阴影；浮动时标题栏 dock 按钮（新 key `mechanical.taskpane.dock`，icon dock）；双击标题栏切换；停靠/隐藏/卸载清理；原 dock 350/26/52 与 pin/宽度/折叠/默认页签等保持 |
| `0bb9feed3` | Heads-up 拖出隐藏：dragstart 记录真实来源/起点；有效按钮 drop 只重排并 handled；dragend 未 handled/未取消/已移动且指针在 `.sw-headsup` rect 外 → 既有 hidden store 隐藏（最后可见拒绝）；Escape 取消；隐藏项 order 保留、可通过自定义弹窗恢复；不新命令/IPC/i18n/storage key |
| `b7a90ea7e` | 修正：`headsupDragOutId` 对非有限坐标/rect 早退返回 null；旧“toolbar installs no dismissal listeners”断言限定为只允许唯一 window keydown Escape 拖出取消监听，保留无 pointerdown/mousedown/click/contextmenu/document listener 约束 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r36-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Task Pane 浮动**：打开属性抽屉后双击标题栏使 dock 变为 `sw-taskpane-dock is-floating`，
  inline left=`1210px` / top=`261px`；浮动标题栏显示停靠按钮；点击停靠按钮回
  `sw-taskpane-dock`。停靠按钮有真实 key/aria/title；浮动不持久化。
- **Heads-up 拖出隐藏**：将 `范围缩放` 拖出到工具栏外 (10,10) 释放后工具栏从 13 项变 12 项
  （`范围缩放` 消失），存储
  `{"version":1,"hidden":["mechanical.headsup.fit"]}`；隐藏项在 order 中保留位置，可通过
  “自定义视图工具栏”重新勾选恢复；有效按钮 drop 仍只重排，不误隐藏。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5904 passed / 0 failed（含 tsc 多 tsconfig；第 35 轮 5876，本轮 +28）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-LKpGw0sD.css 777.89 kB
  dist/assets/index-v0mtaEgk.js 4,537.44 kB
python3 scripts/check-i18n.py       PASS: 10621 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6906 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.77s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r36-2026-12-25/`。

- **Task Pane 浮动**：
  - 双击 `.sw-taskpane__drawer-head` 后 class=`sw-taskpane-dock is-floating`、left=1210px、
    top=261px、dockButton=true；点击 dock 后 class=`sw-taskpane-dock`。
  - 截图 `taskpane-floating-full.png`（浮动属性抽屉）。
- **Heads-up 拖出**：
  - 拖动 `范围缩放` dragstart（toolbar 内中心）→ dragend（10,10）后 12 项、存储 hidden
    `mechanical.headsup.fit`；order 未改；有效 drop 重排保持单测。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r36-2026-12-25/taskpane-floating-full.png`
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；Task Pane 浮动真实 pointer 拖动/pointer capture/
双击/视口 clamp/窄窗口未用真实指针验证；Heads-up 拖出为合成 HTML5 DragEvent；拖入
（从外部拖回显示）未实现；浮动位置/尺寸不持久化；真实浏览器 dragend clientX/clientY
未跨浏览器验收。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane 浮动为 drag/double-click 子集；没有标题栏拖动时的真实 pointer capture 验收，
   浮动位置/尺寸不持久化；任务窗格固定/未固定与浮动交互需真机验证。
2. Heads-up 有拖出隐藏和自定义显隐弹窗，但没有从外部拖入（drag in）；拖出只由
   HTML5 DragEvent 源码/单测/合成探针覆盖。
3. Manager Pane 拖动重排/active 持久化/显隐已有，但 Default 页签仍缺；Task Pane 默认
   页签为每行“默认”按钮；Manager Pane 只有 4 个真实管理器（无 DimXpertManager）。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
