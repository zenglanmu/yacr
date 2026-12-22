# 概念域 SketchUp 风格 UI 第二轮 + AI 插件 dev 修复（2026-12-23）

本轮先修复截图里出现的 **“AI 助手插件加载失败”** 模态提示（开发模式），随后按 4 个
并发 worktree lane 完成 SketchUp 2026 风格的第二轮界面：Preferences 窗口、Model Info
窗口与状态栏入口、真实 Tags/标记 管理器、Materials 面板 Select 页。

**证据边界**：本轮运行了前端 `npm test`（tsc + Node 契约测试）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，并在真实 Linux 宿主（Wayland native-below，Quadro P620）
用内嵌 dist 的 yacr 截取 1920×1011 合成窗口截图人工审阅。没有许可参考截图的逐像素
diff、真实 OS 鼠标点击或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**。

## 1. AI 插件开发模式加载失败（用户截图问题）

- 现象：Vite 开发模式（页面 `http://localhost:1420/`）启动 Linux yacr 后弹出
  “暂不支持编辑 / AI 助手插件加载失败。请检查宿主日志或重新安装应用。”，并挡住界面；
  `uiPluginLoadError() === 'plugin.load_failed: ai-agent'`，全局
  `__YACR_UI_PLUGIN_AI_AGENT__` 未定义。生产 `custom-protocol`
  （`tauri://localhost`）下不出现。
- 根因：`apps/desktop-ui/src/plugins/ui-plugins.ts` 的 `loadBundledUiPlugin` 解析出了
  本次加载的 `doc`，但 `pluginUrl(relative, deps)` 只读
  `deps.baseUri ?? deps.document?.baseURI ?? 'tauri://localhost/'`，调用方没有传
  `deps.document`，所以 **开发模式也总是注入 `tauri://localhost/plugins/ai-agent.js|css`**。
  真实探测：`location.href/baseURI = http://localhost:1420/`，而 DOM 中 script 标签为
  `tauri://localhost/plugins/ai-agent.js`；`fetch('/plugins/ai-agent.js')` 200。
- 修复（commit `97c541e90`，`fix/plugin-dev-base`）：`pluginUrl(relative, deps, doc)` 使用
  本次解析出的 `doc`（优先级 `deps.baseUri ?? doc?.baseURI ?? 'tauri://localhost/'`），
  脚本/样式都走同一解析；未改插件 ABI/脚本名/CSP/Rust 端。新增回归测试覆盖：
  `document: { baseURI: 'http://localhost:1420/' }` 无 `baseUri` 时注入
  `http://localhost:1420/plugins/ai-agent.css|js`；显式 `baseUri` 仍优先；无 document 才
  回退 `tauri://localhost/`。
- 复验：`node --test test/agent-plugin.test.ts` 11 passed；Vite dev + Linux yacr 探测
  返回 `pluginError: null`、`__YACR_UI_PLUGIN_AI_AGENT__: object`、无失败提示。
- 生产模式截图同样不再出现该模态；截图中的 AI 助手加载失败提示不再复现。

## 2. 四个 lane

### 2.1 Preferences 窗口（prefs）

- 新增 `ConceptPreferencesDialog`（自门控、fixed 覆盖层，不在组件内 portal）、
  `preferences-dialog.ts` store、`preferences-draft.ts` 草稿 helper、
  `preferences-shortcuts.ts` 只读快捷键表、`concept-preferences.css`（704×410 常规页/
  492 内容页；标题栏 31px #4c4a48；侧栏 114px；底部 OK/Cancel）。
- 10 个分类按官方顺序：Accessibility、Applications、Compatibility、Drawing、Files、
  General、Graphics、Shortcuts、Template、Workspace（中英本地化，中文“辅助功能/应用
  程序/兼容性/绘图/文件/常规/图形/快捷键/模板/工作区”）。窗体标题“首选项/Preferences”，
  不显示品牌名。
- **真实行为**：Workspace 的“使用大工具按钮”复选框在 OK 时写
  `setConceptToolbarLargeIcons`；Reset Workspace 立即调用
  `resetConceptToolbarVisibility` + `setConceptToolbarLargeIcons(false)` +
  `setConceptToolbarTooltips(true)` + `resetConceptTrayPanels()`（Reset 是立即动作，
  Cancel 不回滚，已在测试固定）。Shortcuts 页读取 `CONCEPT_SHORTCUTS` 生成真实只读列表
  （含 Space、Shift+Z）并支持搜索过滤，编辑控件禁用。其余页按官方形状提供控件但禁用
  （中性 title `concept.preferences.unavailable`），不伪造保存。
