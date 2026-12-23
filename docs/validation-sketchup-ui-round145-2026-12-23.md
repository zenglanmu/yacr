# 概念域 SketchUp 风格 UI 第二十五轮（2026-12-23）

本轮 2 个并发 worktree lane：Getting Started 顶栏搜索按钮、Section Plane 加入 Large
Tool Set 工具栏（共享真实子菜单）。主控合并、运行前端测试/构建/门禁，并在真实 Linux
宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Getting Started 顶栏搜索按钮（topbar-search）

- `toolbar.ts` 新增 `CONCEPT_TOP_SEARCH_ID='concept.search'` 与 top-only `TOP_SEARCH`
  （labelKey `infocenter.search_label`、icon `search`、action
  `SHELL_ACTIONS.conceptSearch`）；`CONCEPT_TOP_TOOLBAR` 最前新增独立 `search` group
  （其后保留原 select/draw/edit/measure/navigate 顺序）；未加入 `CONCEPT_TOOLBAR` 左栏/
  COMMAND_CATALOG/快捷键默认表。
- `ribbon/actions.ts` 新增 `SHELL_ACTIONS.conceptSearch='conceptSearch'`（chrome-local，
  无 command/IPC）；`shell-value.ts` `runAction` 新增 `action==='conceptSearch'` 分支调用
  现有 `focusInfoCenterSearch()`（复用第 11 轮 InfoCenter 稳定 id/guard/select；未改
  InfoCenter、无新搜索框/状态/IPC/假 command）。`ConceptTopToolbar` 复用现有
  `TopToolButton`/`itemEnabled`/`runItem` 渲染，无变体 caret；title/aria 走现有机制。
- `concept-chrome-parity.test.ts` 更新顶栏 group/item 顺序期望（search 最前）；新增
  `concept-topbar-search.test.ts`（141 行）：Search 位于最左 group/字段/action token、
  无 command/standardView/variants/pendingKey；不入左栏/命令目录/快捷键表；源码接线
  Ribbon action 分支先于 command、itemEnabled action 恒真、shell-value 调
  focusInfoCenterSearch 且无 invoke/submitCommand/runCommand；i18n 复用
  `infocenter.search_label`（搜索命令/Search commands）；无新 CSS（复用
  `.concept-topbar__button` 31px）。**边界**：Search 是 `CONCEPT_TOP_TOOLBAR` 唯一不在
  `CONCEPT_TOOLBAR` 的 action；点击/焦点依赖真实 DOM InfoCenter 输入可见，隐藏/缺失/无
  document 时 helper 安全返回 false；未做真实 WebView 点击验收。

## 2. Section Plane 加入 Large Tool Set（section-toolbar）

- 新 `section-menu.ts` 共享定义 `SECTION_PLANE_ITEM`/`SECTION_PLANE_VARIANTS`：父项
  保留裸 `SECTIONPLANE` toggle，5 个真实 command 变体（ON/OFF/TOGGLE/LIST/CLEAR），
  SET 为 `SHELL_ACTIONS.conceptSectionPlane` action（打开既有数值对话框，不伪造坐标
  command）。`menus.ts` 删除重复定义改为 import 共享 item；View > Display 子菜单结构/
  顺序/行为不变。
- `toolbar.ts`：在 `concept.camera` 组末尾（LOOKAROUND 后）加入共享 `SECTION_PLANE_ITEM`
  （官方 Large Tool Set 的 Section Plane 位置）；现有分组顺序/其它 item/
  `CONCEPT_TOP_TOOLBAR` 未改；未向 `CONCEPT_COMMAND_TOOL_KEYS` 添加映射（父项/变体为
  瞬时命令/action，不误高亮）；复用现有 `DomainToolbar`/`ConceptVariantButton` 变体渲染
  与 `runItem` 分发，未改 TSX/CSS/i18n。
- 测试更新 `concept-domain`（toolbar 位置/共享 identity/Top bar 未改/分组顺序）、
  `concept-menu-toolbar-admission`（工具栏真实 command/action 准入、variants 与 View
  菜单同一定义、SET 对话框 action 接线）、`section-plane`（toolbar+菜单共享同对象、
  无假 active、Help/快捷键集合去重与顺序、源码无直接 invoke/重复定义）、
  `concept-help-center`/`concept-shortcuts-edit`/`concept-tool-feedback`（唯一 Help 条目/
  label/category、快捷键可绑定且无 SET、瞬时 toggle 不亮）、`concept-toolbar-variants`
  （允许 toolbar 唯一非 Getting Started split Section Plane，保留顶栏首项重复校验）、
  `concept-tool-feedback.json`（instantCommands 加入 SECTIONPLANE + 5 变体）。
  **边界**：变体/下拉完全复用现有渲染路径未改；Help/Shortcuts 的 SECTIONPLANE 系列现在
  从 toolbar 首次收集（顺序移至 Camera 组之后），命令集合/label/category/去重保持真实
  且菜单/工具栏共享同一定义；未做真实 DOM/截图验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4559 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-D8Am2cW-.css 704,037 B；index-D8twP0Uy.js 4,332,087 B）

python3 scripts/check-i18n.py       PASS: 10498 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6532 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4559/0）。新增/更新测试：
`concept-topbar-search.test.ts`、`concept-chrome-parity.test.ts`、
`concept-domain.test.ts`、`concept-menu-toolbar-admission.test.ts`、`section-plane.test.ts`、
`concept-help-center.test.ts`、`concept-shortcuts-edit.test.ts`、
`concept-tool-feedback.test.ts`、`concept-toolbar-variants.test.ts`、
`concept-tool-feedback.json`。

## 4. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本切换 concept 域并读取顶栏按钮；`YACR_PROBE_CAPTURE_FULL` 产出
1920×1011 合成整窗截图并人工查看（不提交）：

- **Getting Started 顶栏**：最左出现搜索（magnifier）按钮，随后 Select/绘制/编辑/测量/
  导航分组顺序保持；顶栏整体高度/布局未变；右侧默认面板正常。
- **Large Tool Set**：Section Plane 项加入 Camera 组末尾，由共享 `SECTION_PLANE_ITEM`
  渲染（文字/变体在源码/测试覆盖）；截图未细查其图标/下拉；Section Plane 子菜单/
  对话框/搜索按钮点击焦点未做真实 DOM 点击验收，仍 NOT VERIFIED；前几轮界面回归正常，
  无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Search 是 top-only action（不
入左栏/命令目录/快捷键表），点击依赖 InfoCenter 输入存在/可见；Section Plane 工具栏
项共享菜单定义、变体渲染未改，Help/快捷键顺序随工具栏收集顺序变化；未做真实 DOM 点击
验收；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
