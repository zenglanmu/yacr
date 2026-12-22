# 概念域 SketchUp 风格 UI 第九轮（2026-12-23）

本轮 4 个并发 worktree lane：Scenes 共享激活 + Update Scene、工具栏活动工具高亮 + 快捷键
提示、Materials 预览模式持久化、Preferences Workspace 工具栏可见性开关。主控合并、修复
夹具问题、运行测试/构建/门禁，并在真实 Linux 宿主截图与一次合成 DOM/IPC 写入回读探针
审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。另做过一次 Model Info File 合成的 DOM 输入→`DWGPROPS`→
`cad_status` 回读探针（真实 webview/host，非真实鼠标）。没有许可参考截图的逐像素
diff、真实 OS 鼠标/键盘/拖拽、DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web
**NOT VERIFIED**；持久化仍只做 Node mock-storage 契约验证，**没有真实 WebView 重启验收**。

## 1. Scenes 共享激活 + Update Scene（scenes-active）

- 新增 `active-scene.ts` chrome-local 会话内存 store（subscribe/snapshot/
  useSyncExternalStore）：按 `documentLabel` 绑定（切文档清空，同文档重挂载保留）；
  `setActiveScene` 只接受已绑定文档且确认后的名字；`syncActiveSceneScenes` 在新鲜列表不含
  active 时清空；初始/未知保持 null，不猜。
- `ConceptSceneTabs.tsx` 删除本地 active，改用共享 store；恢复在 transition accepted 后设
  active，保存新场景在新鲜读确认 row 后设 active；读列表清理不存在 active。Scenes 面板
  （`tray-display-bodies.tsx` ScenesBody）同样改用共享 active，并新增真实底部
  “更新场景/Update Scene”：active 存在且可命令/非 busy/已读到且 `shell.canCommand
  ('SCENE')` 时启用，否则禁用+中性 title；点击 `sceneUpdateCommand(active)` →
  `SCENE SAVE <active>` 经唯一 `shell.submitCommand`；accepted 后仅刷新，不改 active、
  不显示本地成功/修改提示；失败按宿主原话（`update_failed`）；`scene.unchanged` no-op
  不谎报；tabs 与面板高亮同步。
- `scenes-panel.ts` 新增 `update` action/`sceneUpdateCommand`（空/控制字符拒绝、沿用 save
  语法不引号转义）/失败文案分支；CSS 底部按钮样式；i18n +4（update/update_unavailable/
  update_failed/update_unconfirmed）。新增 `concept-scenes-active.test.ts`，更新
  `concept-scenes-panel.test.ts` 旧说明。
- **边界**：宿主无 active scene 字段，初始恒未知；命令行直接 `SCENE RESTORE/DELETE` 无法
  得知名字，直接 restore 新名不会自动点亮（tab/面板确认后才设置），删除后经重读列表
  清理；`scene.unchanged` 无独立“未变化”提示；截断列表按当前展示行判断。

## 2. 工具栏活动工具高亮 + 快捷键提示（tool-feedback）

- `toolbar.ts` 新增显式 `CONCEPT_COMMAND_TOOL_KEYS` 映射（按 host routing/工具 key：
  LINE→draw.line、ARC→draw.arc、RECTANG、SKETCH→draw.freehand、DIST/PROTRACTOR→measure.*、
  PASTECLIP→draw.pasteclip、CAMERA/WALK/LOOKAROUND、RECTANGROTATED/PIE 等；瞬时命令
  ERASE/MATERIALS/ORBIT/PAN/FIT/solid/file/clipboard 等不入表）；新增
  `conceptToolKeyForCommand`、`conceptItemActive`（Select 仅在无 tool 时 active；其它只按
  自身 command 匹配；pending/standardView/未知/空 tool key 不亮）、`conceptToolTooltip`。
- `shortcut-overrides.ts` 仅新增 `activeShortcutForCommandIn`（覆盖优先、默认禁用 null
  处理）与 `shortcutKeyLabel`（l→L、Shift+Z 原样），未改 store/编辑语义。
- `ConceptTopToolbar.tsx` 的 `TopToolButton` 用 `conceptItemActive` 高亮真实活动工具，
  局部 `useSyncExternalStore` 订阅快捷键覆盖，tooltip 显示 `标签 (L)` / `标签 (Shift+Z)`，
  `aria-pressed` 对活动工具为 true；`DomainToolbar.tsx` 仅 concept 域使用同一 helper/
  订阅，其它域保持原 `select && !toolActive` 行为且不读取 concept shortcut store；左侧
  hintKey 工具在有快捷键时为 `label (key) — hint`，无快捷键保持原 hint/label；自定义
  工具栏复用 `TopToolButton` 自动获得反馈；未新增 i18n key；CSS 沿用已有 `.is-active`
  可见样式。新增 `concept-tool-feedback.test.ts` + fixture，更新
  `concept-chrome-parity.test.ts`。
- **边界**：仅 concept 域；tool 映射为显式已确认清单；变体父项仅在自身 command 匹配时
  高亮（下拉选 ARC2POINT/RECTANGROTATED 时父按钮不亮，Drawing 组实际项亮）；Select 无
  快捷键后缀（Space 不在 command store）；无真实绑定不显示假快捷键；每按钮局部订阅
  （仅 concept）。

## 3. Materials 预览模式持久化（materials-mode）

