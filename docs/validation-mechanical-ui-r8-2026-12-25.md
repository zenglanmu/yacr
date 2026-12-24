# 机械设计域 UI 复刻第 8 轮验收（2026-12-25）

本轮落地：Task Pane 的三个真实面板入口改为打开右侧内容抽屉（复用
ViewPaletteBody/MaterialsBody/EntityInfoBody）；FeatureManager 设计树增加选中行高亮与
滚动；机械域 CommandManager 的隐藏页签/大按钮显示状态改由共享 session store 保存；
官方参考包扩充到 24 张（Task Pane 内容、FeatureManager 选择、CommandManager 默认/简化、
快捷菜单）。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `cd5a5dccc` | 新增 `ribbon-display-store`：隐藏页签集合 + 大按钮带文字状态为模块级 session store；DomainRibbonBand 用 `useSyncExternalStore`；切换/重挂载保留状态，不写 storage/IPC/文档；保留 below-only/快捷键/active 回落/右键菜单 |
| `0dbfd1123` | 树选中高亮/滚动：`tree-selection.ts` 纯 helper（component→body→sketch→mate→weldment 匹配；feature 不因共享 target id 自动抢占；本地点击 key 优先）；所有可交互行带 `data-row-key`/`is-selected`；selection 变化时 `scrollIntoView({block:'nearest'})`，不抢焦点 |
| `a451eb2c8` | Task Pane 内容抽屉：8 入口分为 content/action；view_palette/appearance/properties 打开右侧抽屉（260px，`right:34px; top:56px; z-index:8`）并分别渲染 ViewPaletteBody/MaterialsBody/EntityInfoBody；再次点击关闭/切换；折叠隐藏抽屉；动作 5 项仍走原 `shell.runAction` |
| `53e29cf22` | 修正 tree selection 测试对 `data-row-key` 两种写法的计数断言 |
| `d8639eda1` | 官方参考包扩到 24 张：FeatureManager selection before/after、shortcut-menu customize、CommandManager simplified/default tabs、Task Pane View Palette content；追加 §9 测量 |

## 2. 本轮界面与行为变化

- **Task Pane 内容抽屉**：点击视图调色板/外观/属性打开右侧真实内容区，不再切左侧
  manager；同项再次点击关闭、另一项切换；折叠图标栏时清空抽屉；参数管理器/文件信息/
  选项/动作录制器/诊断仍为 action 入口。抽屉 z-index 高于 ViewCube、低于 palette 层，
  覆盖图形区右侧但不改 `.native-input` 尺寸。
- **树选择**：点击/Enter/Space 激活树行立即高亮；图形区单选 body/component/sketch/mate/
  weldment 时匹配并高亮对应行；feature 行因共享 target id 不自动抢占 body 高亮，
  但用户点击 feature 行时本地 key 保留该 feature 高亮；选中变化滚动到可视区，不抢焦点。
  过滤隐藏时不滚动；无选中清空。
- **CommandManager state 持久**：页签显示/隐藏、紧凑大按钮开关在本 session 内跨组件
  重挂载保留（模块级内存）；above/其它域不受机械域隐藏集/紧凑 class 影响；不落盘；
  应用重启回默认。
- **参考包**：新增官方 2026 图与测量；明确 CommandManager 的 Use Large Buttons with Text
  没有官方右键菜单截图（只在正文），并记录 Task Pane View Palette 内容区/图标条/标题条
  的像素尺寸。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5388 passed / 0 failed（含 tsc 多 tsconfig；第 7 轮 5361，本轮 +27）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-CopX7iwi.css 742.22 kB
  dist/assets/index-BCCOGiic.js 4,493.81 kB
python3 scripts/check-i18n.py       PASS: 10584 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6767 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.00s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r8-2026-12-25/`。

- **Task Pane 内容抽屉**（`mechanical-feature-history.ymodel`）：
  - 8 入口+折叠 toggle 存在；点击“视图调色板”后 `.sw-taskpane__drawer` 出现，标题
    `视图调色板`，`drawerViewPalette=true`，内容文本含标准视图列表、图纸提示和“导入的源视图”
    及“没有导入的源视图”。
- **树选择**：
  - 选择真实 body 后 `.sw-tree__row.is-selected` 为 `["实体 #100"]`、key `["body:100"]`；
    没有因 feature 共享 target id 把多条 feature 一起高亮。
  - 点击树中“抽壳”行后选中变为 `["抽壳 1.00"]`、key `["feature:100:2"]`（本地点击 key
    保留 feature 行），host 选择仍由原 funnel 更新。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r8-2026-12-25/taskpane-viewpalette-treeselection-full.png`
    （右侧 View Palette 内容抽屉打开，左侧“抽壳”行选中高亮，树中特征直接显示，
    右侧 8 入口 Task Pane）
  - 日志/脚本 `capture-taskpane-treeselection.log`、`probe-taskpane-treeselection.js`

未能验证：真实 GPU/物理显示器（软件渲染）、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、
像素 diff、Windows/macOS/Android/Web 运行时；Task Pane 的“外观/属性”内容抽屉真实点击
未测（源码/映射测试覆盖）；Ribbon store 跨域切换/重挂载保留 ui 仅源码/单测覆盖；
FeatureManager 滚动实际观感与多选高亮未做真实宿主断言。

## 5. 与参考的剩余差距（下一轮候选）

1. 新参考 `taskpane-view-palette-content.png` 实测图标条约 26px、内容区约 350px；当前实现
   仍是 34px 图标栏 + 260px 抽屉（36px 图标栏来自更早部分裁剪测量），需统一标尺后再调。
   内容抽屉当前覆盖 ViewCube 区域（z-index 8 高于 ViewCube），官方内容区是独立停靠面板；
   之后可考虑推动画布而不是覆盖辅助视图。
2. Task Pane 的自有 action 入口（参数管理器/文件信息/选项/动作录制器/诊断）不是官方
   Task Pane 页签；官方 Resources/Design Library/File Explorer 等仍无真实内容，不伪造。
3. 树选择高亮仅单选；feature 行通过本地点击保留，多选/跨文档 late selection 更细规则
   未覆盖；跑动滚动使用 `scrollIntoView` 的观感未真实用户验收。
4. Ribbon 显示状态是 session 级模块内存，不持久化到宿主设置/重启；官方自定义状态跨重启。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
