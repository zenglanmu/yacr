# 概念域 SketchUp 风格 UI 第十七轮（2026-12-23）

本轮 3 个并发 worktree lane：自定义托盘停靠左/右（官方 Tray Position）、浮动临时托盘
标题右键菜单、View 菜单 Grid/UCS 真实勾选状态。主控合并、修复坞站测试断言、运行前端
测试/构建/门禁，并在真实 Linux 宿主做合成 DOM 探针/截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图与合成 DOM 探针（非真实鼠标/键盘）。没有参考截图逐像素 diff、真实 OS 鼠标/
键盘/拖拽、DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；
无真实 WebView 重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. 自定义托盘停靠左/右（tray-docking）

- `tray-layout.ts`：`ConceptTray` 增加 `dock: 'left'|'right'|null`（默认 null）；新增
  `ConceptTrayDock`、`setConceptTrayDock(id, dock)`（未知/Default/非法/无变化安全且保持
  快照身份/不通知；变化经 publish 持久化；保留浮动 position）、`dockedConceptTrays(side)`；
  create/makeTray 默认 null；reset/delete/visible 兼容。`tray-storage.ts` 序列化/解析
  `dock`（缺失/非法→null，旧数据兼容）并 roundtrip。
- `ConceptCustomTrays.tsx` 导出 `CustomTrayPanel` 复用；浮动宿主只渲染 `dock===null`
  且 visible 的自定义托盘；标题/面板右键菜单底部新增真实“停靠到左侧/停靠到右侧/取消停靠
  （浮动）” menuitem（当前项 aria-current+✓+is-current；点击 `setConceptTrayDock` 并关
  菜单）；Default Tray 未改。
- 新 `ConceptDockedTrays.tsx` + `concept-docked-trays.css`：左右 rail 从 store 读取该侧
  `docked && visible` 托盘，空侧 return null 不占位；每列纵向堆叠多托盘（flex column +
  overflow-y auto，250px）；托盘标题栏名称、取消停靠（pin）、关闭
  （`setConceptTrayVisible(false)`）、右键停靠/面板清单；面板复用 `CustomTrayPanel`，
  支持折叠、关闭、Alt+↑↓、托盘内拖拽重排、跨托盘/Default Tray 拖入拖出、右键菜单；无
  浮动窗口标题拖动/位置逻辑。
- `components/Workspace.tsx`：仅概念域桌面、非 start/viewer 时挂载左 rail（`DomainToolbar`
  之后、canvas 之前）与右 rail（canvas 之后、`DomainTray` 之前）；其它域不变。`ManageTraysDialog`
  选中自定义托盘新增“停靠位置：左侧/右侧/浮动” role=radiogroup 真实选择
  （`setConceptTrayDock`）。
- 新增 `concept-docked-trays.test.ts`（Store 设置/未知/Default/非法/无变化身份/通知/
  position 保留/visible/delete/reset/Make Tray 浮动/持久化 old+invalid/浮动过滤/rail
  源码/Workspace 左右放置/Manage 选择/CSS/i18n/BANNED/无 IPC），更新 `concept-custom-
  trays`/`concept-tray-persistence` 测试；i18n +9（`concept.tray.dock_*`/`concept.trays.
  dock_*` 中英）。**边界**：Default Tray 仍固定右侧；仅 14 个内置 CONCEPT_TRAY 面板的
  自定义托盘；移动端 `shell.mobile` 不挂载 rail 且浮动宿主不渲染已停靠托盘（可在 Manage
  Trays 切回浮动）；clean screen 沿用现有 DomainTray/DomainToolbar 行为；停靠列无标题
  拖动/列宽缩放；面板拖拽已接线但未做真实 DOM 拖拽验收；无新 IPC/Rust。

## 2. 浮动临时托盘标题右键菜单（floating-header-menu）

- 第 7 轮已有标题 Make Tray；本轮补齐官方语义：`floating-panels.ts` 新增纯模型
  `conceptFloatingTrayMenuModel(panelId, panels?)`（Make Tray + Close；仅已知/可见/
  floating 面板启用 Make Tray；仅 floating 启用 Close；未知/非 floating disabled）。
- `ConceptFloatingTrays.tsx` 标题栏 `onContextMenu`（preventDefault/stopPropagation，不
  触发拖动/停靠/关闭；右键 `button!==0` 不走 pointer drag）；菜单复用
  `concept-tray__menu` + `placeContextMenu`：role=menu/menuitem、aria-label、
  disabled/aria-disabled、首项 focus、Arrow/Home/End、Enter/Space 原生按钮、Escape/Tab
  关闭、外点 pointerdown capture、blur/resize/scroll 关闭并恢复窗口焦点；菜单打开时窗口
  Escape 被 guard（先关菜单不关窗）。Make Tray 复用 `suggestConceptTrayName(t)` +
  `makeConceptTrayFromPanel`；store 返回 null 时保留临时窗/菜单并 role=alert 中性提示
  （不关闭、不假成功）；Close 调用真实 `closeConceptTrayFloatingPanel`。CSS 禁行/错误行
  样式；i18n +1 `concept.floating.make_tray_failed`；新增 330 行测试，更新 tray-drag/
  custom-trays 精确断言。**边界**：store 拒绝只返回 null、无原因文案，UI 显示中性目录
  拒绝句而非宿主原话；仍为页面内上下文菜单非 OS 窗口菜单；未做真实 DOM/WebView 点击。

