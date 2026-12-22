# 概念域 SketchUp 风格 UI 第十三轮（2026-12-23）

本轮 4 个并发 worktree lane：SCENE RENAME 全栈 + Scenes 面板重命名、Model Info Components
真实组件列表、Window Default Tray 动态显示/隐藏标签、Components 行双击/键盘插入。主控
合并、修复集成测试、运行前端/Rust 测试与构建/门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、Rust 定向测试（cad-ui-core `tests_scenes`、cad-db
`tests::scenes`、cad-app `tests::scenes`）以及 `cargo build -p app-linux --bin yacr
--features tauri/custom-protocol --locked`，并在真实 Linux Wayland + Quadro P620 上做
1920×1011 合成整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/
键盘/拖拽、DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；
无真实 WebView 重启验收；本轮新交互未做真实 DOM 点击验收。

## 1. SCENE RENAME 全栈 + Scenes 面板重命名（scene-rename）

- **Rust 语法**：`SceneCommand::Rename { from, to }`；`SCENE RENAME <old> <new>` 支持
  `RENAME A B` 与引号 token（`"old name"`、`\"`/`\\` 转义）；缺参/多余 token/未闭合引号/
  空名/控制字符拒绝并沿用稳定 invalid reason；`SAVE/RESTORE/DELETE/LIST` 行为不变。
- **DB**：`DrawingDatabase::plan_rename_scene(from, to) -> CadResult<Option<SceneRename>>`：
  from 大小写不敏感解析；to trim；同名 no-op `None`；仅大小写变化为真实重命名；新名与其它
  场景冲突 `scene.duplicate_name`；旧不存在 `scene.unknown`；非法名走 `Scene::validate`。
  `ScenePatch` 新增内部 `rename: bool`（inverse 保留）；`apply_scene_patches` 对 rename
  patch 原位替换行，保留全部 camera/style/tags/display/soften/soften_cleared/hidden/
  section 字段与行位置；一次 revision/一个 Scenes dirty mark；undo/redo 精确恢复旧表与
  顺序；SAVE 的大小写替换仍走原 save-replace 语义。内部 Rust 结构非持久化格式。
- **App/host**：`scene_command` 增加 Rename（Viewer 拒绝/权限），write_scenes 一次事务/
  一步 undo（history 记录失败逆序回滚）；成功诊断 `scene.renamed`（含旧→新），同名 no-op
  `scene.unchanged`；重命名不 restore、不改相机/active space/style。
- **前端**：`scene-tabs.ts` 新增 `sceneRenameCommand`（quote-aware 编码，与 Rust parser
  对应）；`scenes-panel.ts` 新增 rename action、`sceneRenamePanelCommand`、本地校验
  （空/控制/255 长度/大小写不敏感重复且排除自身）、`rename*` 失败文案；`active-scene.ts`
  新增 `renameActiveScene(document, from, to)`（仅匹配 active 且绑定文档时 rekey，保持
  订阅/文档绑定，其他文档/空白忽略）；ScenesBody 底部新增真实 Rename 按钮（与 Update
  同 gate/style），active 行内编辑（预填、autoFocus、Enter/Escape、aria-label/role=alert），
  唯一 `shell.submitCommand`，接受后等 fresh `cad_scenes` 确认旧名消失+新名存在才
  `renameActiveScene` 并重读列表，失败显示宿主原话/未确认；同步清
  confirmDelete/本地提示。`argument-concept-grammar.ts` 补 RENAME quote-aware 本地解析
  （否则面板提交会被本地判 unsupported）。CSS 与中英 i18n（10 个 rename* 键）补齐。