- 新增 `material-preview-storage.ts` versioned chrome-local 存储（key
  `yacr.concept.materialsView`，version 1，`{version,mode}`；mode 仅 'auto'|'cube'|'flat'；
  损坏/未知/旧版本/超长（>1024）回退 Cube；storage 缺失/抛错静默内存降级；纯
  serialize/parse + 注入/清理 hook + load/save/clear/read/write；无跨 tab 同步、无
  文档/IPC）。
- `materials-panel.ts` 模式类型/列表移入 storage 并 re-export；首次访问懒恢复；设置仅在
  合法且真实变化才写并通知，no-op/非法不写不通知；新增 `resetMaterialThumbnailMode`（回
  Cube 并清键）与 `reloadMaterialThumbnailModeFromStorage()`（测试/reload helper）；更新
  过期 session-only 注释。`MaterialsPanel.tsx` Select/Edit 顶部预览共享同一
  thumbnailMode（cube 走 renderCube，flat 画真实颜色/透明度平面块），Select 网格与
  齿轮/右键菜单既有接线不变；CSS 加 flat 预览宽度；更新
  `concept-materials-panel.test.ts` 旧“无持久化”断言；新增
  `concept-materials-persistence.test.ts`。
- **边界**：读取损坏不主动回写（下次真实切换覆盖）；storage 不可用刷新后回默认；reset
  删除键并回 Cube；Edit 预览现按 mode 显示；无真实 WebView 重启验收。

## 4. Preferences Workspace 工具栏开关（workspace-prefs）

- 新增 `ConceptWorkspacePage.tsx`（89 行，从 `ConceptPreferencesDialog.tsx` 抽出，对话框
  825 行）：订阅 `toolbar-prefs` store（`useSyncExternalStore`），新增“工具栏”分组：
  “显示入门工具栏/Getting Started toolbar”（`checked=!hidden.includes('gettingStarted')`
  → `setConceptToolbarVisible('gettingStarted', checked)`）与“显示大工具集/Large Tool
  Set”（`largeToolSet`）两个真实复选框；即时生效、与 Toolbars 对话框共用同一持久化
  store，不写第二份状态、无禁用/假状态；现有大工具按钮仍走草稿/OK/Cancel，Reset
  Workspace 仍走既有 `onReset`，订阅自动同步开关。i18n +3（toolbars_section/
  show_getting_started/show_large_tool_set）；新增 `concept-workspace-prefs.test.ts`
  11 tests，更新 `preferences-draft.ts` 注释。
- **边界**：两个可见性开关即时生效并持久化，Preferences 的 Cancel/X/遮罩/Esc **不回滚**
  它们，只有大工具按钮维持 OK 提交/Cancel 丢弃；toolbar id 是真实 union；storage 不可
  用时仍内存可用。

## 5. 集成修复与最终验证

- 合并后 `npm test` 1 处失败：`concept-tool-feedback.test.ts` fixture 的
  `activeToolByItem` 使用 `PASTECLIP`（实际工具栏 item id 是 `PASTE`，command 才是
  `PASTECLIP`）→ lane 把 fixture id 改为 `PASTE` 并核对其它 id 都存在；复测通过。

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4260 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-D1TwMqvo.css 670,146 B；index-CJ0VGFM1.js 4,170,945 B）

python3 scripts/check-i18n.py       PASS: 10240 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6484 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试与 fixtures：`concept-scenes-active.test.ts`、`concept-scenes-panel.test.ts`、
`concept-tool-feedback.test.ts` + `concept-tool-feedback.json`、
`concept-chrome-parity.test.ts`、`concept-materials-persistence.test.ts`、
`concept-materials-panel.test.ts`、`concept-workspace-prefs.test.ts`。

## 6. 真实 Linux 宿主截图与探针审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开各界面；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成整窗
截图并人工查看（不提交）：

- **Preferences Workspace 页**：显示“使用大工具按钮”+“工具栏”分组（显示入门工具栏/
  显示大工具集均勾选）+“重置工作区”+确定/取消；无多余禁用控件。
- **Scenes 面板**：通过真实 `SCENE SAVE Overview` 创建场景后，场景标签显示 Overview
  激活；面板显示 Overview 行（Model · SHADED）、“新场景名称/保存场景”与底部“更新场景”
  按钮在 active 已确认后启用；说明文案正常，布局未溢出。
- **Model Info File Apply 端到端探针**（合成 DOM 输入 setter + `input` 事件 + 点击
  应用）：把标题写为 `Probe Title` → 经前端 `submitCommand` → 宿主 `DWGPROPS TITLE` →
  `cad_status.documentProperties.title` 回读为 `Probe Title`，`page:true`、
  `applyDisabled:false`；证明真实 webview→host 写入回读链路可用（非真实鼠标）。
- 工具栏活动工具高亮/快捷键提示、Materials 模式持久化、Scenes Update 实际点击写入
  未做真实鼠标/重启运行验收，由纯逻辑/源码断言/上述截图层面的状态证明。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；持久化（托盘/工具栏/自定义快捷键/Materials 预览模式）
仅 Node mock-storage 契约；Scenes 初始 active 未知、命令行直接恢复不自动点亮、Update
unchanged 无独立提示；tool-feedback 仅 concept 显式映射；无真实 WebView 重启；未运行
全量 Rust/clippy/wasm 门禁。