- 草稿语义：Ctrl/OK 提交，Cancel/X/遮罩丢弃；焦点进入与恢复；Escape 关闭。
- 集成（Lane A 负责）：`SHELL_ACTIONS.conceptPreferences/conceptModelInfo` 和
  `PANEL_ACTIONS` 路由；`ConceptDialogs` 改为始终 portal 一个 fragment，包含 Toolbars
  （原有 store 门控）、Preferences、Model Info（后两者自门控）；Window 菜单
  `concept.window.preferences` 顺序改为 MODELINFO、PREFERENCES、DEFAULTTRAY；
  `ConceptModelInfoDialog` 按与 Lane B 的固定契约接入（`model-info-dialog.ts` 导出四个
  store 函数；`ConceptModelInfoDialog.tsx` 导出 `ConceptModelInfoDialog`）。

### 2.2 Model Info 窗口 + 状态栏入口（modelinfo）

- 新增 `model-info-dialog.ts` store、`ConceptModelInfoDialog.tsx`（约 474×396，深色
  标题栏、左侧 11 分类、右侧内容；自门控；Escape/焦点管理）、`model-info.ts` 映射 helper、
  `concept-model-info.css`。
- 分类：动画、分类、组件、鸣谢、尺寸、文件、地理位置、渲染、统计信息、文本、单位。
- **真实数据**：Statistics 显示 `entityCount`、groups/blocks/images/layouts/views/
  textStyles/dimStyles 的真实行数；File 显示 `documentLabel` 与存在的 documentProperties
  （title/author/subject/keywords/comments 的非空值；无文档时正常空态）；Units 只读显示
  `status.units` 的真实格式/精度/角度/方向。无真实存储的页面控件全部禁用并中性提示
  （“此版本不可用”/“Unavailable”），不显示假数值。
- 状态栏：`ConceptStatusBar` 左侧加入圆形 info 图标按钮（22×22），点击
  `openConceptModelInfoDialog()`；未添加 Geo-location pin 按钮（无真实地理位置界面，
  不伪造）。第一轮的错误/进度/Measurements 行为与测试不变（`concept-statusbar.test.ts`
  已补入口断言）。

### 2.3 Tags/标记 管理器（tags）

- 重写 `ConceptTagsPanel`（351 行）为真实标记管理器，仍使用自己的 `createLayersStore`
  （与 Layers 调色板隔离）。新增 `concept-tags.css` 与 fixture `sketchup-2026-tags.json`
  （行高 19px、表头 19px、工具栏 28px、眼 14px、色块 20×14、选中 #e0f0fa 等）。
- 交互：行可见性（`setVisible`）、`+` 新建名称输入（Enter 提交 / Escape 清空；
  `createLayer`，空/含 `"`/控制字符本地拒绝）、双击/铅笔行内重命名
  （Enter 保存、Escape 取消；`renameLayer`）、点按钮设为当前（`setActive`）、垃圾桶进入
  行内二次确认后 `deleteLayer`；所有写操作期间按 store `busy` 禁用；失败用宿主原话
  `role=alert`；空态/loading/waiting/error/no_document 语义保留；不伪造文件夹/搜索。
- 中文术语按官方资料改为“标记”（`concept.panel.tags` 等；en 保持 Tags）；一并新增 19 个
  `concept.tags.*` key。

### 2.4 Materials 面板 Select 页（materials）

- 新增 `MaterialsPanel.tsx`、`materials-panel.ts`、`concept-materials.css`；`tray-panels.tsx`
  的 `MaterialsBody` 改为薄 re-export，Body 分发不变。
- 外观：顶部深灰预览框（122px）+ 用真实材质颜色推导三面明暗的 CSS 立方体 + 只读材质名；
  Select/Edit 两页签；来源下拉（文档中/内置/全部，真实过滤，文档同名优先、大小写无关去重）；
  **5 列**立方体缩略图网格（选中蓝框 #2a7bd4 2px，悬停 title 名称）；保留 PAINT 点击涂色、
  MATERIAL NEW/COPY、Edit 重命名/颜色/透明度/纹理/删除、MATERIALS 报告、材质浏览器入口
  全部真实命令。Edit 页保留既有真实字段，不添加 PBR 伪字段。
- SketchUp 2026 的 Auto/Cube/Flat 缩略图模式以 **chrome-local 会话语义**实现（右键网格
  或齿轮菜单，module store，不写文档/不持久化，重载回到 Cube；Auto = 有真实纹理 key 时
  cube，否则 flat）；纹理只显示真实 key 指示，不伪造位图。