- **测试**：扩展 `tests_scenes.rs`（parse 正反例 + session roundtrip/undo/redo）、
  `cad-db/src/tests/scenes.rs`（内容/位置/revision/undo/冲突/大小写/空/非法/同名）、新增
  `cad-app/src/tests/scenes/rename.rs`（app 成功保留内容/不恢复视图/undo/redo/restore 新
  旧名/冲突/空/非法/大小写/与 SAVE DELETE 交互/Viewer 拒绝）、前端
  `concept-argument-grammar.test.ts`/`concept-scenes-active.test.ts`/
  `concept-scenes-panel.test.ts`。前端测试在合并后同步了两处旧断言（import 形状、
  rename 提交不无条件清空 rename 状态）。**边界**：引号 tokenizer 仅支持 `\"`/`\\` 两种
  转义，其它反斜杠序列拒绝；Tabs 未做双击重命名（面板可用，共享 active rekey 后高亮
  新名）；前端本地准入需与 host 语法同步维护；未做真实 DOM 点击/焦点验收。

## 2. Model Info Components 页真实组件定义列表（modelinfo-components）

- 新增 `model-info-components.ts`（97 行）纯 helper `modelInfoComponents(source)`：读真实
  `cad_status.blocks`（CadBlockStatus: name/memberCount/basePoint），状态优先级 loading →
  no-document → unavailable（blocks 缺失/非数组）→ empty → rows；保持 host 顺序、全部
  列出无显示上限；空白名→未命名、非法 memberCount（负/非整数/缺失）→ null（不伪造 0）；
  行只含 id/name/memberCount。
- 新 `ConceptModelInfoComponentsPage.tsx`（112 行，`ConceptModelInfoDialog` 808→797 行）：
  只读列表（名称 + “N 个成员”）、真实总数、只读说明、空/无文档/加载/不可用中性文案；
  保留原三个无后端显示开关为 disabled；无按钮/onClick/invoke/命令。新增 9 个
  `concept.model_info.components.*` key；CSS 轻量 scope（列表 max-height 150 + overflow-y
  auto、名称省略号、成员数右列、无 pointer）；新增 `concept-model-info-components.test.ts`
  （229 行，helper 映射/真实 0/非法/40 行无 cap/状态优先级/只读源码/CSS/a11y/i18n）。
- **边界**：无描述/缩略图/集合/使用次数；无选择/插入动作；缺失 blocks 投影视为
  unavailable；不运行真实 DOM。

## 3. Window > Default Tray 动态显示/隐藏标签（tray-label）

- 共享菜单渲染新增可选 `menuLabel?: (item:RibbonItem)=>string|undefined`：
  `RibbonMenuBar` 透传 `levelViews`/`tabViews`/`itemView`，并把 `row.label` 纳入 `rowsKey`
  以便标签宽度变化重测；`itemView` 使用 `row.item.label ?? menuLabel?.(row.item)`；caption/
  panel 行不调用 resolver；`RibbonMenuSurface` 已用解析后的 label。未传 resolver 的其它
  域/默认菜单 DOM 与标签不变。
- `tray-menu.ts` 新增 `conceptTrayMenuLabel(t)`：仅对 `item.action ===
  SHELL_ACTIONS.domainTray` 返回本地化标签——托盘可见时显示 `隐藏默认面板/Hide Default
  Tray`，隐藏时显示 `显示默认面板/Show Default Tray`；其它行 undefined；保留
  `concept.tray.toggle` 作为无 resolver 回退。`DomainMenuBar` 用 `useI18n` 并仅 concept
  传 `menuLabel`，继续订阅 tray layout store 使已打开菜单实时更新；`checked` 语义保持
  （true=默认面板当前可见）。i18n 新增 `concept.tray.show_default`/`hide_default`。
- 测试新增 `concept-tray-label.test.ts`（可见/隐藏中英标签、checked、store 实时切换、
  action 切换、其它行无 label、共享 renderer 透传/rowsKey/DOM opt-out、仅 concept 接线、
  CSS/aria/i18n）；更新 `concept-tray-submenu`/`concept-menu-shortcuts` 调用签名断言。
- **边界**：仅 concept 域；无实体 DOM 点击验证；`menuLabel` 回调每次渲染新建（与现有
  menuShortcut 模式一致）。

