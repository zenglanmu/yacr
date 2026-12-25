# 机械设计域 UI 复刻第 30 轮验收（2026-12-25）

本轮落地：Task Pane 右侧 rail 页签也支持 HTML5 拖动重排（复用既有 order/store）；
View 菜单“视图工具栏”(Heads-Up) 整体显示/隐藏设置持久化到 localStorage，并真实宿主
跨进程重启验证。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `bd8c95d17` | Task Pane rail 拖动重排：可见 rail 按钮 `draggable` + dragstart/dragover/dragleave/drop/dragend，dataTransfer 真实 id；用既有 `moveTaskPaneTab(id,beforeId|null)`（上/下半区、末尾）；拖动尾随 click 抑制；hidden/折叠加/抽屉/aria/右键自定义/焦点保持；新机械域 CSS 拖拽态；无新命令/IPC/i18n |
| `04e290552` | Heads-up 整体显示/隐藏持久化：`yacr.mechanical.headsupToolbar`，`{version:1,visible:boolean}`；坏 JSON/错版本/非布尔/无存储回退 true；set 重复不写；toggle 写一次；reset 清键；保留对象 snapshot 给 menu checked、布尔 selector 给 component；无新命令/IPC/i18n |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r30-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Task Pane rail**：右侧 rail 的可见入口均可拖动；拖动 `视图调色板` 到 `诊断` 之后，
  rail 顺序变为 `外观/属性/参数管理器/文件信息/选项/动作录制器/诊断/视图调色板`，
  localStorage `yacr.mechanical.taskPaneTabs` 写入 v2 order；目标有 `is-drop-after`；
  拖动不触发打开抽屉；collapsed 时无拖拽源；隐藏页签不渲染/顺序保留。
- **Heads-up 开关持久化**：View > 显示 → `视图工具栏` 关闭后
  `yacr.mechanical.headsupToolbar={"version":1,"visible":false}`，`.sw-headsup` count=0；
  同一 profile 重启后仍 count=0、菜单 rowChecked=false；再次点击可恢复。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5758 passed / 0 failed（含 tsc 多 tsconfig；第 29 轮 5746，本轮 +12）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-BNOW9UXu.css 770.11 kB
  dist/assets/index-C_EG6E8t.js 4,514.13 kB
python3 scripts/check-i18n.py       PASS: 10614 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6871 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.09s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r30-2026-12-25/`。

- **Task Pane rail drag**：
  - 8 个按钮 `draggable=true`；dragstart→dragover（目标下半区）→drop 后 rail 顺序为
    `外观, 属性, 参数管理器, 文件信息, 选项, 动作录制器, 诊断, 视图调色板`；
    目标按钮 class 含 `is-drop-after`；localStorage 写入 v2 order。
- **Heads-up persistence**（同一 profile 连续两次启动）：
  - Run 1 点击关闭：`.sw-headsup` count=0，存储 `{"version":1,"visible":false}`；
  - Run 2 重启仅读取：存储仍为同一值、`.sw-headsup` count=0、View 菜单
    `视图工具栏` rowChecked=false。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r30-2026-12-25/taskpane-rail-reordered-full.png`
    （rail 重排后）
  - `docs/evidence/mechanical-ui-r30-2026-12-25/headsup-hidden-after-restart-full.png`
    （重启后工具栏隐藏、View 菜单行）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；rail 拖动为合成 HTML5 DragEvent（未用真实指针手势）；
Heads-up 持久化为同一有界 profile 的连续进程重启（非物理安装级重启）；private mode/
配额满未跑；移动端/窄屏未逐项测。

## 5. 与参考的剩余差距（下一轮候选）

1. Task Pane Default 页签、浮动/固定/调整大小未实现；rail/dialog 拖动仅 HTML5，不含键盘
   变换顺序；Manager Pane 仍无拖动重排/Default。
2. Heads-up 整体开关已持久化，但其按钮拖入/拖出/重排/自定义与 Hide/Show Items/
   View Settings 完整 flyout 自定义仍未实现。
3. Task Pane/Manager Pane 自定义及 localStorage 持久化均需跨真实物理重启/多平台验收；
   Manager Pane 仍只有 4 个真实管理器（无 DimXpertManager）。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