- 修复了自身测试中的两处问题后通过（见第 3 节）。

## 3. 集成测试与修复

合并后首次 `npm test` 3989 个测试中 3 个失败，均由各 lane 修复后复测通过：

1. `concept-materials-panel.test.ts`：helper 对 transparency=2 按注释 clamp 到 1 得
   opacity=0，测试原断言 1 → 改为 0；并补充越界/NaN 断言。测试对 helper 源全文做
   “不出现 localStorage” 正则，命中了注释文字 → 改为去注释后再断言。
2. `concept-preferences-dialog.test.ts`：`conceptPreferencesDraftFrom().largeIcons` 应为
   `.largeToolIcons`（draft 字段名），修正断言。

最终结果：

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 3989 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-D7HiLy2j.css 603.66 kB，index-DFgY-LpT.js 4.01 MB）

python3 scripts/check-i18n.py
  PASS: 9978 keys, 2 catalogs, keys/placeholders consistent, static references resolve

python3 scripts/check-file-size.py
  PASS: 6424 code files, limit 1000 lines

python3 scripts/check-file-naming.py
  PASS: no part<digits> path segments

cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: dev profile 编译通过（内嵌 dist）
```

新增测试：`concept-preferences-dialog.test.ts`、`concept-model-info.test.ts`、
`concept-tags-manager.test.ts`、`concept-materials-panel.test.ts`、fixtures
`sketchup-2026-preferences-dialog.json`、`concept-model-info-metrics.json`、
`sketchup-2026-tags.json`、`concept-materials-panel.json`；`concept-toolbars-dialog.test.ts`
与 `concept-statusbar.test.ts` 随宿主/状态栏改动同步更新。

## 4. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（`tauri/custom-protocol`、Wayland
native-below、Quadro P620 / Vulkan / Mailbox），打开 `fixtures/dwg/synthetic-four-lines.dwg`
并切换到 `concept`，用合成 DOM 脚本打开各窗口；`YACR_PROBE_CAPTURE_FULL` 产出
1920×1011 整窗合成截图并人工查看（截图仅用于审阅，不提交进仓库）：

- **Preferences（Workspace 页）**：窗口 704×493 左右，标题栏/左侧 10 分类/右侧
  “工作区”“使用大工具按钮”“重置工作区”/OK Cancel 均渲染正常，遮罩不影响原生画布
  几何；无品牌文字。
- **Model Info（Statistics 页）**：窗口 474×~380，11 分类、真实统计表（实体 4、布局 1、
  文字样式 1、标注样式 1 等）与禁用的 Purge/Fix 按钮显示正确；无品牌文字。
- **Materials（Select 页，来源切到“内置”）**：预览红立方体、名称 Red、Select/Edit 页签、
  来源下拉、5 列 12 个内置立方体缩略图、底部材质浏览器/材质报告入口均正常。
- **Tags（标记）**：`+ 新标记名称` 新建行、表头（名称/虚线）、当前标签行显示正常；
  行内眼睛/色块/名称/线型/设为当前/编辑/删除操作都在。
- 生产模式截图的 AI 插件失败模态已消失；第一轮顶部菜单/工具栏/默认面板/状态栏与
  Measurements 保持正常。

**仍为 NOT VERIFIED / 未实现**：

- 未做参考截图的自动像素 diff；上述为 1x 合成整窗截图的目视检查。真实 OS 鼠标/键盘、
  输入法、屏幕 DPI 缩放、其它平台运行时均未验证。
- Preferences 除 Workspace（真实）与 Shortcuts 只读列表外的页面为官方形状的禁用控件；
  Model Info 除 Statistics/File/Units 只读真实数据外的页面为禁用控件；没有新增 Rust/host
  设置存储。
- Tags 没有文件夹、搜索、导入/导出、多选；删除为行内二次确认；全部走现有 layers IPC，
  未新增命令。
- Materials 预览模式（Auto/Cube/Flat）仅 chrome-local 不持久化；不渲染真实位图纹理；
  Edit 页只保留既有字段（不新增 PBR/金属度/粗糙度等）。
- 未运行全量 Rust 工作区测试、clippy、wasm 检查与全量门禁（本轮前端改动为主、仅
  plugin URL 修复与 UI；Rust 仅编译验证过 app-linux 内嵌构建）；历史证据详见
  `docs/validation-sketchup-ui-2026-12-23.md` 与 `docs/handoff-archive/2026-12.md`。