## 4. Components 行双击/键盘插入（components-dblclick）

- `components.ts` 新增纯 helper `componentRowInsertCommand(name, {insertCommandAvailable,
  loading})`：仅当名称可生成 `INSERT <name>`、INSERT 准入 true 且加载中为 false 时返回
  命令；无名/非法/不可插入/加载中返回 null。
- `ComponentsPanel.tsx` 新增唯一共享 `insertComponent(command)` handler（复用
  `componentRowInsertCommand` + `shell.submitCommand(command).catch` 写 insertError 保留
  原错误句；共享 funnel 负责拒绝显示）；行 Insert 按钮、行双击、行 Enter/Space 全部调用
  同一 handler；旧的 `shell.runCommand(insertCommand)` 二路移除。只有可插入行有
  `tabIndex=0`、title（`concept.components.double_click_hint`）；行双击忽略来自行内按钮
  的事件（按钮 onDoubleClick stopPropagation）；行自身无 onClick（单击不插入避免 dblclick
  重复）；onKeyDown 仅响应焦点在行本身、Enter/Space、非 repeat、忽略嵌套按钮冒泡。无文档
  早退保留；gate 的 canInsert 现在额外要求 `!shell.loading`。CSS 加行 focus-visible
  焦点环；i18n 新增 double_click_hint/insert_failed。
- 测试扩展 `components.test.ts`/`concept-components-panel.test.ts`（helper gate、唯一
  handler、双击/Enter/Space、stopPropagation、无单击插入、失败 alert、无新直接 invoke、
  CSS/a11y/i18n）；合并后更新两处旧 `submitCommand(insertCommand)` 正则断言为唯一共享
  handler 的真实结构（全源 submitCommand(command) 一次、insertComponent 调用三处）。
- **边界**：双击/键盘/焦点为源码契约断言，未做真实 DOM 点击；refusal 走共享
  commandResult/history，catch 仅覆盖 Promise reject。

## 5. 验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4354 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-CSiDiC87.css 682,455 B；index-B7KWzNHA.js 4,229,376 B）

python3 scripts/check-i18n.py       PASS: 10337 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6503 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS

cargo test -p cad-ui-core tests_scenes --locked      PASS: 5 passed
cargo test -p cad-db tests::scenes --locked          PASS: 8 passed
cargo test -p cad-app tests::scenes --locked         PASS: 21 passed
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试与 fixtures：`crates/...`（见上）、`concept-scene-*` 测试、
`concept-model-info-components.test.ts`、`concept-tray-label.test.ts`、
`concept-components-panel.test.ts`、`concept-tray-submenu.test.ts`、
`concept-menu-shortcuts.test.ts`、`components.test.ts` 等。合并无冲突；Rust 定向测试与
最终前端测试均通过。

## 6. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开各界面；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成整窗
截图并人工查看（不提交）：

- **Window > 默认面板子菜单**：首行显示“隐藏默认面板”（托盘当前可见；动态标签），
  其余 14 个面板带 ✓，材质行带快捷键 `B`，布局/管理托盘等行正常。
- **Scenes 面板重命名**：通过真实 `SCENE SAVE Overview` 创建场景后，tab/面板高亮
  Overview；点击“重命名场景”后 active 行显示重命名输入框（预填 Overview）、“重命名”/
  “取消”按钮，底部“更新场景/重命名场景”按钮在 active 已确认时可用；布局未溢出。
- Model Info Components 新列表、Components 双击插入未做真实 DOM/数据截图（Model Info
  Components 空/真实 blocks 由纯 helper/源码测试覆盖）；前几轮界面回归正常，无 AI 插件
  失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；SCENE RENAME 引号仅支持
`\"`/`\\`，Tabs 无双击重命名；Model Info Components 无描述/缩略图/动作、缺失 blocks
显示 unavailable；Tray 动态标签仅 concept；Components 双击/键盘仅源码契约；未运行全量
Rust/clippy/wasm 门禁。
