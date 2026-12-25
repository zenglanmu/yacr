# 机械设计域 UI 复刻第 38 轮验收（2026-12-25）

本轮落地：Heads-up 自定义显隐弹窗支持把隐藏行拖回工具栏显示（补全 drag in）；
Manager Pane 自定义弹窗中的 4 个 primary 管理器行支持拖动重排（`moveManagerTab` 同一
transition，rail 顺序/持久化同步）。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `1f4da23f9` | Heads-up drag in：纯 `headsupDragInId` 仅真实 hidden id + 有限坐标/rect + 落点 `.sw-headsup` 闭区间命中；`HeadsUpCustomizeDialog` 仅隐藏行 draggable，dragstart 写 dataTransfer，backdrop dragover/drop；drop 命中现有 hidden store `setHeadsUpItemVisible(id,true)`（不关 dialog），checkbox/关闭/焦点/Escape/backdrop 保持；click 抑制不误切；无新命令 IPC storage/i18n key；CSS 隐藏行 grab 光标；与现有 drag out 对称 |
| `dd135a11b` | Manager 自定义弹窗拖动：`ManagerPaneTabsDialog` 按 store order 渲染 4 行，draggable + dataTransfer 真实 manager id；上下半区/末尾 beforeId，drop 调既有 `moveManagerTab`；拖拽态 class、click 抑制、不切 active、hidden 保位；新机械域 CSS；无新命令 IPC storage/i18n |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r38-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Heads-up drag in**：先拖出 `范围缩放` 隐藏（12 项）；打开“自定义视图工具栏”，该行
  draggable=true、checkbox=false；把隐藏行拖到 `.sw-headsup` 工具栏区域松手后
  checkbox=true、工具栏恢复 13 项、hidden 存储写回 `[]`；弹窗不关闭，拖拽不误切 checkbox。
- **Manager 自定义弹窗拖动**：初始行 order=`tree,properties,configurations,display`；把
  `显示管理器` 拖到首行上半区后 order=`display,tree,properties,configurations`；目标行
  `is-drop-before`；localStorage v2 order 同步；rail 顺序由同一 store 驱动；active 不被拖动
  改变。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5936 passed / 0 failed（含 tsc 多 tsconfig；第 37 轮 5925，本轮 +11）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-zwsObF1O.css 778.97 kB
  dist/assets/index-CCuDzyN_.js 4,542.00 kB
python3 scripts/check-i18n.py       PASS: 10621 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6915 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.98s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r38-2026-12-25/`。

- **Heads-up drag in**：
  - drag-out 隐藏 fit → afterHide=12；dialog rowFound=true rowDraggable=true
    checkedBefore=false；drag row 到 toolbar 区域 drop 后 checkedAfter=true、afterShow=13、
    `yacr.mechanical.headsupHidden={"version":1,"hidden":[]}`。
- **Manager dialog drag**：
  - 弹窗 before=`tree/properties/configurations/display`；drag display→首行上半区后
    after=`display/tree/properties/configurations`；目标 class `sw-manager-tabs__row
    is-drop-before`；localStorage v2 order 同步。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r38-2026-12-25/headsup-drag-in-dialog-full.png`
  - `docs/evidence/mechanical-ui-r38-2026-12-25/manager-dialog-drag-reordered-full.png`
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；两处拖动均为合成 HTML5 DragEvent（无真实指针手势）；
跨浏览器 backdrop 坐标/drag 事件顺序未测；Manager 弹窗拖动为额外一致性功能（参考明确
的是显隐/自定义，不把它写成官方拖动）；close/focus/键盘完整路径复核。

## 5. 与参考的剩余差距（下一轮候选）

1. Heads-up drag in/out 已覆盖，但仅从自定义弹窗拖入；无外部拖入来源；真实鼠标/触摸
   HTML5 拖放跨浏览器未验收。
2. Manager Pane 弹窗拖动为额外功能；无 Default 页签；Manager Pane 仍只有 4 个真实管理器
   （无 DimXpertManager）。
3. Task Pane 浮动已实现且持久化；真实 pointer capture/多窗口/窄视口 clamp 未真机验收。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
