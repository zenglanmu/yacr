# 概念域 SketchUp 风格 UI 第三十九轮（2026-12-23）

本轮 2 个并发 worktree lane：Scenes 行主按钮方向键/Home/End 焦点导航、Outliner 行名称
方向键/Home/End 焦点导航（均纯本地焦点/无障碍增强，不改选择/命令/数据）。主控合并、运行
前端测试/构建/门禁；本轮无可见布局变化（仅 hint/title/aria 提示），未另拍整窗截图。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试；本轮未做真实 DOM/键盘运行探针。

## 1. Scenes 行主按钮焦点导航（scenes-arrows）

- `scenes-panel.ts`（195→284 行）新增 `SCENE_ROW_NAVIGATION_KEYS`（ArrowUp/Down/
  Home/End）、`isSceneRowNavigationKey`、`SceneRowKeyModifiers`、`SceneRowKeyGuards
  {renaming,confirming,menuOpen}`、`SceneRowNavigation`、`sceneRowNavigation(names,
  current,key,composing,modifiers,guards)`：clamp 不绕回、Home/End、空/单行/未知当前
  安全、IME/修饰键/open 编辑器→handled:false、Enter/Space/F2/Delete 不处理。新增
  `scene-row-focus.ts` 焦点胶水：按 dataset.sceneName 定位目标，仅 `!next.disabled`
  时 focus()，不 click/不改状态。
- `ConceptScenesPanel.tsx` 879→897 行：`navigateRow` 仅在行主按钮 onKeyDown 的
  rowKeyDown 最先执行；event.target===currentTarget；从 `.concept-scenespanel__list`
  读 `button.concept-scenespanel__scene:not(:disabled)`；guards=renaming/confirming/
  menu；handled 后 preventDefault+stopPropagation；未处理键回退原 F2/Delete 分支；
  Enter/Space 原样交原生 click（恢复一次）；行主按钮加 `data-scene-name`；
  aria-keyshortcuts 在 renameKeyReady 时扩为 `ArrowUp ArrowDown Home End F2 Delete`；
  底部 hint 追加 `concept.scenes.row_nav_hint`（i18n +1，中英共 10530）。无新 state/ref
  （useState 11/useRef 12 不变）、无新 IPC/命令/存储；ScenePanelContextMenu/
  ScenePlayInterval/tabs/CSS 未改；split 测试 <900 行阈值 898 留余量。
- 新增 `concept-scenes-row-arrows.test.ts`：helper 方向/边界 clamp/Home-End/空/单行/
  未知/disabled 列表；focus 胶水只聚焦启用目标不 click；IME/修饰键/guards；源码主按钮
  接线/目标限定/Enter-Space 不拦截/F2-Delete 保留/无 click-submitCommand-runCommand-
  invoke-新 state；既有 restore/delete confirm/rename/play/active/fresh-read 保留；i18n/
  CSS 品牌词。更新 `concept-scenes-row-keyboard.test.ts` aria 期望为含箭头键新值。
  **边界**：disabled 行由 :not(:disabled) 排除（全 disabled 安全无目标）；导航是纯本地
  焦点、不依赖命令可用性（restoreDisabled 时按钮 disabled 不收键）；未做真实 DOM/键盘
  验收。

## 2. Outliner 行名称焦点导航（outliner-arrows）

- `outliner.ts` +84：新增 `OUTLINER_ROW_NAME_NAVIGATION_KEYS`、`isOutlinerRowNameNavigationKey`、
  `OutlinerRowNameKeyModifiers`、`OutlinerRowNameKeyGuards`、`OutlinerRowNameNavigation`、
  `outlinerRowNameNavigation(...)`：上下步进/clamp 不绕回/Home-End/空列表/单行/未知
  当前/IME/修饰键/守卫。
- `outliner-body.tsx` +44：新增 `outlinerRowNameKeyDown`，仅挂可选择行名称
  `button.concept-outlinerpanel__name`（`data-outliner-key={key}`）；按 DOM 顺序读取
  `.concept-outliner` 内 `button.concept-outlinerpanel__name:not(:disabled)`；
  event.target===currentTarget 限定；识别键 preventDefault+stopPropagation；next.focus()；
  Enter/Space/F2/Delete 不拦截，继续冒泡到 li 原 rowRenameKeyDown/rowDeleteKeyDown；
  不可选择行仍 span 无绑定；title 追加 `concept.outliner.name_nav_hint`（i18n +1 中英）；
  未改 aria-keyshortcuts（保留 F2/Delete）；无新 state/ref（13/1 不变）/命令/IPC/存储；
  CSS focus-visible 已有。
- 新增 292 行 `concept-outliner-arrows.test.ts`：helper 导航/边界/Home-End/空/单行/未知/
  disabled 跳过/折叠与搜索过滤后仅当前可见行/不可选择 member 排除/IME/修饰键/renaming/
  rowMenu 守卫；源码仅名称按钮/目标限定/:not(:disabled)/IME/四修饰键/handled 后
  prevent/stop/无 click-invoke-runCommand-submitCommand-state/state-ref 计数；F2/Delete/
  双击/选择/折叠/全部展开折叠/搜索/拖拽/分组/隐藏/右键回归；i18n/CSS（剥离注释）无品牌
  词。**边界**：导航只读当前 DOM 已渲染启用可选择名称按钮，搜索过滤/折叠隐藏子行/重命名
  input 替换/未来 disabled 行自然反映；不可选择行 span 不参与；重命名/菜单打开时
  handled:false 不抢占；Enter/Space 原生 click；F2/Delete 冒泡原语义；未做真实 DOM/键盘
  验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4685 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-CmJSavGV.css 707,002 B；index-DlLdK9q_.js 4,361,674 B）

python3 scripts/check-i18n.py       PASS: 10530 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6559 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4685/0）。新增/更新测试：
`concept-scenes-row-arrows.test.ts`、`concept-scenes-row-keyboard.test.ts`、
`concept-outliner-arrows.test.ts`。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；键盘仅本地焦点移动，不改变
选择/active/不执行命令，Enter/Space 由原生 click 执行一次；Scenes 全 disabled 无目标，
Outliner 不可选择/span 不参与；未做真实 DOM/键盘验收；本轮无可见布局变化未另拍截图；
本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
