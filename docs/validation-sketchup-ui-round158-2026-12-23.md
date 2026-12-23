# 概念域 SketchUp 风格 UI 第三十八轮（2026-12-23）

本轮 2 个并发 worktree lane：Help Center 条目列表键盘导航、Tags 行名称方向键/Home/End
焦点导航（均纯本地焦点/无障碍增强，不改 click/命令）。主控合并、修复两处测试扫描
（CSS 参考注释、泛型 hook 计数）、运行前端测试/构建/门禁；本轮无可见布局变化（Tags
仅 title 提示），未另拍整窗截图。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust 改动，未运行 Rust 定向测试；本轮未做真实 DOM/键盘运行探针。

## 1. Help Center 条目列表键盘导航（help-keys）

- `help.ts`（313 行）新增 `HELP_ENTRY_NAV_KEYS`（ArrowUp/ArrowDown/Home/End）、
  `isHelpEntryNavKey`、`HelpEntryNavKey`、`helpEntryNavigation(ids,current,key)`：单列
  上下移动、边界 clamp 不绕回、Home/End 首尾、空列表/当前项不在可见列表/未知 current
  返回 `handled:true,target:null`、Enter/Space/左右/其它 `handled:false`。
- `ConceptHelpDialog.tsx`（380 行）：行按钮新增 `data-help-entry` 与唯一
  onKeyDown=entryKeyDown(event, entry.command)；entryKeyDown 在按钮上处理 IME
  （nativeEvent.isComposing/keyCode229）并忽略 Alt/Ctrl/Meta/Shift；事件时从当前 rows
  构造可见且存在/已连接/未禁用的 focusableCommands，调用 helper，识别键
  preventDefault+stopPropagation，聚焦 rowRefs 目标；Enter/Space 直接 return 保持原生
  click（选择/详情/Run Tool 路径不变）；无新 state/ref/命令/IPC/存储；运行工具仍唯一
  shell.submitCommand(command)。
- 新增 326 行 `concept-help-keys.test.ts`：helper 键集/上下/边界 clamp/Home-End/过滤后/
  当前项隐藏/空列表/Enter-Space 不处理；真实 `filterConceptHelpEntries` 工具视图与快捷
  键视图仅导航当前可见行；源码仅 2 处 onKeyDown（分类 tab+条目按钮），搜索框/Run Tool
  无 onKeyDown；IME/修饰键守卫/focusable 过滤/无 selectEntry-runSelected-runCommand-
  setState-click 副作用；Escape/F1/Shift+S/真实 click/单次 submitCommand 不回归；
  useState=5/useRef=5（主控修正扫描正则以匹配泛型）；无 invoke/localStorage；CSS
  focus-visible 与 fixture 行高 24；i18n 无硬编码 CJK。**边界**：工具与“键盘快捷键”
  分类共用同一 rows 列表，均获得焦点导航，快捷键列表不额外触发命令；仅上下/Home/End；
  左右键不处理（分类 tab 原有行为保留）；焦点移动不改变 selected/详情；Enter/Space 原生
  click 选择一次；过滤后被过滤当前项无目标；未做真实 DOM/键盘验收。

## 2. Tags 行名称焦点导航（tags-arrow）

- `tags.ts`（约 600 行）新增 `CONCEPT_TAG_NAME_NAVIGATION_KEYS`、`isConceptTagNameNavigationKey`、
  `conceptTagNameNavigation`：识别 ArrowUp/ArrowDown/Home/End，边界 clamp 不绕回，空/
  单行/未知当前行 target null；抽取 `conceptTagRowKeyInert` 复用 IME/修饰键/busy/
  renaming/confirming/colorEditing guard；F2/Delete 行为不变。
- `ConceptTagsPanel.tsx`：新增 navigateRowName：仅从 `.concept-tags__list` 读取当前已
  渲染且启用的 `button.concept-tags__name:not(:disabled)`，按 `data-tag-name` 匹配并
  focus；已识别键 handled 后 preventDefault+stopPropagation；不写 store/不 invoke/不派发
  命令/不手写 click/不更新 state；rowNameKeyDown 先导航再走原 F2/Delete 逻辑；不拦截
  Enter/Space 原生行为；行名称按钮新增 data-tag-name，title 增加导航提示
  （i18n +1 `concept.tags.name_nav_hint` 中英，共 10528），aria-keyshortcuts F2 Delete
  保留；无新 CSS（已有 focus-visible）。
- 新增 `concept-tags-arrow.test.ts`：helper 方向/边界/Home-End/空/单行/未知当前/搜索
  过滤、IME/修饰键/guards；源码仅名称按钮/无 click/store/IPC/新状态；既有搜索/颜色/
  线型/确认控件保留；i18n/CSS 无品牌开发词。**主控修复**：首跑失败 1 项——测试对 CSS
  原文扫描 `/SketchUp|Trimble|2026|2027/`，命中文件头保留的参考截图说明注释；改为先
  剥离 CSS 注释（保留合法参考注释，不放宽扫描）。**边界**：焦点列表按键时实时读 DOM，
  因此过滤/无匹配/创建删除/重命名 input 替换/disabled 行自然反映；编辑器/确认条/颜色
  编辑器/busy 打开时 helper 返回 handled:false 不抢占；行结构仅加 data-tag-name/title；
  Enter/Space 原生按钮行为；未做真实 DOM/键盘验收。

## 3. 最终验证

```text
(cd apps/desktop-ui && npm test)
  首跑合并后 FAIL 1（Tags CSS 备注品牌扫描）→ 修正；二跑 FAIL 1（Help useRef 泛型计数
  正则）→ 修正；PASS: tsc（多 tsconfig）+ Node tests 4671 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-CmJSavGV.css 707,002 B；index-DiArtMpq.js 4,358,884 B）

python3 scripts/check-i18n.py       PASS: 10528 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6556 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并后新增/更新测试：`concept-help-keys.test.ts`、`concept-tags-arrow.test.ts`；主控另
提交测试修正 `test: strip CSS comments and count generic hooks in round 38 scans`。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；键盘仅本地焦点移动，不改变
选择/不执行命令，Enter/Space 由原生 click 执行一次；Help 左右键不处理、过滤后当前项
隐藏无目标；Tags 编辑器/busy 打开时不导航、F2/Delete 保留；未做真实 DOM/键盘验收；本轮
无可见布局变化未另拍截图；本轮无 Rust 改动，未运行全量 Rust/clippy/wasm 门禁。