## 3. View 菜单 Grid / UCS 真实勾选（view-menu-checks）

- 新 `view-menu-state.ts`：`conceptViewMenuChecked(item, status)`——`GRID` 读
  `status.gridEnabled`（仅 boolean 返回 true/false；缺失/非布尔/无 status→undefined）；
  `UCSICON` 读 `status.ucs.iconVisible`（真实字段，`cad-status-types.ts` CadUcs/
  `cad-status-parse.ts` 校验；缺失/非布尔→undefined）；其它行 undefined；
  `conceptMenuChecked(item,status) = conceptTrayMenuChecked(item) ?? conceptViewMenuChecked
  (item,status)` 合并 Default Tray 面板勾选。`DomainMenuBar` 仅 concept 传
  `menuChecked={conceptChecked}`（`conceptChecked` 用当前 `shell.status`），非 concept
  undefined；无本地状态/新 IPC/命令/Rust/i18n。
- 注意：GRID 行 command `GRID`（ToggleGrid 切换 gridEnabled）；UCSICON 行 command 仍是
  `UCS`（报告/列表当前 UCS，**不切换图标可见性**；图标由真实 `UCSICON ON|OFF` 写入），
  本轮只让行显示真实 host 图标状态，不改命令语义。新增 201 行
  `concept-view-menu-checks.test.ts`，更新 menu-shortcuts/tray-label/tray-submenu 的
  resolver 源码断言。**边界**：无文档时按真实 status 值（若 payload 有 false 仍显示未
  勾选）；UCSICON 菜单行勾选显示图标可见性但点击仍执行 UCS 报告——命令与勾选语义不完全
  一致，后续可改为 UCSICON ON/OFF 子菜单或其它真实切换；未做真实 DOM/截图。

## 4. 集成修复与最终验证

- 合并后 `npm test` 1 处失败：`concept-docked-trays.test.ts:145` 对 `void` 的
  `setConceptTrayPanelVisible` 做 `assert.equal(..., true)` → 改为仅调用并保留后续 store
  状态断言（隐藏后 panelIds 为空、显示后回 Default、rail 保持）；检查同文件其它 boolean
  helper 断言无误；复测全绿。

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4461 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-Dowa-KA9.css 695,109 B；index-DMmVQ1tf.js 4,285,853 B）

python3 scripts/check-i18n.py       PASS: 10420 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6518 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试与 fixtures：`concept-docked-trays.test.ts`、
`concept-custom-trays.test.ts`、`concept-tray-persistence.test.ts`、
`concept-floating-tray-menu.test.ts`、`concept-tray-drag.test.ts`、
`concept-view-menu-checks.test.ts`、`concept-menu-shortcuts.test.ts`、
`concept-tray-label.test.ts`、`concept-tray-submenu.test.ts`。

## 5. 真实 Linux 宿主截图与探针审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开界面并回读；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成
整窗截图并人工查看（不提交）：

- **自定义托盘停靠左端到端探针**：Window > 管理托盘 → 新建 “Pro” → 勾选“材质” → 停靠
  位置选“左侧” → 关闭管理托盘。截图确认：左工具栏右侧出现 250px 左停靠列“Pro”，内含
  折叠的“材质”面板标题（带关闭 X）；Default Tray 中“材质”已移出；画布自动收缩、左右
  布局未溢出。证明前端创建托盘/移动面板/停靠/Workspace rail 真实生效（合成 DOM，非真实
  鼠标）。探针后已清除 `yacr.concept.trayLayout` localStorage，避免污染后续会话。
- **Preferences Files 支持路径端到端探针**（本轮额外）：Preferences → 文件 → 输入
  `/tmp/probe-support` → 添加 → 确定；`cad_settings.supportFileSearchPaths` 回读包含该
  路径；随后清理探针恢复为空数组（不残留用户设置）。
- **浮动临时托盘标题右键菜单**、**View 菜单 Grid/UCS 勾选** 未做真实 DOM 点击/截图验收；
  由 Node 契约/源码断言覆盖，仍 NOT VERIFIED；前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Default Tray 仍固定右侧、不
支持 Default 停靠；移动端不显示停靠 rail（可 Manage Trays 切回浮动）；停靠列无列宽
缩放/标题拖动；UCSICON 菜单行命令仍为 UCS 报告、勾选显示图标可见性但不切换图标；浮动
菜单拒绝只显示中性提示；未做真实拖拽 DOM 验证；本轮无 Rust 改动，未运行全量
Rust/clippy/wasm 门禁。
