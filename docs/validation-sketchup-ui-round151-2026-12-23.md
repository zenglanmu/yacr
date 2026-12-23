# 概念域 SketchUp 风格 UI 第三十一轮（2026-12-23）

本轮 2 个并发 worktree lane：Scenes 面板行 F2 重命名/Delete 删除确认键盘、Tags 面板行
F2/重命名/Delete 删除确认键盘。主控合并、运行前端测试/构建/门禁，并做真实原型合成
DOM/IPC 探针（含 Workspace 导航栏设置写入/恢复）。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的合成 DOM/IPC 探针
（非真实鼠标/键盘）。本轮改动无可见布局变化，未另拍整窗截图。没有参考截图逐像素 diff、
真实 OS 鼠标/键盘/拖拽、DPI 缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT
VERIFIED**；无真实 WebView 重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Scenes 面板行键盘（scenes-keyboard）

- `ConceptScenesPanel.tsx`（845→879 行）：行主按钮 `.concept-scenespanel__scene` 新增
  onKeyDown rowKeyDown(scene.name,event) 与 aria-keyshortcuts。
  - **F2**：调用既有 beginRename(rowName) → 复用 inline 编辑、renameDraft 校验、SCENE
    RENAME、fresh-read 确认、成功/失败处理；任意真实行可重命名，非 active 不改 active
    rekey。
  - **Delete**：仅 setConfirmDelete(rowName) 进入既有确认条；确认条按钮仍走原
    submitAction('delete', scene.name)；若确认条已是另一行则替换（与行删除按钮一致）；
    不直接 submitAction/不直接删除。active 删除由现有 fresh-read 清理、非 active 不改
    active。
- 守卫（触发时才 preventDefault+stopPropagation，不触发行的恢复 click/不漏给全局快捷
  键）：仅 F2/Delete；IME isComposing/keyCode229 忽略；Ctrl/Meta/Alt/Shift 忽略；目标
  拒绝 input/textarea/select、`.concept-scenespanel__confirm`、
  `.concept-scenespanel__rename-editor` 及除 `.concept-scenespanel__scene` 外嵌套按钮
  （handler 仅绑主按钮；删除/重命名/确认是兄弟节点）；F2 在 restoreDisabled（含
  !canScene/请求中/shell.pending/playing）、已有 renaming、任意 confirmDelete、菜单打开
  时不触发；Delete 在 restoreDisabled/renaming/菜单打开时不触发，确认条打开时允许替换
  为该行；aria-keyshortcuts rename 可用时 "F2 Delete"、仅 Delete 可用时 "Delete"、不可
  用时 undefined；无新 i18n key/状态/命令/IPC；CSS focus-visible 已存在；行 click 恢复、
  删除按钮、确认条、右键菜单、重命名 Enter/Escape、Play/Stop、Tabs、active/fresh-read
  原样保留。
- 新增 140 行 `concept-scenes-row-keyboard.test.ts`：F2 仅 beginRename/Delete 仅
  setConfirmDelete（handler 内无 submitAction/submitCommand/shell/invoke/readScenes/
  sceneDeleteCommand）；两次 preventDefault/stopPropagation 在状态变更前；键过滤/IME/
  修饰键/目标守卫；F2/Delete 状态守卫（confirmDelete 仅挡 F2）；onKeyDown/
  aria-keyshortcuts 仅主按钮一次；type=button；readScenes/submitCommand 各 1 处/无直接
  invoke/localStorage；恢复 click/删除确认/右键/beginRename/rename 提交/active 回归；
  focus-visible/品牌词。**边界**：Delete 在另一行确认条打开时切换目标（按现有行删除
  按钮语义）；F2 在任意确认条打开时阻止；Backspace 未绑定；未做真实键盘/读屏验收。

## 2. Tags 面板行键盘（tags-keyboard）

- `tags.ts`（500 行）新增纯 helper `conceptTagRowKeyAction(key, composing, modifiers,
  guards)`：仅裸 F2→'rename'、Delete→'remove'；Backspace/其它 null；IME composing、任一
  修饰键（Ctrl/Alt/Meta/Shift）、busy/renaming/confirming/colorEditing 均 null。
- `ConceptTagsPanel.tsx`（708 行）：handler 只挂 `button.concept-tags__name` 的 onKeyDown；
  仅真实 rows.map 可见行触发；复用既有 `conceptTagsBeginRename(previous, layer.name)` /
  `conceptTagsRequestRemove(previous, layer.name)` / setForm，不触发行 click、颜色
  picker/select；成功才 preventDefault+stopPropagation；不加 invoke/store 旁路
  （store.deleteLayer/renameLayer 各 1 处，store.setProperty 仍 2 处）。名称按钮新增
  `aria-keyshortcuts="F2 Delete"` 与 title 合并现有 rename_hint + 新
  `concept.tags.row_keys_hint`（中英 +1）；已有其它行删除确认时忽略（不替换）、重命名/
  颜色编辑器打开时忽略、busy 按钮 disabled + helper 双拦；删除当前标记不新增假禁用
  （沿用确认→host 原话拒绝）。搜索/颜色/线型/创建/双击重命名/铅笔/垃圾桶/确认条/当前/
  可见性逻辑未改；无 folder/新 IPC/Rust/命令/存储。
- 新增 207 行 `concept-tags-keyboard.test.ts`：helper 键位/修饰键/IME/守卫；源码仅名称
  按钮绑定/handler 顺序/不直接 store 写/IPC；现有控件回归；i18n 键集/品牌/开发词禁词；
  CSS focus-visible scope。**边界**：键盘仅在名称按钮聚焦时生效（行 div/眼睛/色块/
  select/动作按钮不触发）；任意修饰键不触发；Delete 只打开现有确认条不直接删除；未做
  真实 DOM/WebView 键盘验收。

## 3. 主控探针

- **Workspace 导航栏真实写入/恢复**：合成 DOM 打开 Preferences Workspace，点击
  `#concept-preferences-show-navbar` 后点确定；`cad_settings.navbarVisible` 回读
  `true → false`，随后用 `cad_set_setting {key:'navbarVisible',value:true}` 恢复回读
  `true`（真实设置链路成功，已还原）。
- **行键盘**：合成 DOM 聚焦 Tags 名称按钮后 dispatch F2/Delete，分别出现
  `.concept-tags__rename` / `.concept-tags__confirm`；聚焦 Scenes 行主按钮 dispatch F2
  出现 `.concept-scenespanel__rename-editor`/input，Escape（在 rename input 上）取消后
  dispatch Delete 出现 `.concept-scenespanel__confirm`（全部 true）。均为合成 DOM 事件，
  非真实键盘/读屏。

## 4. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4616 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-Bjtr00Jn.css 706,701 B；index-CK52x2JU.js 4,344,101 B）

python3 scripts/check-i18n.py       PASS: 10513 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6549 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4616/0）。新增/更新测试：
`concept-scenes-row-keyboard.test.ts`、`concept-tags-keyboard.test.ts`。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Scenes Delete 另一行确认时
替换、F2 任意确认时阻止、Backspace 未绑定；Tags 仅名称按钮聚焦触发、任意修饰键不触发、
Delete 只进确认；本轮无可见布局变化未另拍截图；探针为合成 DOM/IPC；本轮无 Rust 改动，
未运行全量 Rust/clippy/wasm 门禁。
