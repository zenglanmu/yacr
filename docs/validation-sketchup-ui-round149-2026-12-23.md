# 概念域 SketchUp 风格 UI 第二十九轮（2026-12-23）

本轮 2 个并发 worktree lane：Outliner 全部展开/全部折叠本地控件、Scenes 本地播放间隔设置。
主控合并、修复一处测试切片断言、运行前端测试/构建/门禁，并在真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Outliner 全部展开/全部折叠（outliner-expand）

- `outliner.ts` 新增纯 helper `outlinerCollapsibleKeys`/`collapseAllOutlinerRows`/
  `expandAllOutlinerRows`：仅 `hasChildren===true` 的真实 row（含嵌套 group/含子项的
  insert/组件）视为可折叠；不写未知/陈旧 key、不造行；结果与现有 collapsed set 相同则
  返回原引用（幂等）。
- `outliner-body.tsx` 搜索框工具栏行新增两个本地图标按钮：`plus` 展开全部、`minus`
  折叠全部，中英 aria-label/title；无真实可折叠 rows 时禁用+中性 title；仅调用
  `setCollapsed` 函数式更新（本地面板视图状态，无 state/IPC/存储/命令）；搜索激活时
  仍按完整真实 rows 树工作（查询只是临时视图），不改现有 `outlinerPanelRows` 搜索显示
  语义。新 CSS `.concept-outlinerpanel__toolbar/__viewbtn` 24px 高对齐搜索框、hover/
  disabled/focus-visible；i18n +4 `concept.outliner.expand_all/collapse_all/
  expand_all_unavailable/collapse_all_unavailable` 中英。
- 测试扩展 `concept-outliner-panel.test.ts`：嵌套组+insert 容器 keys/排除叶子/未知；
  幂等/同引用；展开清空；过滤后折叠/展开；页面源码真实按钮/aria/onClick/禁用/无 IPC/
  无存储；现有 caret/F2/双击重命名/右键/拖拽/分组不回归；CSS/i18n 无品牌开发词。
  Outliner body 811 行、outliner.ts 708 行（均 <1000）。**边界**：仅本地折叠视图状态，
  不改选择/可见性/文档/命令；未做真实 DOM 验收。

## 2. Scenes 本地播放间隔（scene-delay）

- 新增 `scene-play-delay.ts`（210 行）：`DEFAULT_SCENE_PLAY_DELAY_MS=1500`、MIN=500、
  MAX=5000、STEP=500；`isValidScenePlayDelayMs`/`clampScenePlayDelayMs`/
  `parseScenePlayDelayInput`（空/number/范围/步进分类；严格 0.5–5 秒、0.5 步进）/
  `scenePlayDelaySeconds`/`MsFromSeconds`/`formatScenePlayDelaySeconds`/
  `scenePlayDelayTimeoutMs`；`parseStoredScenePlayDelayMs`（版本 1 JSON
  `{version:1,delayMs}`，坏/旧/坏档回退 1500 且不写回）、`read/writeStoredScenePlayDelayMs`
  （try/catch、非法拒绝写、可注入测试 storage、localStorage 仅在 helper）。`scenes-panel.ts`
  的 `SCENE_PLAY_DELAY_MS` 改为默认常量别名兼容旧引用。
- `ConceptScenesPanel.tsx`（925 行）播放按钮下新增真实可编辑“播放间隔”数字输入
  （0.5–5、step 0.5、单位秒）、重置按钮、hint、中性错误；label htmlFor/aria-label/
  title/aria-describedby/aria-invalid；懒读 localStorage、`playDelayRef` 即时更新；
  `scheduleNextPlayStep` 的 setTimeout 用 `scenePlayDelayTimeoutMs(playDelayRef.current)`；
  合法输入立即生效并写入，非法只置错误不改当前值不写盘；blur/Escape 归一化回当前值，
  Enter 仅合法归一化；重置恢复 1.5s；**播放中 input/Reset 禁用**（停止后才能改；已排
  timer 用 arm 时值，下一帧读当前 ref）。CSS `.concept-scenespanel__play-interval*`；
  i18n +6 `concept.scenes.play_interval*`（play_interval/unit/hint/invalid/reset/
  reset_hint）中英。
- 新增 `concept-scenes-play-delay.test.ts`（常量/范围/步进/parse/format/clamp/坏存储
  回退不写/非法不写/storage 键/禁用/抛错安全/UI 源码真实控件 aria disabled timer 读
  ref/合法写入顺序/非法 early return/无 host 调用假命令/无 localStorage in panel/CSS/
  i18n）；更新 `concept-scenes-play.test.ts` 固定常量适配。**主控修复**：合并后首次全量
  失败 1 项——测试在 `ScenesBody()` 切片内查找 helper 的 import 语句，但 import 位于
  切片之前；已把该断言移到整 panel 模块并保留其余断言，复跑 4595/0。**边界**：这是本
  应用自有本地播放间隔（不属于文档/SketchUp 官方设置；不改 host/`cad_set_setting`/Rust）；
  播放中禁用编辑；每次合法击键即写 localStorage（无节流）；不跨标签同步；未做真实 DOM/
  存储重启验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 1（上述 import 切片断言）→ 主控修正后 PASS:
  tsc（多 tsconfig）+ Node tests 4595 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-Bjtr00Jn.css 706,701 B；index-DnjL7gYR.js 4,342,238 B）

python3 scripts/check-i18n.py       PASS: 10512 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6545 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

新增/更新测试：`concept-outliner-panel.test.ts`、`concept-scenes-play-delay.test.ts`、
`concept-scenes-play.test.ts`。

## 4. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本创建 Alpha/Beta 两场景并展开 Scenes/Outliner；`YACR_PROBE_CAPTURE
_FULL` 产出 1920×1011 合成整窗截图并人工查看（不提交）：

- **Scenes 面板**：Alpha/Beta 两行；新场景名称/保存场景；“播放动画”启用；下方“播放间隔
  1.5 秒 重置”+ hint“每次恢复场景之间的等待时间，范围 0.5-5 秒；仅保存在本机。”；
  更新场景/重命名场景布局正常，未溢出。
- **Outliner**：底部大纲面板显示搜索框及 `+` / `−` 两个本地全部展开/全部折叠按钮（无
  可折叠行时禁用态），布局正常。
- 间隔输入/重置/持久化与 Outliner 全部展开/折叠实际点击未做真实 DOM 验收，由 Node
  测试/源码断言覆盖，仍 NOT VERIFIED；前几轮界面回归正常，无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Outliner 仅本地折叠视图状态；
Scenes 播放间隔为本应用本地设置（版本 1 localStorage，范围 0.5–5 秒/0.5 步进、坏值回退
1.5s、播放中禁用、不跨标签同步、无节流），非文档/SketchUp 官方动画设置；未做真实 DOM
点击验收；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
