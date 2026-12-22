# 概念域 SketchUp 风格 UI 第十二轮（2026-12-23）

本轮 4 个并发 worktree lane：自定义托盘内部重排、自定义工具栏工具顺序、Model Info File
自定义属性新增/删除、Outliner 真实擦除。主控合并、运行测试/构建/门禁，并在真实 Linux
宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有许可参考截图的逐像素 diff、真实 OS 鼠标/键盘/
拖拽、DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；
无真实 WebView 重启验收；本轮新交互（拖拽重排/工具排序/属性新增/擦除点击）未做真实
DOM 点击验收。

## 1. 自定义托盘内部重排（tray-order）

- `tray-layout.ts` 新增 `reorderConceptCustomTrayPanel(trayId, dragId, targetId,
  'before'|'after')` 与 `moveConceptCustomTrayPanel(trayId, panelId, ±1)`（短别名
  reorderCustomTrayPanel/moveCustomTrayPanel）：只重排同一自定义托盘的 `panelIds`；
  未知 tray/panel、Default Tray、跨托盘成员、self、非法偏移/边界/no-op 保持 snapshot
  身份、返回 false、不通知不持久化；真实变化经现有 `publish()` 立即持久化。
- `tray-drag.ts` 新增 `beginConceptTrayPanelDrag(panelId, sourceTrayId?)`/
  `activeConceptTrayPanelDragSource()`/`end`（默认托盘调用不变）；`ConceptCustomTrays.tsx`
  面板标题绑定 dragstart/dragover/drop/dragend + `Alt+↑/↓`/aria-keyshortcuts/drop 前后
  指示，窗口内同托盘拖放按指针 Y 重排；跨托盘拖到自定义托盘面板/空白仍冒泡到窗口体
  append（保留既有跨托盘拖拽语义）；标题 pointer 拖动/置顶/关闭/折叠/面板关闭分开不
  误触；空/单面板安全。CSS 作用域新增拖拽态 + 上下 2px 指示线；i18n 更新
  `concept.traywindow.panel_drag_hint`（提及托盘内重排 + Alt+↑/↓）。
- 测试扩展 `concept-custom-trays.test.ts`（reorder/move 边界/未知/跨托盘/Default/身份/
  订阅/持久化/删除/重置/新成员 append）与 `concept-tray-persistence.test.ts`
  （重排立即写/序列化/解析恢复/no-op 不写），源码断言拖拽/键盘/CSS；默认托盘/Manage
  Trays 勾选/跨托盘拖拽/浮动不回归。**边界**：Manage Trays 列表仍会话顺序（不反映自定义
  托盘内部顺序；窗口渲染按 panelIds 显示顺序）；未做真实拖拽 DOM 验证。

## 2. 自定义工具栏工具顺序（toolbar-order）

- `custom-toolbars.ts` 导出 `orderedEditorTools`（按用户选择顺序、去重、未知丢弃、首项
  保留）与 `moveEditorTool(tools,id,'up'|'down')`（首/尾/空/未知/重复安全，不改原数组）；
  store create/rename/setTools/持久化语义未改（`normalizedTools` 已保留传入顺序）。
- `ConceptToolbarsDialog.tsx` 移除本地内置顺序归一化；New/Edit Tools 模态在工具复选
  列表后新增“工具顺序”有序列表（ol.concept-toolbars__order-list），逐行名称 + 上移/下移
  按钮（首项上移/末项下移 disabled、aria-label/title、仅改本地草稿，不写 store），勾选
  新工具追加末尾、取消只移除该项保持其余顺序；保存仍调用 `createCustomToolbar(name,
  tools)` / `setCustomToolbarTools(id, tools)`；空工具集允许、错误 role=alert/not_found
  保留、取消不改；`ConceptCustomToolbars` 渲染按 store tools 顺序自动生效；未改
  `ConceptDialogs` 宿主。CSS 新增 order-list/row/name/button 样式（hover/active/disabled/
  focus-visible）；i18n +5（order_label/order_hint/order_empty/move_up/move_down）。
- 测试扩展 `concept-custom-toolbars.test.ts`/`concept-toolbars-dialog.test.ts`（顺序保留、
  move 边界、取消、保存真实调用/错误、源码/aria/CSS、i18n）。**边界**：仅按钮上移/下移
  无拖拽；未做真实 DOM/焦点验证；新建顺序为勾选加入顺序（不再按内置列顺序归一化），
  编辑预填当前 store 顺序。

## 3. Model Info File 自定义属性新增/删除（file-custom）

- `model-info-file.ts`：`ModelInfoFileEditDraft` 扩展 `removed`/`added`（旧形状兼容）；
  新增 `modelInfoAddCustom`/`modelInfoRemoveCustom`/`modelInfoRestoreCustom`；
  `modelInfoFilePlan` 顺序：五命名字段 → 已存 custom（标删行写 `CUSTOM "<name>" ""`，
  编辑行写新值；标删优先不重复编辑）→ 新增行（添加顺序）；任何新增行空名/空值/引号/
  控制字符或已存行非法文本整份 draft 拒绝（不产生部分命令）；新增行空值绝不当作删除。
