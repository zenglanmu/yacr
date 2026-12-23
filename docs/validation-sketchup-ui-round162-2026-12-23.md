# 概念域 SketchUp 风格 UI 第四十二轮（2026-12-23）

本轮 1 个 worktree lane：Components 面板行方向键/Home/End 焦点导航（纯本地焦点/无障碍
增强，不改插入/替换/选择/命令/数据）。主控合并、运行前端测试/构建/门禁；本轮无可见
布局变化（仅 hint 文案），未另拍整窗截图。

**证据边界**：运行了 `npm test`（tsc 多 tsconfig + Node 契约）、`npm run build`、i18n /
file-size / file-naming 门禁、`cargo build -p app-linux --bin yacr --features
tauri/custom-protocol --locked`。没有参考截图逐像素 diff、真实 OS 鼠标/键盘/拖拽、DPI
缩放或其它平台运行时验收；Windows/macOS/Android/Web **NOT VERIFIED**；无真实 WebView
重启；本轮无 Rust/CSS 改动，未运行 Rust 定向测试；未做真实 DOM/键盘运行探针。

## 1. Components 行焦点导航（components-arrows）

- `components.ts`（278 行）新增 `COMPONENT_ROW_NAVIGATION_KEYS`、
  `isComponentRowNavigationKey`、`ComponentRowKeyModifiers`、`ComponentRowNavigation`、
  `componentsRowNavigation(rows,current,key,composing,modifiers)`：ArrowUp/Down 单步、
  Home/End 首末、边界 clamp 不绕回、空/单行/未知当前安全、IME/任一修饰键
  handled:false、Enter/Space 不处理；原命令/过滤/gate 语义未改。
- 新增 `components-row-focus.ts`（54 行）：`componentRowFocusByKey(rows,current,key,
  composing,modifiers)`，按 `tabIndex===0` 且 data-component-row 为整数的行过滤
  （disabled/无 tabIndex 行不参与、也不离开列表）；只对存在的目标 focus()，不 click、
  不激活。
- `ComponentsPanel.tsx`（386 行）：行 `<li className="concept-components__row">` 增
  `data-component-row={index}`（tabIndex={insertDisabled ? undefined : 0} 原语义不变）；
  新增 `navigateRow`：target===currentTarget + defaultPrevented 限定；从
  `.concept-components__list` 实时读取当前渲染行；调用 focus glue；handled 后
  preventDefault+stopPropagation；IME(keyCode229/isComposing)与修饰键交 helper 判定；
  不触碰命令/状态。行 onKeyDown 顺序：target 限定→导航→原 Enter/Space 插入（repeat
  忽略、原 preventDefault+单次 insert 不变）；导航不拦截 Enter/Space；行内 Insert/Replace
  等按钮按键不进入行导航。现有 hint 追加 `concept.components.row_nav_hint`（中英各 +1，
  共 10532）；无新 CSS（已有 `.concept-components__row:focus-visible` outline）。
- 新增 351 行 `concept-components-arrows.test.ts`：keys/方向/Home-End/clamp/空/单行/
  未知当前/搜索过滤后/disabled 跳过/IME+四修饰键/Enter-Space 非导航；focus glue 假行
  只 focus 不 click；源码接线/target 限定/行内按钮不参与/导航先于 Enter-Space 且插入
  一次/仅行有 onKeyDown/无新 state-ref-IPC-命令-存储；现有插入/替换/双击/搜索/创建/
  唯一/炸开/aria/disabled 不回归；CSS/i18n 无品牌开发词。**边界**：行结构未变（仅加
  data 属性+hint），disabled/不可插入行无 tabIndex 不参与；搜索过滤后的 DOM 只含可见
  行；Enter/Space 原逻辑保留；未做真实 DOM/键盘/截图验收。

## 2. 最终验证

```text
(cd apps/desktop-ui && npm test)
  PASS: tsc（多 tsconfig）+ Node tests 4703 passed / 0 failed

(cd apps/desktop-ui && npm run build)
  PASS: vite build（dist/assets/index-BTqGsYug.css 707,097 B；index-BnHv4-q-.js 4,367,239 B）

python3 scripts/check-i18n.py       PASS: 10532 keys（2 catalogs，键/占位符一致）
python3 scripts/check-file-size.py  PASS: 6565 code files, limit 1000 lines
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  EXIT 0
```

合并无失败/无测试修复（lane 合并后首次全量 `npm test` 即 4703/0）。新增/更新测试：
`concept-components-arrows.test.ts`。

**NOT VERIFIED / 未实现边界**：无参考截图逐像素 diff；无真实 OS 鼠标/键盘/拖拽、
DPI/缩放或其它平台运行时验收；无真实 WebView 重启验收；键盘仅本地焦点移动，不改变
选择/不执行插入/替换命令，Enter/Space 原插入一次；disabled/不可插入行无 tabIndex 不
参与；未做真实 DOM/键盘验收；本轮无可见布局变化未另拍截图；本轮无 Rust 改动，未运行
全量 Rust/clippy/wasm 门禁。
