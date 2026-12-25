# 机械设计域 UI 复刻第 21 轮验收（2026-12-25）

本轮落地：Help 菜单增加可搜索的**帮助中心/命令参考**（真实命令+动作）；View 菜单增加
“显示/隐藏任务窗格”；FeatureManager component/body 行增加右键菜单（外观/隐藏/缩放）。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `bde4e2575` | Task Pane View 菜单开关：新增 `SHELL_ACTIONS.taskPane` + shell runAction `toggleCollapsed`；机械 View 菜单（VIEW_DISPLAY）新增 `显示/隐藏任务窗格`；复用 taskpane-ui-store 的折叠/展开语义（折叠清 content、展开恢复 rail），不新增命令/IPC/存储 |
| `63cf588c0` | component/body 行右键菜单：`row-context-menu.ts` 仅 component/body 生成 3 项（外观 MATERIALS、隐藏 HIDEOBJECTS、缩放 ZOOM OBJECT，icon/key 复用，enabled 由 canCommand）；右键先 `selectRow([row.id])` 成功后再打开共享 ContextMenu；与 feature/rollback 菜单互斥；onRun 只走 `shell.runCommand`；无新命令/IPC/存储 |
| `a002dd8ac` | 帮助中心：`mechanical-help.ts` 从 MECHANICAL_RIBBON_TABS + MECHANICAL_MENU 收集并去重真实 command/action（保留首项）；`help-center-store`；`SHELL_ACTIONS.helpCenter` + Help 菜单项；`MechanicalHelpCenter` 模态（搜索、类别、150 真实条目、Run 经 shell、空状态、焦点/Escape/backdrop/关闭）；Workspace 单挂载；新增 9 个中英 key |
| `f49806489` | 修正 Help Center 测试 About 行类别为 first-occurrence 的 `ribbon.file`（About 首次出现在共享 File Utilities） |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r21-2026-12-25/` |

## 2. 本轮界面与行为变化

- **帮助中心**：Help 菜单现在有“帮助中心/关于”。帮助中心对话框左侧类别（全部/特征/草图/
  装配体/工程图/评估/视图/选项/文件/编辑/视图/帮助——ribbon 与 menu 来源各保留一份），
  右侧搜索框和真实条目列表；每行图标/标签/只读命令 token/Run；command 按 `canCommand`
  禁用，action 走 shell runAction；运行后关闭；空结果 role=status；支持 Escape/backdrop/
  关闭/Escape 捕获/焦点陷阱与恢复。
- **View > 显示/隐藏任务窗格**：点击后 Task Pane 折叠为 24px（rail 隐藏内容），再点恢复
  26px；使用同一 taskpane-ui-store（折叠清 content、展开恢复 rail）；View 的“显示”组
  因条目多成为子菜单，任务窗格项位于其子菜单中。
- **组件/实体右键菜单**：component/body 行右键先选中该行，再弹出 3 项真实命令菜单
  （外观/隐藏对象/对象缩放，带图标）；feature 右键 6 项与 rollback 菜单保持互斥；
  disabled 项不执行；菜单打开时上下文工具栏隐藏。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5628 passed / 0 failed（含 tsc 多 tsconfig；第 20 轮 5604，本轮 +24）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D81KJiv8.css 761.64 kB
  dist/assets/index-BS70ikAF.js 4,494.38 kB
python3 scripts/check-i18n.py       PASS: 10608 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6834 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.73s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16/18 --timeout 75/80`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r21-2026-12-25/`。

- **帮助中心**（`mechanical-feature-history.ymodel`）：
  - Help 菜单 2 项 `帮助中心/关于`；点击后 dialog 存在、标题“帮助中心”、搜索框存在；
    类别 12 个（含 ribbon/menu 两份 视图/帮助）；初始真实条目 **150**；
    搜索“拉伸”后过滤为 `拉伸（EXTRUDE）`、`拉伸切除`；
- **Task Pane View 开关**：
  - View 一级有“显示”子菜单；进入后有 `显示/隐藏任务窗格`；点击后 rail 宽 24、
    再点恢复 26（左侧/右侧停靠与其它菜单未变）。
- **component/body 右键**：
  - 右击 body 行后先选中 `body:100`，菜单 3 项 `外观/隐藏对象/对象缩放` 全带图标。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r21-2026-12-25/help-center-search-full.png`
    （帮助中心对话框；搜索“拉伸”2 条结果）
  - `docs/evidence/mechanical-ui-r21-2026-12-25/row-context-menu-full.png`
    （实体行右键 3 项菜单与选择工具栏/树）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；帮助中心 Run 真实执行命令/关闭、搜索输入法/焦点陷阱
的完整键盘流程未测（只输入搜索、验证过滤）；View 开关的 24/26px 为真实宿主矩形；
component/body 菜单命令真实执行/拒绝/撤销未测；component 行无当前 fixture，只有源码/
model 覆盖。

## 5. 与参考的剩余差距（下一轮候选）

1. 帮助中心类别包含 ribbon 与 menu 两份“视图/帮助”分类名，重复但来源真实；可后续按
   统一类别合并，但不伪造帮助条目；目前只列命令/动作，没有官方帮助主题/教程。
2. 帮助中心 Run 直接执行并关闭；未做官方命令搜索/F1 主题跳转/文档。
3. component/body 右键仅 3 个真实命令；无官方 Properties/Delete/Replace 等（未接/需输入
   或确认）；component 行真实 fixture 未验收。
4. View > 显示子菜单由条目阈值触发；Task Pane 开关只在机械 View 菜单，无状态勾选。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
