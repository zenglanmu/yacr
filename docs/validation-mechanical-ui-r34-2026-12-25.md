# 机械设计域 UI 复刻第 34 轮验收（2026-12-25）

本轮落地：Heads-up 视图工具栏增加自定义显隐对话框（隐藏单个真实按钮，order 保留、
至少 1 个可见，持久化 hidden）；Task Pane pin 状态持久化，且未固定时打开新文档自动折叠。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `ed70b8bcc` | Heads-up 自定义：`headsup-hidden-store` 独立 key `yacr.mechanical.headsupHidden` v1 `{version:1,hidden}`（真实 id、至少 1 可见、未知/重复忽略、坏/全隐藏回退、reset 清键）；`HeadsUpToolbar` 按 order + hidden 过滤并重算分隔符；右键工具栏/按钮 → shared ContextMenu “自定义…”（`mechanical.headsup.customize`）→ `HeadsUpCustomizeDialog`（`mechanical.headsup.customize_title`，13 行真实 label/icon 复选框、最后可见禁用、aria/focus/Escape/backdrop/关闭）；隐藏的 orientation/hide-show/view-settings 入口与 portal 同步消失；整体 visible/Corner/order/拖动/canCommand 保持 |
| `273ec357b` | Task Pane pin 持久化 + 新文档自动折叠：`taskpane-pin-store` 使用 `yacr.mechanical.taskPanePinned` v1 `{version:1,pinned}`，hydrate/坏/无/抛错回退 true、重复不写、reset 清键；`taskpane-autocollapse` 新增未固定且 documentLabel 真实变化时自动折叠（初次/已折叠/隐藏/pinned 不触发，变化记录但不补折叠）；pin 按钮/画布自动折叠/其它 Task Pane 行为保持 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r34-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Heads-up 自定义显隐**：右键工具栏出现 `自定义…`；弹窗标题“自定义视图工具栏”，13 行
  真实项；取消勾选 `缩小` 后工具栏 12 个按钮，存储
  `{"version":1,"hidden":["mechanical.headsup.zoomout"]}`；隐藏项仍在 order 中保留位置，
  重新勾选恢复；最后一项不可隐藏；不影响 View 菜单整体开关/Corner/顺序/拖动/菜单。
- **Task Pane pin 持久化**：pin 初始 aria-pressed=true；点击后 false，存储
  `{"version":1,"pinned":false}`；同一 profile 重启后 pin 仍 false、存储仍为同一值；
  未固定时新文档 label 变化会自动折叠（纯/组件测试覆盖；本轮真实宿主未切换文档）。
- **新文档折叠**：`shouldAutoCollapseTaskPaneForDocument` 只在前/后 label 非空且不等、
  visible && !collapsed && !pinned 时折叠；初次挂载、缺失标签、固定、已折叠、不可见不触发。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5859 passed / 0 failed（含 tsc 多 tsconfig；第 33 轮 5835，本轮 +24）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-uiADnSpV.css 775.01 kB
  dist/assets/index-wVLkcVnN.js 4,529.30 kB
python3 scripts/check-i18n.py       PASS: 10620 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6896 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.68s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 18/16 --timeout 80/75`；交互 run 附加
`YACR_PROBE_CAD_SCRIPT_FILE`。日志/脚本在 `docs/evidence/mechanical-ui-r34-2026-12-25/`。

- **Heads-up 自定义**：
  - 右键工具栏菜单=`自定义…`；dialog=true，title=`自定义视图工具栏`，13 行全部 checked、
    disabled=false；取消 `mechanical.headsup.zoomout` 后 checked=false、工具栏 count=12、
    存储 hidden=zoomout。
- **Task Pane pin 持久化**（同一 profile 两次启动）：
  - Run 1 pin true→false，存储 `{"version":1,"pinned":false}`；
  - Run 2 重启仅读取：pin=false、存储同值、dock=`sw-taskpane-dock`。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r34-2026-12-25/headsup-customize-dialog-full.png`
    （自定义视图工具栏 13 行）
  - `docs/evidence/mechanical-ui-r34-2026-12-25/taskpane-unpinned-after-restart-full.png`
    （重启后未固定 Task Pane）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；Heads-up 右键菜单/复选框/焦点/隐藏后 portal 关闭
仅真实宿主部分验证；Task Pane 新文档自动折叠只有纯函数/组件源码测试，真实 NEW/OPEN/
标签变化时序未测；pin 持久化为同一有界 profile 连续进程重启；private mode/配额未跑。

## 5. 与参考的剩余差距（下一轮候选）

1. Heads-up 仍无 drag in/out（从工具栏外拖入/拖出隐藏）与自定义重排弹窗；目前是
   拖动重排 + 复选框显隐弹窗；官方“drag in/out/reorder”只部分覆盖。
2. Task Pane 浮动、拖动标题栏、未停靠再停靠仍未实现；新文档折叠的真实宿主时序待测。
3. Manager Pane 仍无拖动重排/Default；Task Pane 默认页签为每行“默认”按钮。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
