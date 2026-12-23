# 概念域 SketchUp 风格 UI 第七十二轮（2026-12-24）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：Toolbars 对话框状态 hook、
Scene Tabs 数据读取 hook。主控合并、修复一处旧测试的等价守卫正则、运行前端测试/构建/
门禁与 cargo build；无可见布局变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. Toolbars 对话框状态 hook 拆分（toolbars-state-hook）

- `ConceptToolbarsDialog.tsx` 524→320 行：保留 tab strip/options 页、错误映射
  `customToolbarErrorText`、onTabKeyDown、orderedTools 渲染切片、JSX、`ConceptDialogs`
  host（open 订阅 + flush effect 原样）；`ConceptToolbarsDialog`/`ConceptDialogs` 具名
  导出、props、Shell import 路径不变。
- 新增 `useToolbarsDialogState.ts`（308 行，导出 `ToolbarsDialogTabId`、
  `TOOLBARS_DIALOG_TABS`、`useToolbarsDialogState`）：拥有 4 useState（tab/selected/
  editor/editorError）、5 useRef（tabRefs/dialogRef/editorRef/editorInputRef/
  editorReturnFocusRef）、2 useSyncExternalStore（prefs/custom）、3 useEffect（Escape
  capture、打开时焦点、编辑器焦点），以及 selectedIsHidden/selectedCustom/
  canManageCustom/builtinRows/customRows 推导与全部动作/store 写入/错误分支
  （create/rename/delete/setTools/reset/toggle/move/submit，顺序不变）；仅 import
  React、toolbar-prefs、custom-toolbars、dialogs 及 list/editor type-only，不引入命令/
  IPC/存储/i18n/CSS/循环；hook 调用紧跟 useI18n，effect 顺序/依赖保持（[editor]、[]、
  [editorMode]），未新增 useMemo/useCallback。
- 未改 ToolbarsDialogList/Editor、toolbar helpers/store、CSS、i18n、Rust。
- 测试：更新 toolbars-split（状态计数 dialog 0/0/1/1、hook 4/5/3/2；行数 band 320–420）、
  toolbars-dialog/custom-toolbars/workspace-prefs/chrome-polish 读取 hook/真实切片（未删/
  放宽）；新增 485 行 `concept-toolbars-state-hook.test.ts`（导出/调用点/精确 import/
  type-only/无循环/state-ref-effect 计数与所有权/submit 分支顺序/Escape 焦点 effect 时序
  与清理/行数 band/无 copy CSS IPC storage 品牌）。**主控测试修复**：首跑 FAIL 1：
  `concept-custom-toolbars.test.ts` 仍期待旧模式守卫 regex
  `/editor\.mode === 'new' \|\| editor\.mode === 'tools'/`，hook 用等价反向守卫
  `current.mode !== 'new' && current.mode !== 'tools'` → 更新为实际等价表达式（未放宽
  行为断言），复跑 4996/0。**边界**：纯行为不变拆分；dialog 精确 320 行处于测试 band
  下界；未真实 DOM/浏览器/WebView 验证。

## 2. Scene Tabs 数据读取 hook 拆分（scene-tabs-data-hook）

- `ConceptSceneTabs.tsx` 504→345 行：保留 useSceneTabMenu 调用与菜单接线、行内重命名
  状态与系列 handler（begin/cancel/submitRename/changeRenameDraft/renameBlur/
  renameInputRef 聚焦 effect、rename-close effect）、queueRestore/restoreActionRef 与
  卸载 timer 清理、`submitAction` 唯一命令漏斗（shell.submitCommand 仅 1 处）、
  sceneTabsBaseline、addScene、visible gating、JSX/DOM/class/aria/顺序。
- 新增 `useSceneTabsData.ts`（297 行）：
  * `useSceneTabsData`：拥有 data/pending/problem/refreshNonce 4 state、pendingRef/
    readSequenceRef 2 ref，无 effect；返回 setter/ref；类型 SceneTabsData/SceneTabsActionKind/
    PendingSceneAction/SceneTabsProblem/SceneRenameEdit 迁入并由主体 import type。
  * `useSceneTabsRead`：拥有并按原顺序注册文档 reset、可见性 reset、唯一
    readScenes(invoke) 读取 effect、sceneTabsTransition 结算 effect；deps 保持
    [documentLabel]、[visible]、[visible,documentLabel,commandLogLength,refreshNonce]、
    [visible,status,commandResult,pending,documentLabel]；读取竞态序号/live 清理、accepted
    save/rename/delete 新鲜列表确认、失败 unconfirmed、update/restore 结算、active-row
    bind/set/rename/sync 逐字保留；reset 中经主体 closeMenu/clearRestoreTimer/setRename
    维持原清理语义；无新命令/IPC/存储/文案/CSS/循环。
- Hook 调用顺序：useSceneTabsData→body focus effect→body unmount effect→useSceneTabsRead
  （reset×2→read→settle）→body rename-close effect→useSceneTabMenu（menu close effect），
  与原 8 effect 顺序一致；导出/props/ShellChrome 挂载/CSS import 不变。
- 未改 scene-tabs.ts/SceneTabContextMenu/SceneTabStrip/useSceneTabMenu 语义、i18n/CSS/
  Rust。
- 测试：更新 scene-tabs/menu-hook/menu-split/menu/rename/keymenu/split/active/
  chrome-polish 读取新 hook/切片并更新 state/ref/effect 计数（body 1/3/3、dataHook
  4/2/4、menuHook 1/0/1；总数仍 6/5/8）、read site（tabs 0/dataHook 1）、shell.submitCommand
  （tabs 1/dataHook 0）、行数 band（tabs 340–430 实测 345；hook 150–400 实测 297）；
  未删/放宽断言；新增 497 行 `concept-scene-tabs-data-hook.test.ts`（导出/调用唯一性/
  精确 import/无循环/状态所有权与计数/reset-read-settle 时序/依赖/清理/分支/漏斗与
  read 唯一入口/行数/无品牌 CJK/新命令或存储）。**边界**：纯行为不变拆分；主要风险
  新 hook 的 closeMenu 闭包引用后声明的 setMenu（仅 effect 时段调用，与原闭包等价）及
  types import type 路径；未真实 DOM/浏览器/WebView。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 1（toolbars 守卫 regex 旧表达式）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 4996 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-CnDy1j-2.js 4,431,209 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6677 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

修正后全量 `npm test` 4996/0。新增/更新测试：`concept-toolbars-state-hook.test.ts`、
`concept-scene-tabs-data-hook.test.ts` 及上述既有测试的读取路径/state 计数/行数 band
更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/
探针；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
