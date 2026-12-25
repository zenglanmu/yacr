# 机械设计域 UI 复刻第 40 轮验收（2026-12-25）

本轮落地：把 Simplified Interface 模式应用到 Task Pane：简化态只显示两个真实可用的
官方简化语义入口（View Palette / Appearance(s)），隐藏其它 6 个 Task Pane 入口；
当前打开内容若不在简化允许集合则关闭抽屉；关闭简化恢复完整 8 项与既有状态。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `f0b2c0c1d` | Task Pane Simplified：`taskpane.ts` 新增 `MECHANICAL_TASKPANE_SIMPLIFIED_IDS = ['view_palette','appearance']` / `taskPaneEntryVisibleInSimplified` / `taskPaneContentVisibleInSimplified` / `taskPaneContentInMode` / `taskPaneVisibleEntryIds`；`MechanicalTaskPane` 订阅 simplified store，rail 以 order + hidden + simplified 三重过滤，简化不允许的当前 content 通过既有 `setOpenContent(null)` 关闭抽屉，默认页签先过模式判断；折叠/抽屉/自定义/拖拽/宽度/pin/float/View 开关保持；无新命令/IPC/i18n/storage key；旧 8 项数据/顺序不变 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r40-2026-12-25/` |

## 2. 本轮界面与行为变化

- **简化态 Task Pane**：先打开“属性”抽屉，普通态 rail 8 项；切换“简化界面”后 rail 只剩
  `视图调色板`、`外观` 两项，已打开的“属性”抽屉被关闭；再次关闭简化后 rail 恢复
  8 项（`视图调色板, 外观, 属性, 参数管理器, 文件信息, 选项, 动作录制器, 诊断`）。
- **叠加关系**：简化集合与用户 hidden store/order 叠加；顺序位置保留；深色/标签/
  Customize/拖拽/宽度/pin/float/View 保持；不使用新存储 key。
- **官方缺口**：官方简化 Task Pane 的 3DEXPERIENCE、Design Library 在本构建无真实内容，
  未伪造；所以本子集为 2 个真实入口，不声称等于官方 4 个。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5955 passed / 0 failed（含 tsc 多 tsconfig；第 39 轮 5948，本轮 +7）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-CsMvXshg.css 779.13 kB
  dist/assets/index-BgnXMVKW.js 4,544.41 kB
python3 scripts/check-i18n.py       PASS: 10622 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6922 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.92s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r40-2026-12-25/`。

- **Task Pane Simplified**：
  - 普通态 rail 8 项且“属性”drawer 存在；切换简化后 entries=`视图调色板, 外观`、
    drawer 不存在；再次切换后恢复 8 项。
  - Heads-up 同时从 13 项过滤到 10 项；状态栏 chip 仍为“简化界面”（r39）。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r40-2026-12-25/simplified-taskpane-full.png`
    （简化态 Task Pane 仅 2 个真实入口 + 10 项 Heads-up）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；简化态 rail 2 项的真实布局/深色主题/窄屏未逐项测；
若用户把两个允许入口都隐藏，rail 为空（不自动回退）已在测试/文档记录，真实视觉未测；
官方简化 Task Pane 的 3DEXPERIENCE/Design Library 未实现（无真实内容）。

## 5. 与参考的剩余差距（下一轮候选）

1. Simplified Interface 仍缺官方简化 Task Pane 的 3DEXPERIENCE/Design Library 两个真实
   内容页，以及 CommandManager 简化页签/View > Workspace 层级入口；当前只隐藏 3 个
   Heads-up 组并在 Task Pane 显示 2 个真实入口。
2. 简化态下 hidden/simplified 交集可能让 rail 为空；官方精确交互未验证。
3. Heads-up/ Task Pane/ Manager Pane 的自定义、持久化、浮动/固定/宽度、拖动重排均为
   本构建子集/额外实现，需真实指针/多平台/物理重启验收。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
