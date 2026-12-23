# 概念域 SketchUp 风格 UI 第三十二轮（2026-12-23）

本轮 1 个 worktree lane：Model Info > Animation 的 Scene Delay 改为本应用本地真实可编辑
设置，并与 Scenes 播放间隔共享同一 store。主控合并、运行前端测试/构建/门禁，并在真实
Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Model Info Animation 本地 Scene Delay（animation-delay）

- `scene-play-delay.ts`（209→275 行）扩展为共享外部 store：新增
  `getScenePlayDelayMs`/`subscribeScenePlayDelay`/`setScenePlayDelayMs`/
  `resetScenePlayDelayStoreForTests`；保持版本 1 `yacr.concept.scenePlayDelay`、坏值回退
  不写回、非法不写；测试存储注入清缓存。
- `ScenePlayInterval.tsx`（169→184 行）：`useScenePlayInterval()` 改为
  useSyncExternalStore 订阅共享 store；本实例合法输入保留原始草稿至 blur/Enter/Escape
  归一化；另一实例修改时立即同步草稿/错误并更新播放 timer ref；DOM/aria/id/class/文案/
  播放中禁用/Reset/错误/写入顺序保持。
- `ConceptModelInfoStaticPages.tsx`（76→128 行）：AnimationPage 的 **Scene Transitions**
  保持原静态禁用官方控件（Enable scene transitions/秒）不变；**Scene Delay** 改为真实可
  编辑数字输入（0.5–5、0.5 步进、单位秒），接共享本地 hook（默认 1.5s、合法立即写、非法
  只显示局部中性错误不改值不写、blur/Escape/Enter 归一化、重置按钮恢复 1.5s、local-only
  hint“仅保存在本机，用于场景播放间隔。”）；Classifications/Geo 仍 display-only；
  `ConceptModelInfoDialog`/Controls/Sidebar 未改；无新命令/IPC/Rust/文档字段/
  `cad_set_setting`。
- `concept-model-info.css` 新增 `.concept-model-info__scene-delay-input` 宽度/右对齐/
  focus/invalid 与 hint 样式，scope 在 concept-model-info*；i18n +4
  `concept.model_info.animation.scene_delay_hint/reset/reset_hint/invalid` 中英。
- 测试：新增 340 行 `concept-model-info-animation.test.ts`（真实输入/aria/Reset/hint/
  error、Transitions 仍禁用、共享 store 订阅同步、非法不写、坏/异常存储回退、i18n/CSS、
  无 invoke/IPC/命令/文档字段）；更新 `concept-scenes-play-delay.test.ts` 增加共享 store
  行为并迁移原断言至 hook 实际位置（未删减）；更新 `concept-scenes-panel-split.test.ts`/
  `concept-scenes-play.test.ts`（共享 store 接线/播放中禁用/timer ref 回归）；
  `concept-model-info-split.test.ts` StaticPages import 集与 Classifications/Geo 无状态
  断言。**边界**：Scene Delay 是本应用本机设置（不入文档、不写 host 设置、不跨标签同步）；
  Scenes 自身输入/重置仍 disabled playing；Model Info 页无播放状态，始终可编辑，修改后
  共享 store/playDelayRef 更新，下一次排程 timer 用新值；未做真实 DOM/存储重启验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4623 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-CmJSavGV.css 707,002 B；index-DQoIlnp0.js 4,346,325 B）

python3 scripts/check-i18n.py       PASS: 10517 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6550 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（lane 合并后首次全量 `npm test` 即 4623/0）。新增/更新测试：
`concept-model-info-animation.test.ts`、`concept-scenes-play-delay.test.ts`、
`concept-scenes-panel-split.test.ts`、`concept-scenes-play.test.ts`、
`concept-model-info-split.test.ts`。

## 3. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本打开 Model Info 的“动画”页；`YACR_PROBE_CAPTURE_FULL` 产出
1920×1011 合成整窗截图并人工查看（不提交）：

- **Model Info > 动画**：场景过渡（启用场景过渡复选 + 秒 spinbox 禁用）；场景延迟显示
  可编辑 1.5、单位秒、重置按钮及 hint“0.5-5 秒，步进 0.5；仅保存在本机，用于场景播放
  间隔。”；布局正常未溢出。
- Scene Delay 输入/重置/跨组件共享同步与 Scenes 播放间隔实际点击未做真实 DOM 验收，
  由 Node 测试/源码断言覆盖，仍 NOT VERIFIED；前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Scene Delay 为本机设置（版本 1
localStorage，非文档/官方动画字段，不跨标签同步），修改后下一帧/下一次排程生效；
Scene Transitions 仍为禁用占位（无过渡插值后端）；未做真实 DOM 点击/存储重启验收；本轮
无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
