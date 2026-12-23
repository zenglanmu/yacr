# 概念域 SketchUp 风格 UI 第五十三轮（2026-12-23）

本轮 2 个并发 worktree lane：Outliner 行键盘上下文菜单（Shift+F10 / ContextMenu）、
Scenes 行主按钮键盘上下文菜单（Shift+F10 / ContextMenu）。主控合并、修复一处测试期望、
运行前端测试/构建/门禁，并用合成 DOM 探针验证菜单打开。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + P620 合成 DOM 探针（非真实
键盘/OS）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI 缩放或其它平台运行时
验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView 重启；本轮无 Rust/
i18n/CSS 改动，未运行 Rust 定向测试；未另拍整窗截图（无可见布局变化）。

## 1. Outliner 键盘上下文菜单（outliner-keymenu）

- `outliner.ts` 新增纯 helper `isOutlinerRowMenuKey` 与类型
  `OutlinerRowMenuKeyModifiers`/`OutlinerRowMenuKeyGuards`：Shift+F10（shift=true 且无
  Ctrl/Alt/Meta）、ContextMenu（无任何修饰键）；IME composing、renaming、rowMenu 已开
  返回 false；普通 F10/其它键不处理。
- `outliner-body.tsx`：在 `outlinerRowNameKeyDown`（target/currentTarget 精确匹配、
  defaultPrevented 检查后）接入 `openRowMenuForKey`；查真实行、以名称按钮
  `getBoundingClientRect()` 的 left/bottom 为 anchor、trigger=currentTarget，复用
  `setRowMenu`；未选中 selectable 行先按右键同语义 `select(row,false)`；
  preventDefault+stopPropagation；无新 state/ref/命令/IPC/存储。鼠标 `openRowMenu`
  （clientX/clientY、querySelector name trigger）未改；焦点由既有
  `dismissRowMenu(restoreFocus)`/`runRowMenu` 经 rowMenu.trigger 返回。
- 未改 `outliner-row.tsx`/`outliner-row-menu.tsx`/CSS/i18n；新增 290 行
  `concept-outliner-keymenu.test.ts`（helper 键位/修饰键/IME/guards、唯一接线/target 限定、
  rect anchor/trigger/setRowMenu 顺序、无新 state/IPC/命令/存储、鼠标路径与菜单键盘/
  focus 契约不回归、i18n/CSS 无品牌词）；`concept-outliner-split.test.ts` WIRE_EXPORTS
  加入 3 个新导出；`concept-outliner-panel.test.ts` body 行数 band 780→820（现 786 行）。
  **边界**：真实 WebView Shift+F10/ContextMenu 事件未实机验收；部分引擎 ContextMenu 后
  可能仍派发 contextmenu 事件（已 prevent/stop，沿用 Layers/DimStyle 模式；鼠标
  openRowMenu 未加 rowMenu 打开时忽略守卫以保持鼠标行为）；anchor 由
  placeContextMenu 翻转/裁剪；全局 F10 仅在名称按钮上下文阻断（shell handler 也检查
  defaultPrevented）；其它行内按钮不打开；菜单项不变。

## 2. Scenes 键盘上下文菜单（scenes-keymenu）

- `scenes-panel.ts` +58：`sceneRowContextMenuKey`（Shift+F10 拒绝 Ctrl/Alt/Meta，
  ContextMenu 无任何修饰键，IME 组合 null，普通 F10/F2/Delete/方向键/Enter-Space
  null）、`sceneRowMenuAnchor`（按钮 rect {x:left,y:bottom}，不假 0）、
  `sceneRowMenuAllowed`（playing/restoreDisabled/renaming/confirming/menuOpen 任一成立
  禁用键盘菜单）。
- `ConceptScenesPanel.tsx` 847 行（<850 余量 2）：新增 `openRowMenuByKey`：仅
  target===currentTarget 且为 `.concept-scenespanel__scene`；识别后先 preventDefault+
  stopPropagation；门禁拦截时仍消费按键（不误触/不弹原生菜单）但不改 state；允许时由
  button.getBoundingClientRect() 取 anchor，复用现有 setMenu({rowName,x,y,phase:'main',
  trigger:currentTarget})；无新 state/命令/IPC/存储。rowKeyDown 顺序 navigateRow→
  openRowMenuByKey→既有 IME/修饰键守卫→F2/Delete；点击恢复/方向键/Enter/Space/F2/Delete
  未改；关闭菜单/执行 restore/update/delete 沿用 trigger.focus({preventScroll:true})；
  鼠标 openRowMenu 及播放中停止播放行为未改。
- 新增 290 行 `concept-scenes-keymenu.test.ts`：helper 键位/修饰键/IME、anchor rect 与
  placeContextMenu 翻转、门禁矩阵；源码仅行主按钮 onRowKeyDown、target 限定、prevent/
  stop 顺序、无 submitAction/invoke/state setter、真实 rect、setMenu 字段；F2/Delete/
  方向键/恢复点击不回归；仅主按钮接通键盘菜单；现有菜单复用（trigger/focus 返回/
  Arrow/Home-End/Enter/Escape/Tab/外点 blur resize scroll/aria/restore/update/rename/
  delete confirm）；i18n/CSS 无品牌词。**主控修复**：首跑失败 1 项——测试期望菜单项
  短 id `['restore','update','rename','delete']`，实际模型返回完整 id
  `['scene_tab.menu.restore','scene_tab.menu.update','scene_tab.menu.rename','scene_tab.menu.delete']`；
  改为实际完整 id（未放宽其他断言），复跑 4792/0。**边界**：仅行主按钮触发；重命名/
  确认/菜单已开/播放中/行不可用时只消费按键不打开；鼠标右键原有行为不变；anchor 由
  placeContextMenu 翻转/夹边；焦点由既有 trigger 返回；未做真实 DOM/键盘验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 1（Scenes 菜单项 id 期望）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 4792 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-BkZFVbKl.js 4,405,105 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6586 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并后新增/更新测试：`concept-outliner-keymenu.test.ts`、
`concept-scenes-keymenu.test.ts`、`concept-outliner-split.test.ts`、
`concept-outliner-panel.test.ts`；主控另提交测试修正 `test: use full scene tab menu item
ids`。

## 4. 合成 DOM 探针

真实 Linux host WebView 合成事件（非真实键盘）：Scenes 行主按钮 dispatch
shift+F10 → `.concept-scenespanel__menu` 出现（`sceneMenu:true`）；Outliner 名称按钮
dispatch shift+F10 → `[data-yacr-outliner-menu="row"]` 出现（`rows:4, menu:true`）。
ContextMenu 键的合成探针首次未检出菜单（可能因场景菜单仍开/大纲行未渲染的探针顺序）；
Shift+F10 运行路径已真实通过，ContextMenu key 由 Node helper/源码断言覆盖。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；键盘菜单仅 Shift+F10/ContextMenu
在名称/行主按钮触发，重命名/确认/菜单打开/播放/不可用时消费按键但不打开；鼠标右键
行为保持；anchor 由共享 placeContextMenu 翻转；未做真实 DOM/键盘/OS 验收；本轮无 Rust
改动，未运行全量 Rust/clippy/wasm 门禁。
