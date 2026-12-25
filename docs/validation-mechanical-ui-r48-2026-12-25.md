# 机械设计域 UI 复刻第 48 轮验收（2026-12-25）

本轮落地：Simplified Interface 的 Task Pane 显式建模官方 4 个简化页签中本构建无真实
内容的 2 项（3DEXPERIENCE / Design Library）为禁用占位；简化态 rail 顺序变为
`3DEXPERIENCE, Design Library, View Palette, Appearance`，普通界面仍 9 个真实入口不变。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `c9e248513` | `taskpane.ts` 新增 `MECHANICAL_TASKPANE_SIMPLIFIED_PENDING`（3DEXPERIENCE / Design Library；label/pendingKey 新 3 个键；只读、无 content/command）；`taskPanePendingEntries(simplified)`；`MechanicalTaskPane` simplified 时先渲染两个 disabled pending 按钮（title/aria-label=pendingKey，无 onClick/drag/context），再渲染两个真实 allowed 项；普通界面 9 项不变；pending 不进入 hidden/order/default/customize；CSS disabled 样式；无新命令 IPC storage |
| `106fab513` | 主控测试发现问题后派发修正：pending 测试只断言 JSX 渲染顺序，不强制声明顺序；保留 disabled/title/aria/pendingKey 语义 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r48-2026-12-25/` |

## 2. 本轮界面与行为变化

- 简化态 Task Pane rail 4 项：前两个 disabled（`3DEXPERIENCE`、`设计库`，title=`此内容在当前版本不可用`，
  `aria-disabled=true`），后两个真实 `视图调色板`、`外观` enabled。
- 普通界面仍 9 个真实 Task Pane entry；pending 只在 simplified 渲染；隐藏/排序/默认/拖拽/
  自定义不涉 pending；简化关闭后恢复 9 项真实入口。
- 官方简化 4 页签被诚实呈现为 2 real + 2 unavailable，不伪造 3DEXPERIENCE/Design Library
  内容；没有新增命令/IPC/存储。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6010 passed / 0 failed（含 tsc 多 tsconfig；第 47 轮 6005，本轮 +5）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-Co2YdvuM.css 789.73 kB
  dist/assets/index-B4vQrH7b.js 4,558.94 kB
python3 scripts/check-i18n.py       PASS: 10634 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6944 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.70s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r48-2026-12-25/`。

- 切简化后 Task Pane entries（共 4）：
  - 前 2 `disabled=true`、`aria-disabled=true`、title `此内容在当前版本不可用`（3DEXPERIENCE/设计库）；
  - 后 2 `视图调色板`、`外观` disabled=false、aria-disabled=null。
- 截图 `simplified-taskpane-pending-full.png`、日志/探针 `capture-*`/`probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；pending 按钮的视觉禁用/读屏/焦点路径未逐项测；
真实 3DEXPERIENCE/Design Library 无内容（禁用占位，不伪造）；简化态的排序/隐藏/
默认/自定义交互未逐项真实宿主验证。

## 5. 与参考的剩余差距（下一轮候选）

1. 简化 Task Pane 官方 4 页签现已 2 real + 2 disabled unavailable；没有真实
   3DEXPERIENCE/Design Library 内容。
2. Basic Assembly/Drawing Tools、View > Workspace 层级入口未实现。
3. CommandManager Commands 页为真实浏览器+Run（无官方拖放/添加到工具栏/Toolbars 页/
   Quick Access/Lock）；Heads-up/Task Pane/Manager Pane 子集需真机/多平台验收。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
