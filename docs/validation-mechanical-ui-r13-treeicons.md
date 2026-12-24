# 机械设计域 UI 复刻第 13 轮：设计树真实行图标色彩分级（2026-12-25）

本轮把第 12 轮仅用于 feature 行的图标色彩分级扩展到全部真实设计树行类型：
component、mate、sketch、feature、weldment、cutlist、body。只改变对应行
`<Icon>` 的 class/颜色，不重画图标，不新增命令/IPC/存储/i18n，不改行交互、
选择、右键菜单、回滚条或筛选。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/tree-row-tone.ts` | 新增纯 helper：`treeRowTone(row)`、`treeRowToneClass(row)`、`TREE_ROW_ICON_CLASS`；feature 行委托既有 `treeFeatureTone`，无 DOM/IPC/存储/React |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTree.tsx` | component/mate/sketch/weldment/cutlist/body 行 `<Icon>` 加 `className={treeRowToneClass(row)}`，保留原 name 与 `size={13}`；feature 行保留既有 `treeFeatureToneClass(row.token)`；文件夹/根/工具条/按钮图标保持原样 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-manager.css` | 机械域作用域下新增 `--mech-tree-row-*` 变量与 `.sw-tree__row-icon--<tone>` 颜色规则；既有 feature tone 规则保留 |
| `apps/desktop-ui/test/mechanical-tree-row-tone.test.ts` | 新增契约测试：真实 kind 映射、feature 旧映射、未知/伪造 kind neutral、class 语法、组件逐行 Icon class、其它行/交互保持、CSS 作用域/颜色/品牌词/行数上限 |
| `apps/desktop-ui/test/mechanical-tree-feature-tone.test.ts` | 更新旧“仅 feature 图标带 class”断言为新契约：feature class 保留，文件夹/工具条图标仍无 tone；rollback/filter/selection/contextmenu 断言未放宽 |

## 2. 行类型 → tone → 颜色

| 行 kind | tone | 颜色（浅色机械主题） |
|---|---|---|
| `component` | `component` | 青蓝 `#0d5f8a` |
| `mate` | `mate` | 紫红 `#7a2e7a` |
| `sketch` | `sketch` | 蓝 `#0b4f9e` |
| `weldment` | `weldment` | 橙棕 `#8a4b0f` |
| `cutlist` | `cutlist` | 青灰 `#3f4a55` |
| `body` | `body` | 深琥珀 `#6f5300` |
| `feature` | 既有 feature tone | `add` `#0f6238`、`remove` `#a2350f`、`modify` `#6a3fa0`、`pattern` `#0b606c`、`sketch` `#0b4f9e`、`reference` `#4f5a68`、`neutral` 继承 |
| 其它未知 kind | `neutral` | `color: inherit`（当前行墨色） |

`treeRowTone(row)` 对已知非 feature kind 按 kind 决定 tone（不按 token 猜），
feature 行委托既有 `treeFeatureTone(row.token)`，未知 kind 返回 `neutral`。
`treeRowToneClass(row)` 对 feature 行仍返回
`sw-tree__feature-icon sw-tree__feature-icon--<tone>`；其它真实行返回
`sw-tree__row-icon sw-tree__row-icon--<tone>`；未知 kind 返回
`sw-tree__row-icon sw-tree__row-icon--neutral`。原始 kind/token 文本不进入 class。

颜色选择依据：机械域使用浅色 chrome（行底 `#f7f9fb`、选中 `#b7cede`、行悬停
`#e6ecf4`），上述深色调在选中浅蓝底上按亮度估算仍有可读对比；抑制行沿用既有
`opacity: 0.55` 整体变淡，色相仍可区分；`rolled_back` 行无色底变化，沿用当前行
墨色与 tone 颜色。未做真实屏幕/像素测量。

## 3. 行为边界

- 只有 component/mate/sketch/feature/weldment/cutlist/body 七个真实行组的
  `<Icon>` 带 tone class；根节点、文件夹、筛选/刷新工具条与按钮图标不加 tone。
- cutlist 行保持原有非交互标记，不新增选择、`data-row-key` 或命令。
- 不新增 IPC 命令、存储、i18n 键或 Rust 改动。

## 4. 主控最小测试命令

```bash
(cd apps/desktop-ui && node --test \
  test/mechanical-tree-row-tone.test.ts \
  test/mechanical-tree-feature-tone.test.ts \
  test/mechanical-tree-structure.test.ts \
  test/mechanical-tree-filter.test.ts \
  test/mechanical-tree-selection.test.ts \
  test/mechanical-rollback-bar.test.ts \
  test/mechanical-manager-chrome.test.ts)

# 或前端全量（tsc --noEmit + node --test）：
(cd apps/desktop-ui && npm test)

# 文件行数门禁（本轮涉及代码文件均 ≤1000 行）：
python3 scripts/check-file-size.py
```

## 5. 本轮验证状态

- 测试：**NOT RUN**（按本轮实施约束，未运行任何测试/构建命令）。
- 构建：**NOT RUN**。
- 截图/真实宿主外观：**NOT RUN**（未使用系统截图工具，未运行实际宿主）。
- 已做静态自查：`git diff`、文件行数统计、CSS 选择器作用域与品牌词扫描（人工）。

## 6. 未验证点

1. 颜色在真实深/浅主题、实际 WebKit 像素下的观感与选中/抑制/回滚状态对比未实测。
2. 未运行 `npm test`/`tsc`/Vite 构建；类型检查与 Node 测试结果 **NOT VERIFIED**。
3. 颜色为设计时按亮度估算，未做像素/对比度测量。
4. 前端当前不渲染未知 kind 行；helper 对未知 kind 返回 neutral，未新增未知 kind
   的 UI 路径。
5. 未验证其它宿主载体（Windows/macOS/Android/Web）的视觉呈现（本轮无 Rust/宿主改动）。
