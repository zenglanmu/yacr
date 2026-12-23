# 概念域 SketchUp 风格 UI 第二十三轮（2026-12-23）

本轮 2 个并发 worktree lane：F1 打开本地帮助中心、Model Info > Text 当前文字样式真实
标记；并在本轮推送前按要求把 iOS 独立 CI 改为仅手动触发（避免分支 push 时反复失败）。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`、`check-workflows.py`、`test-ios-host.py`，以及真实
Linux Wayland + Quadro P620 的 1920×1011 合成整窗截图/F1 探针（非真实鼠标/键盘）。没有
参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI 缩放或其它平台运行时验收；
Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView 重启；本轮无 Rust 改动，未
运行 Rust 定向测试。

## 1. F1 打开本地帮助中心（f1-help）

- `shortcuts.ts`：`ConceptShortcut` 新增 `{kind:'help'}`；新增 `isConceptHelpShortcut
  (event)`（无 Ctrl/Alt/Meta、非 IME/ keyCode229、`key==='F1'`，Shift 对功能键不敏感）；
  `conceptShortcut` 在既有 typing/popup/textStep/gripDrag 与修饰键守卫之后解析 F1 →
  help；字母/Shift+字母/Shift+Z/Shift+S/Space 语义未改；F1 不进入可绑定表/默认表/命令
  目录。
- `ConceptShortcuts.tsx`：复用 capture keydown 监听；F1 在 capture 阶段
  `preventDefault()+stopPropagation()` 并调用本地 Help Center，先于浏览器默认与共享
  shell/命令行 bubble 监听（共享 shell 处理 F2/F3/F7/F8/F9/F10/drafting，不含 F1）；
  `openHelpForActiveTool()` 读最新 `shell.status.tool`，经 `instructorHelpCommand`
  （内部 `conceptHelpEntryForToolKey`）真实映射：有映射传 command，无映射无参打开首页；
  bubble 层保留 help fallback；不经过 canCommand/submitCommand、无 invoke/cad_command。
  输入/select/textarea/contentEditable、popup/aria-modal 对话框（含 Help 自身/快捷键
  捕获偏好）、textStep、gripDrag、IME 下 F1 返回 none；卸载清理监听不变。
- 测试扩展 `concept-help-center.test.ts`：F1 解析/守卫/不影响其它键/不进命令表默认表、
  修饰键/IME/键盘归属上下文拒绝、ConceptShortcuts 源码 capture preventDefault+
  stopPropagation+openHelpForActiveTool、真实深链/无参回退、无 submitCommand/
  canCommand/invoke/cad_command/runCommand、监听清理/无品牌开发词。**边界**：F1 仅
  concept 域；未实机验证浏览器 F1 默认拦截与焦点/模态行为（主控合成 F1 探针见 §4）。

## 2. Model Info > Text 当前样式标记（text-current）

- `ConceptModelInfoTextPage.tsx` 从 `useShell()` 读取 `status?.currentProperties?.textStyle`
  传入 `modelInfoTextStyles({..., currentStyle})`；不把首行当 current、不伪造。匹配语义
  复用现有 `properties/text-style.ts` 的 `textStyleIsCurrent`（trim、大小写不敏感，与
  TextStyleDialog 一致）；仅当 token 有效且与行名匹配才标记。
- `model-info-styles.ts`：`ModelInfoTextStyleRow` 新增真实 `current`；视图新增
  `currentStyle` 与 `currentStyleListed`；token 在列表内时匹配行显示“当前/Current”徽标
  （`.concept-model-info__styles-badge.is-current` scoped）；token 不在列表内时不追加
  假行，列表下显示真实说明“当前文字样式：{name}（不在样式列表中）/ Current text style:
  {name} (not in the style list)”；loading/no-document/unavailable/empty 不展示 current。
  i18n +2 `concept.model_info.text.current`/`current_style` 中英；无新写入/按钮/命令/IPC/
  Rust；未触碰 Dialog/Dimensions/其它 lane。
- 测试扩展 `concept-model-info-styles.test.ts`：current 匹配 exact/trim/case、不在列表
  报告不伪造行、缺失/空白/非法类型不标记、无文档/loading/empty/unavailable 不携带
  current、页面真实读取 currentProperties.textStyle、无假 rows[0]/current:true、CSS
  scope/i18n 无品牌开发词；Dimensions 断言保留。**边界**：旧宿主缺失
  currentProperties.textStyle 不显示任何当前标记；仅静态/契约层，未做真实 DOM/截图。

## 3. iOS 独立 CI 改为仅手动触发（本轮推送前按用户要求）

- `.github/workflows/ios.yml` 的 `on:` 移除 `push: branches: ['**']`，仅保留
  `workflow_dispatch`；注释说明分支 push 不再运行 iOS CI、发布 tag 仍由 `build.yml` 的
  `ios-release` 负责。未改 `core.yml`/`build.yml` 的 Linux/Windows/macOS/Android/Web 或
  release job 契约。
- 同步文档：`docs/ci.md`（ios-release 边界：`ios.yml` 仅手动、不随分支 push）、
  `docs/build.md`（CI ios.yml 仅手动 workflow_dispatch）、`docs/ios-app.md`（CI 入口仅
  手动 workflow_dispatch）。`check-workflows.py` PASS（5 workflow files，required jobs/
  release gating/browser entry 契约完整）；`test-ios-host.py` PASS（ios-host OK，自测
  通过）。**边界**：`ios-release` tag/manual job 仍在 `build.yml` 中（未取消）；仅取消
  独立 ios.yml 的分支 push 自动运行。

## 4. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4540 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-YgjrtQDL.css 703,183 B；index-TuuKDPe6.js 4,328,437 B）

python3 scripts/check-i18n.py       PASS: 10493 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6528 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
python3 scripts/check-workflows.py   PASS
python3 scripts/test-ios-host.py     PASS（ios-host OK）
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4540/0）。新增/更新测试：
`concept-help-center.test.ts`、`concept-model-info-styles.test.ts`。

## 5. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本在 concept 域对 window 派发 F1 keydown；`YACR_PROBE_CAPTURE_FULL`
产出 1920×1011 合成整窗截图并人工查看（不提交）：

- **F1 帮助中心**：按 F1 打开本地“帮助中心”窗口（分类/搜索/真实工具列表与快捷键/详情/
  运行工具/本地参考），布局与既有 Help Center 一致、未溢出。
- Model Info Text 当前样式标记未做真实 DOM/截图验收，由 Node 契约/源码断言覆盖，仍
  NOT VERIFIED；iOS CI 修改由 workflow 契约测试覆盖；前几轮界面回归正常，无 AI 插件
  失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；F1 仅 concept 域且上下文不可用
时回落原行为；Text 当前标记依赖 host currentProperties.textStyle；iOS 独立 CI 仅手动可
用、发布 tag 的 ios-release 仍保留；未运行全量 Rust/clippy/wasm 门禁。
