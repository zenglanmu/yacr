# 概念域 SketchUp 风格 UI 第四十轮（2026-12-23）

本轮 2 个并发 worktree lane：Preferences > Shortcuts 命令列表方向键/Home/End 焦点导航、
Getting Started 顶栏补齐 pending Layout 图标。主控合并、运行前端测试/构建/门禁，并在
真实 Linux 宿主截图审阅。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`，以及真实 Linux Wayland + Quadro P620 的 1920×1011 合成
整窗截图人工审阅（截图不入库）。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试。

## 1. Preferences Shortcuts 列表键盘导航（shortcuts-arrows）

- `preferences-shortcuts.ts`（121→204 行）新增 `SHORTCUT_LIST_NAVIGATION_KEYS`、
  `isShortcutListNavigationKey`、`ShortcutListKeyModifiers`/
  `ShortcutListNavigationOptions`/`ShortcutListNavigation`、
  `shortcutListNavigation(ids,current,key,options?)`：ArrowUp/Down 单步、Home/End
  首尾、边界 clamp 不绕回；空/单行/当前 id 不存在/过滤后仅可见/disabled 排除安全；
  IME、四修饰键、capturing 返回 handled:false；Enter/Space 等非导航键不处理。
- `ConceptShortcutsPage.tsx`（290→324 行）新增 `onRowKeyDown`，仅挂
  `.concept-preferences__list-button`（行按钮加 `data-shortcut-row={row.id}`、
  aria-keyshortcuts="ArrowUp ArrowDown Home End"）；capturing 直接 return；
  event.defaultPrevented || target!==currentTarget 限定；在 `.concept-preferences__list`
  内读取启用行按钮 `:not(:disabled)`；仅 handled 后 preventDefault+stopPropagation，
  只 focus() 目标、不 click；不新增 state/ref（useState 4/useRef 1 不变）、无新命令/
  IPC/存储；搜索输入、onAddKeyDown 捕获、选择/清除/Reset/错误/aria 原样保留。
- `concept-preferences.css` +4：`.concept-preferences__list-button:focus-visible` scope
  （1px dotted #005fb8, offset -2px）；无新 i18n。新增 271 行
  `concept-shortcuts-arrows.test.ts`（helper 方向/边界/Home-End/空/单行/未知/过滤/
  disabled、IME/修饰键/capturing、Enter/Space 不拦截；源码仅 list-button/目标限定/
  list 范围/:not(:disabled)/handled 后 prevent-stop/只 focus 不 click/无 selectRow-
  invoke-submitCommand-runCommand/新 state；现有行为回归；CSS/i18n 无品牌开发词）。
  **边界**：导航只读当前 DOM 已渲染启用行按钮，过滤后仅可见；过滤掉当前行无目标；
  capturing 不处理回退原捕获；未做真实 DOM/键盘验收。

## 2. 顶栏 pending Layout 图标（topbar-warehouse/layout）

- `toolbar.ts` 新增 `CONCEPT_LAYOUT_APP_ID='LAYOUT_APP'` 与
  `CONCEPT_LAYOUT_APP_ITEM`：labelKey `concept.tool.layout_app`、icon `drawing`、
  pendingKey `concept.pending.kernel`，无 command/action/variants/hintKey；
  `CONCEPT_TOP_TOOLBAR` 的 services 组顺序改 [WAREHOUSE3D, EXTENSIONWAREHOUSE,
  LAYOUT_APP]，紧邻 extensions 组之前；Search 仍第一、Zoom Window 顺序不变、Extensions
  仍最后。i18n +1 `concept.tool.layout_app`（“发送到布局”/“Send to Layout”，共 10531）；
  `ConceptTopToolbar` 仅注释更新（说明这是布局交付能力，不是真实 LAYOUT 图纸布局命令）。
- 沿用 TopToolButton/itemEnabled/unavailable：pending 无 token → itemEnabled false，
  is-disabled/aria-disabled、无 onClick，title 为 `concept.pending.kernel`
  （“此版本中不可用。”）；无文档也显示；不进入左栏/命令目录/快捷键/Help Center；
  无假 command/action/variants；本轮 top-bar-only，不改 menus.ts/菜单 pending 集；
  `LAYOUT_APP` 与真实 `LAYOUT` 命令明确区分。
- 测试更新 `concept-chrome-parity`/`concept-topbar-extensions`/`concept-topbar-search`/
  `concept-topbar-zoom`：services 顺序三项；允许且仅允许已知 pending；无 token/variants/
  可执行假按钮；其余行仍单真实 dispatch；排除左栏/目录/快捷键/Help；双语中性 pending
  文案无品牌/开发词；Search/Zoom Window/Extensions 顺序不变。**边界**：仅顶栏 pending
  禁用展示（无 LayOut/布局交付后端）；不是真实 LAYOUT 命令；未做真实 DOM 点击/截图。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4692 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BTqGsYug.css 707,097 B；index-DEwTmlMB.js 4,363,150 B）

python3 scripts/check-i18n.py       PASS: 10531 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6560 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（两 lane 合并后首次全量 `npm test` 即 4692/0）。新增/更新测试：
`concept-shortcuts-arrows.test.ts`、`concept-chrome-parity.test.ts`、
`concept-topbar-extensions.test.ts`、`concept-topbar-search.test.ts`、
`concept-topbar-zoom.test.ts`。

## 4. 真实 Linux 宿主截图审阅

用内嵌当前 dist 的 `app-linux` debug `yacr`（Wayland native-below、Quadro P620 / Vulkan /
Mailbox），合成 DOM 脚本切换 concept 域；`YACR_PROBE_CAPTURE_FULL` 产出 1920×1011 合成
整窗截图并人工查看（不提交）：

- **Getting Started 顶栏**：navigate 后显示两个禁用文件夹图标（warehouse）与新增禁用
  布局（drawing）图标，随后 Extensions 真实插件图标；Search 最左，顺序/高度正常，无
  溢出。
- Shortcuts 列表方向键实际运行未做真实 DOM/键盘验收（由 Node helper/源码断言覆盖），
  仍 NOT VERIFIED；顶栏 pending 图标 title 交互未做真实 DOM 验收；前几轮界面回归正常，
  无 AI 插件失败模态。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；Shortcuts 仅本地焦点移动、
capturing 时不处理；LAYOUT_APP/warehouse 图标为 pending 禁用中性提示、无真实 LayOut/
warehouse 功能、与真实 LAYOUT 命令无关；未做真实 DOM 点击/键盘验收；本轮无 Rust 改动，
未运行全量 Rust/clippy/wasm 门禁。
