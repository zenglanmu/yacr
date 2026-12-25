# 机械设计域 UI 复刻第 32 轮验收（2026-12-25）

本轮落地：Heads-up 视图工具栏 13 个真实按钮支持拖动重排并持久化顺序；Task Pane
右侧抽屉支持 separator 拖动/键盘调整宽度并持久化宽度。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `2457f8879` | Heads-up 拖动重排：`headsup-order-store`（key `yacr.mechanical.headsupOrder` v1 `{version:1,order}`，默认 13 真实 id，未知/重复/缺 id 回退/补齐，try/catch）；组件按 order 渲染 `headsupEntries` 动态分隔符；13 按钮 draggable/dragstart/dragover/dragleave/drop/dragend、dataTransfer 真实 id、上下半区、click 150ms 抑制、拖拽态/指示线；无新命令 IPC i18n；既有 13 项/menu/visible/Corner 保持 |
| `8823b757b` | Task Pane 宽度调整：`taskpane-resize.ts`（默认350/最小240/最大620/步进16，clamp/resize/step；抽屉固定右，拖左增宽）；`taskpane-width-store`（`yacr.mechanical.taskPaneWidth` v1 `{version:1,width}`，坏/无存储回退350，reset 清键）；展开且有内容时 rail 与 drawer 间真实 separator（aria-orientation/min/max/now/label，pointer capture、ArrowLeft/Right/Home/End）；抽屉内联宽度；新 key `mechanical.taskpane.resize`；默认 350/rail 26/折叠/默认页签/拖动顺序/自定义保持 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r32-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Heads-up 重排**：13 个按钮（含菜单/动作/命令/标准视图）可拖动；把 `范围缩放` 拖到
  `缩小` 之后后，order 变为 `上一个视图,剖切平面,标准视图,视觉样式,隐藏/显示,外观,场景,
  视图设置,环绕,平移,放大,缩小,范围缩放`；localStorage 写入 v1 order；目标有 `is-drop-after`。
- **Task Pane 宽度**：打开“属性”抽屉后出现 separator，初始 aria-valuenow=350；键盘
  ArrowLeft 两次后 350→366→382；存储写入 `{"version":1,"width":382}`；真实 drawer 宽 382；
  默认 350、24/26 rail、折叠/默认页签/重排/自定义不受影响。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5811 passed / 0 failed（含 tsc 多 tsconfig；第 31 轮 5780，本轮 +31）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D5kJzGAD.css 772.49 kB
  dist/assets/index-COsNwLO9.js 4,521.46 kB
python3 scripts/check-i18n.py       PASS: 10616 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6884 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.65s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r32-2026-12-25/`。

- **Heads-up 重排**：
  - before 13 项从 `范围缩放` 开始；dragstart→dragover（末项下半区）→drop 后 `范围缩放`
    移到末尾；`is-drop-after`；存储 `{"version":1,"order":[...]}` 正确。
- **Task Pane resize**：
  - `.sw-taskpane__resize` 存在；aria-valuenow 350→366→382；localStorage width=382；
    `.sw-taskpane__drawer` 真实宽 382。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r32-2026-12-25/headsup-reorder-taskpane-resize-full.png`
    （重排后的 Heads-up + 382px 属性抽屉）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；Heads-up 拖动为合成 HTML5 DragEvent（无真实指针手势）；
Task Pane 宽度为键盘 ArrowLeft 生产状态，真实 pointer 拖动/pointer capture/焦点环未测；
宽度/permission 存储跨物理重启/private mode/配额未测；移动端/窄屏与 620px 上限未逐项测。

## 5. 与参考的剩余差距（下一轮候选）

1. Heads-up 只做拖动重排，未做 drag in/out 与自定义按钮弹窗/隐藏单按钮；官方提到的
   “drag in/out/reorder”只部分覆盖。
2. Task Pane 宽度调整已实现，但 Task Pane 浮动/固定/拖动标题栏/未停靠边仍缺；
   Manager Pane 仍无拖动重排/Default；Task Pane 默认页签为每行“默认”按钮。
3. 拖动/宽度均为合成/键盘宿主证据，需真实指针设备/多平台/物理重启验收。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
