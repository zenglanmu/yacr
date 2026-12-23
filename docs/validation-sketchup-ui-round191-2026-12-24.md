# 概念域 SketchUp 风格 UI 第七十一轮（2026-12-24）

本轮 1 个 worktree lane，行为不变的结构拆分：Scenes 面板读取状态/effect 抽到 hook。
主控合并、运行前端测试/构建/门禁与 cargo build，并在真实 Linux 宿主用合成 DOM 事件
复验 Scenes 重命名/F2、Shift+F10 菜单与播放启动；无可见布局变化，未另拍整窗截图。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Wayland + P620 宿主上的合成 DOM 探针（非真实
键盘/OS 输入）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI 缩放或其它平台
运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView 重启；本轮无
Rust/i18n/CSS/用户行为改动，未运行 Rust 定向测试；无真实 DOM 视觉验收。

## 1. Scenes 面板读取状态 hook 拆分（scenes-data-hook）

- `ConceptScenesPanel.tsx` 479→390 行：保留 `ScenesBody` 具名导出/无 props/tray 链、
  `submitAction` 唯一命令漏斗、恢复/update 结算、文档 reset effect、settle effect、
  useScenesPlayback、菜单/重命名 hooks、选择、行键盘、addScene、JSX；`ScenesBody` 路径
  与导出不变。
- 新增 `useScenesPanelData.ts`（171 行，导出两个 hook）：
  * `useScenesPanelData`：拥有 nonce/state/pending/problem 四个 state、pendingRef/
    readSequenceRef；无 effect；在原 body state 槽位调用，保持 useI18n/useShell→state/
    ref 槽位顺序。
  * `useScenesPanelRead`：拥有唯一 `readScenes(invoke)` effect，逐字保留
    `documentLabel === null` 复位、readSequenceRef 序号、live 清理、loading/ready/error、
    accepted save/delete/rename 的 fresh-read 结算、playingRef 错误停止、pending
    non-restore unconfirmed，deps `[documentLabel, entityCount, commandCount, nonce]`。
  * 调用于文档 reset effect 之后、useScenePanelMenu 之前；effect 注册顺序保持
    playback 3 effect→document reset→read→menu close→settle；新增一个无条件 hook 槽位，
    其余顺序不变。
- 未改 useScenesPlayback/useScenePanelMenu/useScenePanelRename/scenes-panel.ts/Row/List/
  Header/Actions/ContextMenu/CSS/i18n/Rust；新 hook 不新命令/IPC/存储/文案/CSS/循环。
- 测试：更新 scenes 源码扫描/结构测试 16 个（panel/panel-split/panel-chrome/
  panel-menu-hook/playback-split/rename-hook/row-arrows/row-keyboard/row-menu/
  row-split/keymenu/active/play/play-delay/scenes.test/chrome-polish）读取 dataHook 或
  真实切片、更新 state/ref 计数与行数 band（panel 380–450 实际 390；dataHook 171）；
  未删/放宽行为断言；新增 352 行 `concept-scenes-data-hook.test.ts`（导出/精确 import/
  无循环/状态所有权/effect 顺序/行数 band/无品牌 CJK）。**边界**：纯行为不变拆分；
  若未来在 hook 注释写 `readScenes(invoke)` 会破坏唯一读取点计数断言（当前注释规避）；
  未真实 DOM/浏览器/WebView 键鼠验收。

## 2. 真实 Linux 宿主探针（合成 DOM 事件）

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620）打开
四线夹具并切到 concept：
- 保存 Alpha/Beta 后打开 Scenes 托盘，行数 2；
- 对首个 `.concept-scenespanel__scene` 派发 F2 → 出现 `.concept-scenespanel__rename-input`
  （hasRenameInput:true）；输入 Gamma + Enter 后行名变为 `GammaModel · SHADED` /
  `BetaModel · SHADED`，证明重命名提交/读回正常；
- 行主按钮派发 Shift+F10 → `.concept-scenespanel__menu` 出现（menu:true），Escape 关闭；
- 恢复 Alpha 后点击播放按钮并等待 200ms → `.concept-scenespanel__play[data-playing="true"]`
  出现（playing:true），证明播放 hook 与按钮状态正常。
- 首次探针用错误 class `.concept-scenespanel__playing` 判 playing 得 false；改为真实
  `data-playing` 属性后为 true。
- **边界**：均为合成 DOM 事件/按钮点击，不是真实 OS 键盘/鼠标；探针改动了内存中场景名/
  播放状态但未保存文档；不构成真实键盘/视觉验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4983 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BmxNSZtV.css 707,580 B；index-B_YqJ9WB.js 4,429,457 B）

python3 scripts/check-i18n.py       PASS: 10551 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6673 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（lane 合并后首次全量 `npm test` 即 4983/0）。新增/更新测试：
`concept-scenes-data-hook.test.ts` 及上述 16 个既有 scenes 源码扫描测试。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；纯行为不变结构拆分（未新增
用户功能/命令/IPC/i18n/CSS）；探针为合成 DOM 事件不是真实键盘/OS 输入；未做真实 DOM/
视觉验收；无可见布局变化未另拍整窗截图；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm
门禁。
