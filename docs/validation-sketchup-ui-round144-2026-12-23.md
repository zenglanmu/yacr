# 概念域 SketchUp 风格 UI 第二十四轮（2026-12-23）

本轮 2 个并发 worktree lane：Scenes 面板播放动画、Outliner 主体拆分（降低 1000 行
压力）。主控合并、运行前端测试/构建/门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Scenes 面板播放动画（scene-play）

- `ConceptScenesPanel.tsx`/`scenes-panel.ts`：新增真实“播放动画/Play Animation”按钮，
  有文档、场景数 >=2、`shell.canCommand('SCENE')`、非 busy/renaming/确认删除时可用；
  播放中变“停止/Stop”，禁用其它冲突编辑控件（添加/恢复/保存/更新/重命名/删除/确认/
  输入）；按钮为本地会话 UI 状态（不持久化/无新 IPC/Rust/存储）。
- 顺序纯 helper `scenePlayOrder`：有 active 时从其下一项开始并环绕、active 作为最后
  一项；active 未知/不在列表时从第一个开始；每个场景一次、不循环；最后场景恢复确认后
  停止并按钮回 Play。
- 唯一真实路径：每步复现现有 `submitAction('restore', name)`（`SCENE RESTORE`），
  `shell.submitCommand(` 仍 1 处、`readScenes(invoke)` 仍 1 处；无 `SCENE PLAY`/新命令/
  直接 invoke。仅在 restore accepted/新鲜状态确认后 `scheduleNextPlayStep` 延时
  `SCENE_PLAY_DELAY_MS=1500` 排下一帧；首步点击即发；失败（host 拒绝/结果失败/Promise
  reject）stopPlayback 并显示宿主原因（播放语境 `play_failed {reason}`）；无过渡设置/
  假过渡/假动画。
- 交互：文档捕获阶段 pointerdown 点击 Play/Stop 之外（行/按钮/Tabs/其它面板/右键）
  立即停止；右键菜单、文档切换、卸载、读取失败、active store 被重置或由其它界面改变
  active 均停止清理 timer；已 accepted 在途 restore 允许自然 settle；无假成功。
- i18n +5 `concept.scenes.play/stop/play_hint/play_disabled/play_failed` 中英；CSS
  作用域；新增 `concept-scenes-play.test.ts`（顺序/门禁/文案/真实 funnel/无假切换/无
  直接 invoke/错误停止/冲突禁用/active 同步/timer 清理/卸载/文档切换/外部点击/CSS），
  更新 `concept-scenes-panel.test.ts` 顶部注释。**边界**：无平滑过渡（零过渡+1.5s 延迟
  的真实场景切换）；顺序为 active 下一项环绕、active 最后；播放中点击被外点停止后若
  按钮重新可用，原点击事件可能继续（安全方案先停止再执行）；已发 restore 不可取消，
  只停止后续排程；未做真实 DOM/截图验收。

## 2. Outliner 主体拆分（outliner-split）

- 新增 `domains/ui/outliner-row-menu.tsx`（177 行）：迁移 `OutlinerRowMenu` 组件与
  `OutlinerRowMenuProps`（原 outliner-body 66–228 行），仅负责浮层渲染/placement/键盘与
  指针关闭/焦点契约；菜单模型/anchor/dispatch 仍在 OutlinerBody；保留
  `placeContextMenu`/nextEnabledIndex/edgeEnabledIndex/outlinerMenuItems 逻辑，无循环
  import。
- `domains/ui/outliner-body.tsx` 935→767 行：删除已迁移菜单组件，import
  `OutlinerRowMenu` 并继续渲染；清理仅菜单使用的 imports；保留 `export function
  OutlinerBody()`、CSS import、全部 13 个 useState、handler/命令/F2/双击/右键/搜索/
  隐藏/拖拽/分组/Zoom/Erase 代码原样；`outliner.ts`/CSS 未改；无 Rust/i18n/IPC。
- `concept-outliner-panel.test.ts`（544→573 行）：overlay/菜单键盘断言改读新
  `outliner-row-menu.tsx`（无删减/放宽）；行接线仍读 outliner-body；F2/双击 useState
  总数 15（body 13 + menu 2，逐一断言）；新增结构测试（OutlinerBody 导出、import
  OutlinerRowMenu 且不再定义、menu 不 import outliner-body、tray-panels/tray-body
  import/渲染链保持）。`outliner.test.ts` 1 处 readModule 仍读 outliner-body 断言保留。
  **边界**：拆分点仅 OutlinerRowMenu 浮层，状态所有权不变；行为/文案/aria/CSS/命令零
  变更；未做真实 DOM 验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4549 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-D8Am2cW-.css 704,037 B；index-DGWQ5vld.js 4,331,901 B）

python3 scripts/check-i18n.py       PASS: 10498 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6530 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4549/0）。新增/更新测试：
`concept-scenes-play.test.ts`、`concept-scenes-panel.test.ts`、
`concept-outliner-panel.test.ts`。

## 4. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本 `SCENE SAVE Overview` 后展开“场景”面板；`YACR_PROBE_CAPTURE
_FULL` 产出 1920×1011 合成整窗截图并人工查看（不提交）：

- **Scenes 面板**：场景行 Overview（Model · SHADED）；新场景名称/保存场景；“播放动画”
  按钮显示为禁用（当前只有一个场景，真实门禁）；更新场景/重命名场景；说明行布局正常。
- 播放动画实际运行（多场景 1.5s 切换）未做真实 DOM/时间验收，由 Node 测试/源码断言
  覆盖，仍 NOT VERIFIED；Outliner 拆分无界面变化，由测试/源码契约覆盖；前几轮界面
  回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Scenes 播放为无平滑过渡的
零过渡+延迟真实恢复、单次不循环、active 下一项环绕最后 active，已发命令不可取消；
Outliner 仅文件拆分行为不变；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
