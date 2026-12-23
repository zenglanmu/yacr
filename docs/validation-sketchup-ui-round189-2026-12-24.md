# 概念域 SketchUp 风格 UI 第六十九轮（2026-12-24）

本轮 1 个 worktree lane，行为不变的结构拆分：Scenes 面板行菜单/删除确认逻辑抽到 hook。
主控合并、修复一处新测试的正文顺序 marker（`documentLabel === null` 先命中 read effect
内的同名判断），运行前端测试/构建/门禁与 cargo build；无可见布局变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. Scenes 面板菜单 hook 拆分（scenes-menu-hook）

- `ConceptScenesPanel.tsx` 628→538 行：保留读取/read effect、`submitAction` 唯一命令
  漏斗/恢复失败结算、useScenesPlayback、rename editor、navigation/rowKeyDown、addScene、
  JSX/DOM/class/aria；`ScenesBody` 具名导出/props/tray-display-bodies/tray-body 链未变。
- 新增 `useScenePanelMenu.ts`（254 行）：
  * `useScenePanelMenuState()`：menu/confirmDelete state + requestDeleteConfirm/
    cancelDeleteConfirm + setter；在 playback hook 之前调用（playAvailable 需要 editing）。
  * `useScenePanelMenu(options)`：menuRow/menuModel 派生、openRowMenuByKey、
    openRowMenu、dismissRowMenu、runRowMenu、runDeleteConfirm、行消失关闭 effect；放在
    原菜单关闭 effect 的位置（read effect 后、settle effect 前），effect 注册顺序保持
    playback 3 effects→document reset→read→menu close→settle。Hook 仅 import react +
    scene-tabs/scenes-panel/scenes 纯 helper/类型；无新命令/IPC/存储/文案/CSS/循环。
  * submitAction/beginRename 通过本渲染闭包箭头传给 hook（与 round188 tabs hook 同
    模式，实际事件时调用）；renaming 传 boolean（值同 renaming !== null）；body 前置
    纯派生 busy/restoreDisabled（纯值语义不变）；submitAction/beginRename 仍在 early
    no-document return 之后。
- 状态计数按真实位置：body useState 10→8、effects→3；hook 2 useState/1 useEffect/0 ref；
  setMenu(null)=3、setConfirmDelete(null)=5；行数 band 580–650→480–540（实测 538）。
- 测试：更新 scenes-panel-split/row-menu/keymenu/row-keyboard/row-split/playback-split/
  panel-chrome/panel/row-arrows/play/play-delay/chrome-polish 读取 hook 或新结束标记、
  更新 state/effect/setter 计数；未删/放宽行为断言；新增 608 行
  `concept-scenes-panel-menu-hook.test.ts`（hook 导出/旧文件 import+各调用一次/精确
  import/type-only/显式/无循环/state-ref-effect-setter 所有权/调用与 effect 顺序/open-
  gate-dismiss-focus-delete-confirm 顺序/行消失 close effect 依赖、菜单 model 行事实/
  行数 band/无品牌 CJK 开发口吻）。**主控测试修复**：首跑 FAIL 1：正文顺序 marker
  `if (documentLabel === null) {` 先命中 read effect 内同名判断（位于 hook 调用前），
  导致顺序断言失败 → marker 改为唯一早退 `return <p className="concept-panel__hint">...`
  行；未放宽核心断言，复跑 4964/0。
- 未改 scenes-panel.ts/ScenePanelContextMenu/ScenePanelRow/ScenesPanelHeader/List/
  Actions/ScenePlayInterval/useScenesPlayback/CSS/i18n/Rust/其它 lane。**边界**：纯行为
  不变拆分；未真实 DOM/浏览器/WebView/键鼠/菜单交互验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 1（documentLabel marker 先命中 read effect）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 4964 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-CKZc1XR6.js 4,427,798 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6667 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

修正后全量 `npm test` 4964/0。新增/更新测试：`concept-scenes-panel-menu-hook.test.ts`
及上述既有测试的读取路径/state 计数/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；纯行为不变结构拆分（未新增
用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/探针；
本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
