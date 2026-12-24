# 机械设计域 UI 复刻第 13 轮验收（2026-12-25）

本轮落地：Task Pane 的动作录制器/诊断改为真实内容抽屉（7 content + 1 action）；
Heads-up Hide/Show 合并为单个下拉菜单按钮（eye + 隐藏对象/显示对象）；设计树所有真实行
类型应用色彩语义；命令目录 `draw.kind.*` 的 299 个 label 去掉“（未实现）”开发注释。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `b9e32a6e1` | Task Pane：动作录制器/诊断由 action 改 content，抽屉复用 `<ActionRecorderPanel />` / `<DiagnosticsPalette />`，隐藏内部 `.palette__head` 与 `.diagnostics__close`；共 7 content（view_palette/appearance/properties/parameters/fileinfo/action_recorder/diagnostics）+ 1 action（options）；8 入口顺序/标签保持不变 |
| `76fbd7575` | Heads-up：合并 Hide/Show 为单一下拉按钮 `mechanical.headsup.hide_show`（icon eye，label `toolbar.hide_show`），共享 ContextMenu 两行 HIDEOBJECTS/SHOWOBJECTS；按真实 `canCommand` 启用；按钮 enabled 当至少一行可用；共 11 项；移除独立 hide/show 两项 |
| `1865d52aa` | 设计树所有真实行色彩语义：新增 `tree-row-tone.ts` + `treeRowToneClass(row)`；component 青、mate 紫、sketch 蓝、weldment 橙、cutlist 灰、body 琥珀；feature 委托既有 feature tone；其它/未知 neutral |
| `01a9af4a6` | `draw.kind.*` 非 `.hint` 标签 299 个 key（中英）移除 `（未实现）`/`(not implemented)` 等开发后缀，保留真实命令名/中文名；`.hint` 与其它前缀不改；新增 clean 测试 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r13-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Task Pane**：8 入口中除“选项”仍为 action 外，其余 7 项都打开真实内容抽屉；
  动作录制器与诊断的标题/关闭由 Task Pane 提供，内部 header/关闭按钮在抽屉内隐藏；
  诊断继续显示真实 FPS/CPU/GPU/内存数据，动作录制器保留原组件控制；停靠 26px rail +
  350px 贴右缘 drawer 保持不变。
- **Heads-up**：Hide/Show 现在是一个 eye 按钮下拉（不是两个独立按钮）；菜单两行
  隐藏对象/显示对象，无选择时 HIDEOBJECTS 行为 disabled (`aria-disabled=true`)，选择
  body 后两行均可用；按钮 `aria-haspopup=menu`、`aria-expanded`、再次点击/外部/Escape
  由共享 ContextMenu 处理；其它 10 项（含定向菜单、Appearance、导航）保持。
- **设计树**：草图蓝色、拉伸绿色、差集橙红、抽壳紫色、实体琥珀、组件/配合/焊件/切割
  清单各自色；所有真实行 Icon 带 class；抑制/回滚/选中/过滤/交互不变。
- **命令目录**：`draw.kind.*` 非 hint 标签不再出现“（未实现）/not implemented”；
  hint 暂保持原样（下一批处理）。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5481 passed / 0 failed（含 tsc 多 tsconfig；第 12 轮 5455，本轮 +26）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-DHTFqpvi.css 745.92 kB
  dist/assets/index-BCo9w6PV.js 4,488.79 kB
python3 scripts/check-i18n.py       PASS: 10587 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6790 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.63s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r13-2026-12-25/`。

- **Task Pane 诊断/录制器**（`mechanical-feature-history.ymodel`）：
  - 点“诊断”后抽屉标题“诊断”、`.diagnostics` 存在、内部 `.palette__head` 为
    `display:none`、`.diagnostics__close` 为 `display:none`；文本含真实
    `WGPU 后端 vulkan / 显示设备 llvmpipe / 进程 CPU 144.8% / 进程内存 508.7 MiB /
    GPU 显存占用 22.7 MiB` 等。
  - 再点“动作录制器”：标题“动作录制器”、`.recorder` 存在、内部 header `display:none`；
    再点“诊断”回到诊断内容。
- **Heads-up Hide/Show**：
  - 11 项 titles：`范围缩放/上一个视图/剖切平面/标准视图/视觉样式（VSCURRENT）/隐藏/显示/外观/环绕/平移/放大/缩小`；
  - 点“隐藏/显示”菜单两行：无选择时 `隐藏对象 aria-disabled=true`、`显示对象` 可用；
    选择 body 后两行均 `aria-disabled=null`（可用）。
- **设计树行色彩**：
  - `草图1` → `sw-tree__row-icon--sketch`，`rgb(11, 79, 158)`；
  - `拉伸` → `--add`，`rgb(15, 98, 56)`；`差集` → `--remove`，`rgb(162, 53, 15)`；
    `抽壳` → `--modify`，`rgb(106, 63, 160)`；`实体` → `--body`，`rgb(111, 83, 0)`。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r13-2026-12-25/taskpane-diagnostics-tree-colors-headsup-full.png`
    （右侧 Task Pane 诊断内容、树彩色行、Heads-up 11 项）
  - 日志/脚本 `capture-*.log`、`probe-*.js`（含 `capture-hideshow-availability.log`）

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；隐藏/显示对象命令未真实执行（仅打开菜单并读取
disabled 状态）；诊断 FPS 为“暂无数据”、录制器未实际录制；TaskPane 抽屉内诊断实时
刷新/录制器读取/滚动未测；设计树颜色只做软件截图观察；299 个 label 改动仅单测/静态。

## 5. 与参考的剩余差距（下一轮候选）

1. `draw.kind.*.hint` 仍有大量“具名拒绝/本构建/未建模/not implemented”等开发文案；
   本轮只清理了 label，hints 需下一批治理。
2. Heads-up 仍缺 Scene/View Settings 真实命令组；Hide/Show 现在为单 eye 下拉，但
   隐藏/显示命令真实运行效果未测；Appearance 仍是单命令按钮。
3. Task Pane 只剩“选项”是 action；诊断/录制器在 350px 抽屉的真实排版/滚动/录制交互
   未验证；顶部 52px chrome 条是自有 outline 方案。
4. 设计树 cutlist/component/mate/weldment 行颜色在抽查 fixture 中无样本，仅 helper/源码
   与测试覆盖；颜色对比未用官方采样校准。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
