# 概念域 SketchUp 风格 UI 第六十七轮（2026-12-24）

本轮 1 个 worktree lane，行为不变的结构拆分：Scenes 面板播放逻辑抽到 hook。主控合并、
修复两处旧测试的 submitAction 切片误命中（新 `submitActionRef`），运行前端测试/构建/
门禁与 cargo build；无可见布局变化，未另拍截图/探针。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM/视觉验收。

## 1. Scenes 播放逻辑 hook 拆分（scenes-playback-hook）

- `ConceptScenesPanel.tsx` 720→628 行：保留 `ScenesBody` 具名导出/props/tray 链、
  read/pending/problem/editor/menu/confirmDelete/active store、`submitAction` 唯一命令
  漏斗、restore/failed 分支结算、菜单/键盘/重命名/删除交互、DOM/class/aria/顺序、
  CSS/i18n；新增 `submitActionRef` 桥接 hook 播放步骤；纯派生值 scenes/hasAnswer/
  canScene/actionBusy/ready/editing/playAvailable 提前到 hook 调用前计算。
- 新增 `useScenesPlayback.ts`（183 行）拥有：playing state；playingRef/playTimerRef/
  playQueueRef/playIndexRef/playAwaitingRef/playConfirmedRef/playSubmitRef/
  playDocumentRef/sceneNamesRef/documentRef 共 10 refs；clearPlayTimer/stopPlayback/
  scheduleNextPlayStep/submitPlayStep/startPlayback；三个 effect（Play 外点击 capture、
  卸载清理、active 变化停止），并调用现有 useScenePlayInterval() 返回 interval 控件
  绑定。
- 时序/效果注册顺序保持：hook 在主体 effects 前调用，内部 3 effect 先注册，随后主体
  document reset/read/menu/settle（pointerdown→unmount→active→document reset→read→
  menu→settle）；`submitPlayStep` 经 submitActionRef 调 `submitAction('restore', target)`；
  `startPlayback` 清理动作经 onStart 回调按原顺序 clearPlayTimer→onStart（清 menu/
  confirm/rename/problem）；无新命令/IPC/存储 key/文案/CSS/循环 import；hook 仅 import
  现有 helper，无 shell/invoke/readScenes/storage；未改 scenes-panel.ts/
  scene-play-delay.ts/ScenePlayInterval/ScenesPanelHeader/List/Actions/Row/ContextMenu/
  CSS/i18n/Rust。
- 状态计数按真实位置更新：主体 useState 11→10、useRef 12→3；hook 1 useState/10 useRef/
  3 useEffect；行数 band 主体 580–650（实测 628）、hook <1000（实测 183）。
- 测试：更新 panel-split/play/play-delay/panel-chrome/row-arrows/row-split/
  model-info-animation/chrome-polish 源码扫描与清单（timer/queue/refs/start/stop/advance
  改读 hook；restore/failed 分支、Play 按钮、菜单与命令漏斗留主体；未删/放宽断言）；新增
  `concept-scenes-playback-split.test.ts`（hook 导出/interface/旧文件 import+单次调用+
  tray 链/精确 import+type-only+显式扩展/无循环/状态所有权/无命令 IPC 存储 文案 CSS/
  timer-cleanup-start-settle 顺序/行数 band/interval 返回绑定）。**主控测试修复**：首跑
  FAIL 2：旧测试 `indexOf('const submitAction')` 新命中前置 `const submitActionRef`
  切片，导致 panel slice 含未预期的 setActiveScene/renameActiveScene → 两处断言改为
  `indexOf('const submitAction = (')`；未放宽核心断言，复跑 4946/0。**边界**：纯行为
  不变拆分；最大风险点是 submitActionRef 桥接时机与 onStart 清理顺序，已按原顺序照搬；
  未真实 DOM/浏览器/WebView/键鼠验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 2（submitAction slice 命中 submitActionRef）→ 修正后 PASS:
  tsc（多 tsconfig）+ Node tests 4946 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-Dhnqh7Ch.js 4,426,079 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6661 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

修正后全量 `npm test` 4946/0。新增/更新测试：`concept-scenes-playback-split.test.ts` 及
上述既有测试的读取路径/state 计数/行数 band 更新。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；纯行为不变结构拆分（未新增
用户功能/命令/IPC/i18n/CSS）；未做真实 DOM/视觉验收；无可见布局变化未另拍截图/探针；
本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
