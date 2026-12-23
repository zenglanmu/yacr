# 概念域 SketchUp 风格 UI 第二十二轮（2026-12-23）

本轮 2 个并发 worktree lane：Outliner 行双击/F2 进入真实重命名、Scenes 面板行右键菜单。
主控合并、运行前端测试/构建/门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Outliner 双击/F2 重命名（outliner-rename）

- `outliner.ts` 新增纯 helper `outlinerRowRenamable(row, commandAvailable)`：仅真实
  group 行、`groupRenameCommand(label,label)` 可寻址且共享准入 `GROUPEDIT` 为 true 时
  true；entity/insert/member/未知 kind、带引号/换行/空名称排除；空分组仍允许（与现有
  铅笔重命名一致）。
- `outliner-body.tsx`（935 行）：`<li onKeyDown>` F2 仅在目标为行本身或行名称
  `.concept-outlinerpanel__name` 时触发；目标在 input/textarea/select 或其它嵌套按钮时
  不触发；IME `nativeEvent.isComposing`/keyCode 229 守卫；preventDefault+stopPropagation
  （阻止全局 F2 历史快捷键）+ 复用现有 `beginRename(row)`。行名称 onDoubleClick（可选择
  button 与只读 span 均挂，仅名称元素）复用 `rowRenameDoubleClick` → preventDefault/
  stopPropagation + beginRename；可重命名行 onClick 对 `event.detail>=2` 提前返回，双击
  只选择一次/只进入一次 rename；键盘激活（detail 0）仍正常选择；折叠/拖拽/右键/Alt 方向
  键未动。可重命名名称按钮加 `aria-keyshortcuts="F2"`；新增提示行
  `concept.outliner.rename_f2_hint`；重命名 input onFocus 全选；既有 focus effect/Enter
  提交/Escape 取消/beginRename/groupRenameCommand/shell.runCommand 原样保留；无新状态/
  命令/IPC。
- 测试扩展 `outliner.test.ts`（helper 门控 group/空 group/entity/insert/member/坏名称/
  pending/commandAvailable 非 true/null）与 `concept-outliner-panel.test.ts`（F2/dblclick
  仅可重命名、目标过滤、preventDefault/stopPropagation、复用 beginRename、无新
  state/命令/IPC、detail>=2 选择抑制、toggle/contextmenu/draggable 未变、
  aria-keyshortcuts/hint/onFocus 全选/Enter/Escape/focus effect、i18n 双语无品牌）。i18n
  +1 `concept.outliner.rename_f2_hint` 中英。**边界**：双击分组第一击仍按现有单击语义选择
  一次（多选会收敛到该行），第二击不再选择；GROUPEDIT 不可用或非 group 行不进入编辑器、
  不 preventDefault（回落原行为含全局 F2）；空分组名称是 span 只能双击；未做真实 DOM/
  键盘验收。

## 2. Scenes 面板行右键菜单（scenes-row-menu）

- `ConceptScenesPanel.tsx`（824 行）：新增受控行右键菜单 overlay `ScenePanelContextMenu`，
  复用 `commands/context-menu.ts` 的 `placeContextMenu`/`nextEnabledIndex`/
  `edgeEnabledIndex` 与 `scene-tabs.ts` 的 `buildSceneTabMenu`/`sceneTabDeleteConfirmMenu`/
  `sceneTabMenuItems`/`SCENE_TAB_MENU_*`（未改 tabs/scene-tabs）。真实场景行 `<li>` 的
  onContextMenu preventDefault/stopPropagation；行主场景按钮与行空白可弹；删除按钮/确认
  条/重命名编辑器/input/textarea/select 不误弹；编辑中或 restoreDisabled（不可命令/
  busy）不弹；空白区不注册 handler。
- 菜单项真实：恢复 → `submitAction('restore', row.name)`（SCENE RESTORE）；更新 → 仅当
  row 精确等于共享 active 且 canScene/ready/非busy/非renaming 启用，`submitAction(
  'update', row.name)`（SCENE SAVE），非 active/未知 active 禁用 + 中性
  `concept.scene_tabs.menu_update_inactive`；重命名 → beginRename(row.name)，面板 inline
  编辑器扩展为任意 row（渲染条件 renaming===scene.name），复用现有 setRenaming/
  renameDraft/校验/SCENE RENAME/fresh-read 确认，成功失败仍仅通过
  `renameActiveScene(document, current.name, stored)` 对匹配 active 的 row rekey（非
  active 不改 active），底部 Rename 按钮保持 active-only；删除 → 菜单内 confirmDelete
  阶段（复用 sceneTabDeleteConfirmMenu），确认才 `submitAction('delete', row.name)`，
  取消/Escape 不删；打开行右键菜单时先 setConfirmDelete(null) 避免与现有确认条同屏冲突；
  不改现有行删除按钮确认条行为；删除非 active 不改 active、删除 active 由现有 fresh-
  read syncActiveSceneScenes 清理；失败/未确认走 scenePanelFailureText 原话。
- 右键不改 active；菜单 focus root/aria-activedescendant/role=menu/menuitem/separator/
  aria-disabled/中性 title/Enter/Space 仅 enabled/Escape/Tab 关闭并焦点返回行主按钮/
  外部 pointerdown capture/blur/resize/scroll 关闭/无 backdrop/useLayoutEffect 定位；
  唯一 shell.submitCommand/readScenes(invoke) 站点；无新 IPC/Rust/window.confirm/
  localStorage/假成功控件。CSS 新增 `.concept-scenespanel__menu*` 作用域样式；i18n +1
  `concept.scenes.menu_label`（其余复用 scene_tabs.*/scenes.delete_confirm）。
- 新增 564 行 `concept-scenes-row-menu.test.ts`（共享菜单模型项/顺序/命令、active/非
  active 更新门控、busy/canScene/ready/renaming/坏名全禁用、删除确认/取消、键盘导航、
  panel 共享 active store/fresh-read、右键目标 guard、runRowMenu 真实 submitAction/
  唯一 submitCommand、rename 任意 row+仅 active rekey、失败原话/unconfirmed、overlay
  键盘焦点定位 aria/关闭、CSS scoped/无品牌、Tabs/现有删除确认不回归）。**边界**：右键
  不改 active；删除确认在菜单内分阶段（不改现有确认条）；重命名任意 row 但仅 active
  rekey；未做真实 DOM/点击验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4533 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-D3J8HX2L.css 703,089 B；index-DOFMAmIb.js 4,327,284 B）

python3 scripts/check-i18n.py       PASS: 10491 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6528 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4533/0）。新增/更新测试：
`concept-scenes-row-menu.test.ts`、`outliner.test.ts`、
`concept-outliner-panel.test.ts`。

## 4. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本 `SCENE SAVE Overview` 后展开“场景”面板并对场景行派发
contextmenu；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成整窗截图并人工查看（不提交）：

- **Scenes 面板行右键菜单**：显示“恢复场景 / 更新场景（disabled，因为尚未激活）/
  重命名 / 删除场景”，菜单定位正常、行按钮/删除按钮/保存场景/更新场景/重命名场景/
  说明行布局正常。
- Outliner 双击/F2 重命名未做真实 DOM 截图/键盘验收，由 Node 契约/源码断言覆盖，仍
  NOT VERIFIED；前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Outliner 双击第一击仍按单击
语义选择一次、空分组只能双击、无 GROUPEDIT 时回落全局 F2；Scenes 面板右键不改 active、
删除确认在菜单内分阶段、重命名任意 row 但仅 active rekey；未做真实 DOM 点击/键盘验收；
本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
