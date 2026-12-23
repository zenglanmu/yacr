# 概念域 SketchUp 风格 UI 第七十四轮（2026-12-24）

本轮 2 个并发 worktree lane，均为行为不变的结构拆分：EntityInfo 数据/写入 hook、
ManageTrays 状态 hook。主控合并、运行前端测试/构建/门禁与 cargo build；无可见布局变化，
未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. EntityInfo 数据/写入 hook 拆分（entityinfo-data-hook）

- `EntityInfoPanel.tsx` 459→183 行：保留 `EntityInfoPanel`/`entityInfoLayersStore` 具名
  导出、tray-bodies 链、CSS import、useId baseId、空态分支、全部 JSX/Fields/Controls
  接线、onRetry、Properties action；import 从 panel→hook 单向，无循环。
- 新增 `useEntityInfoData.ts`（399 行）：拥有 6 useState + 4 useRef + 6 useEffect +
  1 useSyncExternalStore；tab/tabRefs、layers store 订阅、tagWrite/tagFailure/attrWrite/
  attrFailure/drafts、identity/tagWrite/attrWrite ref、store.load、tag/attr settlement、
  identityKey 重置、两个 timeout 清理、派生 fields/attributes/preview/summary/
  summaryText/hasRows/tag、scheduleTagWrite/submitAttribute/changeDraft/resetDraft/
  commitAttributeOnBlur/onTabKeyDown 及写入 key 辅助。
- Effect 注册顺序逐字保持：store load→tag settlement→tag timer→identity reset→attr
  settlement→attr timer；依赖数组仍为 [store,documentLabel]、[shell.status]、
  [activeTagWriteKey]、[identityKey]、[shell.status]、[activeAttrWriteKey]；
  settlement/waiting/轮询/stale identity/失败回调/Blur 顺序逐字迁移；无新命令/IPC/存储/
  文案/CSS/i18n/Rust 改动。
- 测试：更新 entity-info-split/edit/props/test 与 chrome-polish 读取 hook/真实切片并
  更新 state/ref/effect/store/id 计数（panel 0+hook6 合计仍 6）与行数 band（panel
  160–340 实测 183、hook 300–500 实测 399）；未删/放宽行为断言（写入 key/焦点键盘/DOM
  接线/失败与重试保留）；新增 567 行 `concept-entity-info-data-hook.test.ts`（导出/
  import 集/无循环/所有权/effect 时序/写入顺序/焦点键盘/DOM 接线/行数/品牌与 CJK）。
  **边界**：纯行为不变拆分；面板 183 行低于原 brief 目标（因写入/settlement/派生/键盘
  按要求整体进 hook），测试 band 按真实值设置；未真实 DOM/视觉验收。

## 2. ManageTrays 状态 hook 拆分（manage-trays-hook）

- `ManageTraysDialog.tsx` 461→281 行：保留外层 open 订阅与 if(!open)return null、具名
  导出 `ManageTraysDialog`（无 props）/宿主 import、全部 JSX/DOM/class/aria/顺序、
  delete confirm modal、CSS import，以及选择/入口/删除确认/取消/可见性/停靠/面板 handler
  （selectTray/beginNew/beginRename/beginDelete/confirmDelete/cancelNew/cancelRename/
  setSelectedTrayVisible/setSelectedTrayDock/setDefaultTrayDock/toggleTrayPanel）与存储
  写入；beginNew 原调用顺序保留。
- 新增 `useManageTraysState.ts`（262 行）：拥有 useI18n、4 useSyncExternalStore（layout/
  selection/newInput/pendingDelete 原顺序）、4 useState（newName/renameId/renameName/
  error）、7 focus refs、派生 trays/requestedCustom/effectiveSelectedId/selectedCustom/
  pendingDeleteTray/deleteConfirmOpen/renameTray、rows useMemo（[layout,effectiveSelectedId]）、
  8 useEffect（keydown Tab/Escape capture、打开焦点/卸载返回、newInput reset/focus、
  rename focus、pending delete 清理、confirm 焦点回收、selection reset）、submitNew/
  submitRename 校验与 create/rename store 写入（原顺序逐字保留）。
- Hook 调用于 ManageTraysWindow 顶部第一条语句；hook 内调序/effect 顺序与原先一致（useI18n
  →4 stores→4 state→7 refs→derived→useMemo→8 effects）；窗口无其它 hook；焦点/Escape/
  Tab 陷阱/Enter 提交/范围与守卫逐字保留；无新命令/IPC/存储/文案/CSS/循环；未改 helpers/
  Chrome/List/Dock/Panels。
- 测试：更新 manage-trays/split/custom/docked/toolbars-dialog/chrome-polish 读取 hook 与
  窗口真实切片、state/ref/effect/store/memo 计数（window 0/0/0/1/0；hook 4/7/8/4/1；
  六文件合计仍 4/7/8/5/1）、行数 band 280–360（实测 281）；未删/放宽行为断言；新增
  439 行 `concept-manage-trays-state-hook.test.ts`（导出/单次调用/精确 import/type-only/
  显式扩展/无副作用 CSS/无 IPC 存储 useShell portal/无循环/state-ref-effect-store-memo
  所有权与计数/4 store 顺序/effect 顺序与依赖/beginNew-submitNew-submitRename 顺序/
  行数 band/DOM-aria-class 顺序/双语 key 无品牌 CJK）。**边界**：纯行为不变拆分；
  未真实 DOM/WebView/视觉验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 5023 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-CyWGfEXx.js 4,433,206 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6685 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 5023/0）。新增/更新测试：
`concept-entity-info-data-hook.test.ts`、`concept-manage-trays-state-hook.test.ts` 及
上述既有测试的读取路径/state 计数/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；两 lane 均为行为不变结构拆分
（未新增用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/
探针；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