- 新 `ConceptModelInfoFilePage.tsx`（347 行，从 Dialog 抽出以防超 1000；Dialog 808 行）：
  custom 区始终显示（空列表也可新增）；输入属性名+值+“添加”（本地校验、错误 role=alert、
  成功后清空并入 draft）；每个已存 custom 行“删除”（标删、输入禁用、按钮变“撤销”）；
  暂存新增行“删除”直接移除；内置 Title/Author 等无删除按钮；Add/Remove/Undo 只改 draft
  不提交；Apply 仍是唯一 `for (const line of plan.commands) await shell.submitCommand(line)`
  → 成功清 draft/新增输入等 status 回填；异常保留 draft + 宿主原话；无 invoke/
  cad_command/runCommand/存储/硬编码中文。CSS 新增 compact 按钮/custom row/is-removed/
  custom-add；i18n 新增 11 个 `concept.model_info.file.*` 键并更新 custom_note/error.invalid；
  更新 `concept-model-info-file.test.ts`（add/remove/undo/同名/顺序/整份拒绝/仅改 draft/
  唯一 funnel/a11y/CSS/i18n）与 `concept-model-info.test.ts`。
- **宿主语义依据**：`DocumentMetadata.custom: BTreeMap<String,String>`（trim 后名称精确、
  大小写敏感、唯一）；`DWGPROPS CUSTOM name value` 非空插入（同名覆盖）、空 value 删除、
  空 name 拒绝；上限名 255/值 4096/属性数 256 为宿主权威（本地不校验长度）。本地添加
  拒绝与当前可见属性精确同名（提示直接编辑该行）；不同大小写按宿主语义为新属性；同名
  行标删后重新添加则撤销删除并更新该行值（单条命令）；新增值必须非空。**边界**：Apply
  非跨字段原子（中途失败已发命令保留、draft 保留）；成功清 draft 后 status 滞后可能短暂
  旧值；新增/删除为本地草稿，关闭/切页丢弃；大小写敏感重复判定与 Drawing Properties
  弹窗的大小写不敏感规则不同；未做真实 DOM 点击。

## 4. Outliner 真实擦除（outliner-erase）

- 确认 host 语义：`ERASE`（`CommandId::EraseEntities`）裸命令无参数，读取当前
  `session.selection.refs()`；空选择拒绝 `"ERASE needs a non-empty selection"`；全部选中
  实体在一个事务/一步撤销中删除；无确认弹窗/第二步交互；成功置 OOPS 快照；共享基座命令
  在 concept 域保持 admitted（由面板门控）。
- `outliner.ts` 新增 `OUTLINER_ERASE_COMMAND = 'ERASE'` 与
  `outlinerEraseSelectionCommand(selected, commandAvailable)`（仅正安全整数宿主选择且
  命令可准入时返回 `'ERASE'`）。`outliner-body.tsx` 复用宿主权威 `hostSelection =
  selectionCount(shell.status?.selection)`，新增同 `concept-outlinerpanel__actions` 风格的
  “擦除”按钮：`disabled={eraseCommand === null}`、中性三态 title（无选择/不可用/可擦除），
  点击清错误后仅 `shell.submitCommand(eraseCommand)`，异常原话显示 `erase_failed
  {reason}`（role=alert），无 window.confirm/无直接 invoke/无本地乐观删除/无假成功；
  刷新沿用既有 `[documentLabel, entityCount, commandCount, nonce]` 重读，不新增刷新路径。
  CSS actions 加 flex-wrap；i18n +5（erase_selection/erase_hint/erase_no_selection/
  erase_unavailable/erase_failed）。
- 测试扩展 `outliner.test.ts`/`concept-outliner-panel.test.ts`（gate 纯函数、宿主选择
  来源、三态 title、真实 submitCommand/失败 alert、无假确认、源码/刷新依赖/CSS/i18n）。
  **边界**：无二次确认（与宿主一步撤销语义一致）；成功后面板本地 selected 高亮不主动
  清空（只按现存行计算，无副作用；宿主 selection 为门控权威）；命令拒绝走共享 funnel
  错误，面板只在 Promise reject 时额外显示 erase_failed；未做真实 DOM 点击。

## 5. 验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4329 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-CtOxKdBl.css 679,429 B；index-DArP_JC7.js 4,219,239 B）

python3 scripts/check-i18n.py       PASS: 10314 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6498 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试与 fixtures：`concept-custom-trays.test.ts`、
`concept-tray-persistence.test.ts`、`concept-custom-toolbars.test.ts`、
`concept-toolbars-dialog.test.ts` + fixture、`concept-model-info-file.test.ts`、
`concept-model-info.test.ts`、`outliner.test.ts`、`concept-outliner-panel.test.ts`。

## 6. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Model Info > 文件；`YACR_PROBE_CAPTURE_FULL` 产出
1920×1011 合成整窗截图并人工查看（不提交）：

- **Model Info File 页**：真实文件名只读 + Title/Author/Subject/Keywords/Comments；新增
  “自定义属性”分组：属性名称/属性值输入 + “添加”按钮（空白初始状态）、中性说明“清空
  某行的值或点击‘删除’后，点击‘应用’会移除该属性；新属性添加后同样在应用时导入。”、
  底部 Apply 禁用（无变化）与原有说明；布局未溢出。真实 DOM 新增/删除/应用写入本轮
  未点击验证，由 Node 契约/源码断言覆盖。
- 自定义托盘重排、自定义工具栏顺序、Outliner 擦除的实际点击/拖拽/键盘交互未做真实
  DOM/WebView 验收，仍 **NOT VERIFIED**；前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图自动像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；自定义托盘内部重排仅窗口内
拖拽/Alt+↑↓，Manage Trays 列表仍会话顺序，跨托盘 drop 到面板仍 append；自定义工具栏
仅按钮排序无拖拽，新建按勾选顺序（不再内置归一化）；File 自定义属性 Apply 非原子、
大小写敏感重复规则与 Drawing Properties 不同、关闭/切页丢草稿；Outliner ERASE 无二次
确认、成功不主动清本地 selected、错误主要走共享 funnel；未运行全量 Rust/clippy/wasm
门禁。
