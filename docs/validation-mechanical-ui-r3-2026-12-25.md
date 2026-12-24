# 机械设计域 UI 复刻第 3 轮验收（2026-12-25）

本轮落地：机械域顶部改为「Menu Bar → Quick Access → CommandManager」顺序并带应用品牌与
真实打印入口；状态栏改为浅灰中性并显示真实选择数/具名单位；设计树根显示文档 basename，
管理器右缘可拖拽/键盘调整宽度；CommandManager 页签支持右键勾选显示/隐藏（session 级）。

**截图基础设施**：本轮按操作者要求只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：
CAD readback + WebKitGTK snapshot 合成）采集，**没有使用系统截图工具**。运行在
headless Weston 1600×1000 虚拟显示 + lavapipe（`YACR_PROBE_ALLOW_CPU_ADAPTER=1`）下，
产物为 1600×931 的应用内容区。它是**软件渲染**证据，不是物理显示器/真实 GPU 验收；
交互由真实宿主页面里的合成 DOM 事件/`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。
其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `4d7a1f7c2` | 机械域菜单栏浮到 QAT 行上方（flex order 仅机械域）；菜单栏应用品牌；QAT 追加真实 `PLOT` 打印；机械域隐藏重复 app-mark/brand；菜单 35px / QAT 31px |
| `9a3fd99f8` | 机械状态栏中性浅灰样式；真实具名长度单位 chip（`mm/cm/m/in/ft` 才显示）；真实 `selectionCount > 0` 的“已选 {count}” chip；未新增 i18n/IPC/命令 |
| `d651990cd` | CommandManager 页签右键显示/隐藏：复用 shared ContextMenu；仅机械 below；至少保留一个可见页签；隐藏后 active 回落；Ctrl+PageUp/Down 只在可见页签上循环 |
| `5a0741670` | 设计树根使用 `documentBasename`，完整路径放 title；左侧机械托盘右缘真实 `role=separator` 拖动宽度（220–520，默认 286），支持键盘 ArrowLeft/Right 与 Home/End；session 级不持久化 |
| `72941f27c` | 修正页签可见性测试中“单行 active 回落”的断言写法（产品行为不变） |

## 2. 本轮界面变化

- **顶部**：`Menu Bar` 在 `Quick Access` 行之上；菜单栏左侧显示本应用图标 + `yacr` 品牌；
  TitleBar 保留 QAT、工作区选择、搜索、主题/语言等通用/额外控件，但隐藏机械域重复的
  app-mark 与品牌。QAT 的“出图”是真实 `PLOT` 命令，经 `shell.canCommand`/`runCommand`
  共享准入；其它域 QAT 不变。
- **状态栏**：机械域作用域的浅灰表面和中性/轻蓝 active 态；坐标/空间/视图模式等保持；
  新增两个真实只读 `<output>`：具名单位与已选数。fixture 的 `lengthUnit` 是 `drawing`
  （未命名单位），故**不显示**单位 chip，不猜 MMGS。
- **设计树**：根节点显示 `mechanical-feature-history.ymodel` 而不是完整路径；完整路径在
  `<li title>` 悬停可见；命令/选择/过滤器逻辑未改。
- **管理器分隔**：真实可交互的分隔元素位于机械托盘右侧；指针拖动和键盘均可改宽度，
  应用内容区随宿主采样重新布局；不写 storage/IPC/文档。
- **页签显示/隐藏**：机械域 CommandManager 页签右键打开 shared ContextMenu，列出全部真实
  页签并带勾选状态；隐藏当前活动页签会回落到第一个可见页签；最后一个可见页签不可隐藏
  （复用 `ribbon.pending.unavailable` 禁用说明）；Ctrl+PageUp/Down 只遍历可见页签。
  全部隐藏菜单重新勾选即可恢复，不新增命令。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5238 passed / 0 failed（含 tsc 多 tsconfig；第 2 轮基线 5201，本轮 +37）
  定向 round-3 测试：190 passed / 0 failed
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-CwEVa31H.css 728.51 kB
  dist/assets/index-BZ3uHqcH.js 4,470.07 kB
python3 scripts/check-i18n.py       PASS: 10572 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6730 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.66s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集方式：

```text
# Weston headless 1600x1000 + lavapipe（software Vulkan；边界不是真实 GPU）
scripts/capture-full.sh --no-build \
  --dwg apps/desktop-ui/test/fixtures/mechanical-feature-history.ymodel \
  --out <png> --at 14/16 --timeout 70
# 第二次运行附加 YACR_PROBE_CAD_SCRIPT_FILE=probe-round3.js
# 与 YACR_PROBE_CAD_SCRIPT_AT=8 / READBACK=7
```

日志与脚本在 `docs/evidence/mechanical-ui-r3-2026-12-25/`。探针读回：

- **顶部顺序/尺寸**（源码/视图实测）：`menubar top=0 height=36`、`titlebar top=36 height=31`、
  `ribbon top=67 height=119`；品牌 `yacr`；QAT title 顺序
  `新建 / 打开图纸 / 保存 / 出图 / 撤销 / 重做 / 自定义快速访问工具栏`。
- **树根**：name=`mechanical-feature-history.ymodel`，title=`apps/desktop-ui/test/fixtures/mechanical-feature-history.ymodel`。
- **分隔拖拽**：初始宽 286 → ArrowRight 后 302 → ArrowLeft 后恢复 286。
- **选择**：真实 body `id=100` 的 `cad_select_entities` 返回 `{"accepted":true}`；状态栏
  `selectionChip="已选 1"`；面包屑仍为 `mechanical-feature-history.ymodel 拉伸 差集 抽壳 实体 #100`。
- **页签右键**：菜单 7 项全部 checked；隐藏当前“特征”后 active 变为“草图”、可见页签 6 项；
  重新勾选“特征”后可见页签恢复 7 项；截图时菜单打开。
- **单位**：fixture 未具名长度单位，`unitChip=null`（按设计不显示）。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r3-2026-12-25/topbar-status-clean-full.png`
  - `docs/evidence/mechanical-ui-r3-2026-12-25/context-tab-menu-full.png`
  - 原始日志 `capture-clean.log` / `capture-tabmenu.log`、探针脚本 `probe-round3.js`

未能验证：真实 GPU/物理显示器（本轮为 Weston headless + lavapipe 软件渲染）、真实 OS
鼠标/触控右键/键盘焦点/IME、指针拖拽（探针只验证键盘 resize）、真实 DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；具名单位 chip 因夹具为 drawing 单位未在真实宿主出现
（由纯函数与组件契约测试覆盖）。

## 5. 与参考的剩余差距（下一轮候选）

1. 官方菜单栏右侧的搜索/帮助/窗口控制布局、图标细节与活动页签精确像素仍未完全一致；
   我们的工作区选择器是额外控件，暂保留。
2. 官方左侧是水平 split bar 带；本轮实现的是右缘宽度拖拽，不等同于官方 split bar。
3. 页签右键是扁平勾选菜单，尚未做官方嵌套 `Tabs` 子菜单、CommandManager 自定义/
   大按钮文本切换/浮动停靠。
4. CommandManager 页签集合仍为固定 7 个已验证入口，未按零件/装配/工程图上下文动态切换。
5. 官方面包屑的 PropertyManager/注释隐藏条件、显示选项与指针放置尚未覆盖。
6. 单元测试/截图均为软件环境；无真实 GPU、像素 diff 或其它平台运行验收。
