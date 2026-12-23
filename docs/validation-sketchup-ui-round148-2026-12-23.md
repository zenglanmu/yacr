# 概念域 SketchUp 风格 UI 第二十八轮（2026-12-23）

本轮 2 个并发 worktree lane：拆分 `ConceptPreferencesDialog.tsx`、拆分
`ConceptModelInfoDialog.tsx`（均释放 1000 行上限压力，行为不变）。主控合并、运行前端
测试/构建/门禁，并在真实 Linux 宿主截图审阅。另对上一轮顶栏 Search/Extension Manager
与 Scenes 播放动画做了合成 DOM/IPC 探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图/合成 DOM 探针人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS
鼠标/键盘/拖拽、DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT
VERIFIED**；无真实 WebView 重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Preferences 对话框拆分（prefs-split）

- `ConceptPreferencesDialog.tsx` 848→648 行：把禁用/静态页面 `AccessibilityPage`/
  `ApplicationsPage`/`GraphicsPage`/`TemplatePage` 与 `DisabledCheck`/`unavailable`
  迁移到新 `ConceptPreferencesStaticPages.tsx`（216 行；逐字节迁移，仅 `function` →
  `export function` 与 imports/注释）；新模块只 import react + `Translator` 类型，无
  shell/invoke/useState/store/localStorage，无回指 dialog。
- Dialog 保留全部共享状态与写入逻辑（draft/baseline/loadPhase/loadError/busy/error/
  pageRefs/statusErrorRef、settings 读取/写入/settle/confirm/resetWorkspace、PAGES 页序、
  sidebar/键盘导航/Esc/遮罩/footer/OK/Cancel、renderPage 调度）；General/Compatibility/
  Drawing/Files/Shortcuts/Workspace 页面仍直接 import 与渲染；对外导出
  `ConceptPreferencesDialog`/host `ConceptToolbarsDialog` import 不变；无新 IPC/Rust/
  i18n/CSS 改动，props/文案/aria/错误行为未改。
- 测试：`concept-preferences-dialog.test.ts` branding/禁用词扫描加入新文件；
  `concept-preferences-settings.test.ts` GeneralPage 切片终点改（因 GraphicsPage 移走）
  但语义仍只切 GeneralPage；新增 148 行 `concept-preferences-split.test.ts`（结构：
  Dialog 具名导出/`if (!open) return null`/host import 兼容；新模块 6 具名导出；Dialog
  import 集精确；新模块无 state/IPC/shell/localStorage；状态所有权逐项；4 个 live page
  import/PAGES/selectConceptPreferencesPage/Cancel/footer/CSS 保留；两文件 <1000 行）。
  **边界**：行为零变更；未删/放宽断言；测试未在 lane 运行（主控全量通过）。

## 2. Model Info 对话框拆分（modelinfo-split）

- `ConceptModelInfoDialog.tsx` 812→670 行；新增 display-only 模块：
  `ConceptModelInfoControls.tsx`（85 行：Group/DisabledCheck/DisabledSpinbox/
  DisabledButton）、`ConceptModelInfoStaticPages.tsx`（76 行：AnimationPage/
  ClassificationsPage/GeoPage）、`ConceptModelInfoSidebar.tsx`（54 行：
  ConceptModelInfoSidebar 11 分类 tablist，只接 props）。
- Dialog 保留共享 store（useSyncExternalStore open/active）、activeRef/tabRefs/
  EMPTY_TAB_REFS/focusCategory/onCategoryKeyDown/Escape/focus 恢复 effect、renderPage 全
  11 分支、titlebar/layer overlay；CreditsPage/RenderingPage/StatisticsPage/UnitsPage
  仍留 Dialog（Units 的 draft/busy/error 与真实 UNITS submit 漏斗不变）；新增
  registerTab 仅等价包装 tabRefs.current[id] 传侧栏。新模块不 import dialog/shell/store，
  无 state，无循环 import；未改 model-info*.ts helper/i18n/CSS/Rust。
- 测试更新：`concept-model-info.test.ts`（tablist/tab/CATEGORIES/categories 断言改读
  Sidebar；group keys 合并 StaticPages 源；banned 列表加入新模块；dialog 挂载 Sidebar）、
  `concept-model-info-actions.test.ts`（GeoPage 切片改读 StaticPages；select handler 断言
  侧栏 onClick + dialog onSelect；dialog case/渲染断言保留）、`concept-model-info-credits`
  （Credits 切片终点改；tablist 改读 Sidebar + dialog 挂载；banned 加新模块）、
  `concept-model-info-file.test.ts`（banned 加新模块）；新增 215 行
  `concept-model-info-split.test.ts`（新模块具名导出/旧文件不再定义/import+render/精确
  import 集与无循环/新模块 display-only/Dialog 状态+Units 状态保留/Dialog ≤750 行且新文件
  <1000）。**边界**：行为零变更；未删/放宽断言；未在 lane 运行测试。

## 3. 主控额外探针（上一轮顶栏/场景能力，当前 dist）

- **Search 顶栏按钮**：合成 DOM 点击“搜索命令”后 `document.activeElement.id` =
  `infocenter-search-input`（真实聚焦 InfoCenter 搜索框）。
- **Extension Manager 顶栏按钮**：合成 DOM 点击“扩展管理器”后打开真实 Options 对话框
  （含 文件/显示/…/插件 等页）。
- **Scenes 播放动画**：合成创建 Alpha/Beta 两场景并展开 Scenes，播放按钮启用
  （`playEnabled:true`）；点击后等待 2.2s，`cad_scenes` 回读两场景（Alpha/Beta，
  Model·SHADED），播放结束按钮回 Play（`stopVisible:false`）。
- 均为合成 DOM/IPC 探针，不是真实鼠标/键盘或完整视觉验收。

## 4. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4584 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-D8Am2cW-.css 704,037 B；index-DhDEzmyI.js 4,336,970 B）

python3 scripts/check-i18n.py       PASS: 10502 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6543 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4584/0）。新增/更新测试：
`concept-preferences-split.test.ts`、`concept-preferences-dialog.test.ts`、
`concept-preferences-settings.test.ts`、`concept-model-info-split.test.ts`、
`concept-model-info.test.ts`、`concept-model-info-actions.test.ts`、
`concept-model-info-credits.test.ts`、`concept-model-info-file.test.ts`。

## 5. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Preferences / Model Info 对话框；`YACR_PROBE_CAPTURE_FULL`
产出 1920×1011 合成整窗截图并人工查看（不提交）：

- **Preferences Workspace**：拆分后仍显示“使用大工具按钮”“导航”（3 个勾选）、“工具栏”
  （显示入门工具栏/显示大工具集）、“重置”（重置工作区），布局未变。
- **Model Info（统计信息页）**：拆分后侧栏 11 分类、当前“统计信息”页计数表（实体 4、
  组 0、组件定义 0、图像 0、布局 1、命名视图 0、文字样式 1、标注样式 1）及清除/修正
  按钮正常，布局未变。
- Search/Extension Manager/Scenes 播放探针见 §3；真实鼠标/键盘点击与像素验收仍
  NOT VERIFIED；前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变的拆分
（未新增用户功能/命令/IPC/i18n/CSS）；Search/Extensions/Scenes 探针为合成 DOM/IPC；
未做真实 DOM 交互/像素验收；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
