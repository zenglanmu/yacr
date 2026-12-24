# 机械设计域 UI 复刻第 12 轮：设计树特征图标色彩分级（2026-12-25）

本轮只给机械 FeatureManager 设计树的**真实特征行图标**增加颜色语义：不重画图标，
不新增命令/IPC/数据，不改点击、双击、右键菜单、回滚条、筛选与选择逻辑。其它行
（组件、配合、草图、焊件、切割清单、实体）的图标保持原样。

## 1. 改动文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/tree-feature-tone.ts` | 新增纯 helper：`treeFeatureTone(token)`、`treeFeatureToneClass(token)`、`TREE_FEATURE_ICON_CLASS`；无 DOM/IPC/存储/React |
| `apps/desktop-ui/src/domains/mechanical/MechanicalTree.tsx` | 仅 feature 行 `<Icon .../>` 加 `className={treeFeatureToneClass(row.token)}`，保留 `size={13}`；交互逻辑不变 |
| `apps/desktop-ui/src/domains/mechanical/mechanical-manager.css` | 机械域作用域下定义各 tone 颜色变量与 `sw-tree__feature-icon--<tone>` 规则；neutral 继承当前行墨色 |
| `apps/desktop-ui/test/mechanical-tree-feature-tone.test.ts` | 新增契约测试：全部真实 token 映射、未知 token/不伪造、class 语法、组件仅 feature 图标带 tone、其它行/交互保持、CSS 作用域/无品牌/文件行数上限 |

既有 tree 测试中**没有**对 feature 行 Icon 行的精确字符串断言，因此无需改写；其它
tree 断言的原文（rollback/filter/selection/contextmenu）保持未放宽。

## 2. Token → tone 映射

| tone | 真实 token | 颜色（浅色机械主题） |
|---|---|---|
| `add` | `extrude`、`revolve`、`loft`、`sweep`、`boolean_union` | 绿 `#0f6238` |
| `remove` | `boolean_subtract`、`boolean_intersect`、`hole` | 橙红 `#a2350f` |
| `modify` | `fillet`、`shell` | 紫 `#6a3fa0` |
| `pattern` | `pattern` | 青 `#0b606c` |
| `sketch` | `sketch`（聚合草图行的真实 token；当前组件仅 feature 行使用 tone class） | 蓝 `#0b4f9e` |
| `neutral` | 其它任何 token | `color: inherit`（当前行墨色） |
| `reference` | 当前没有真实 feature token 使用；仅保留 tone 词汇/灰色变量 `#4f5a68` | 灰 `#4f5a68` |

未知 token（如 `cut`、`boss`、`plane`、`reference`、`structural_member` 等）一律
`neutral`，不凭 token 伪造操作。

颜色选择依据：机械域使用浅色 chrome（行底 `#f7f9fb`、选中 `#b7cede`、行悬停
`#e6ecf4`），上述深色调在选中浅蓝底上仍有约 4:1 以上的对比；抑制行沿用既有
`opacity: 0.55` 整体变淡，色彩色相仍可区分；`rolled_back` 行无色底变化，沿用当前
行墨色与 tone 颜色。上述对比为设计时按亮度估算，**未做真实屏幕/像素测量**。

## 3. 主控最小测试命令

```bash
(cd apps/desktop-ui && node --test \
  test/mechanical-tree-feature-tone.test.ts \
  test/mechanical-tree-structure.test.ts \
  test/mechanical-tree-filter.test.ts \
  test/mechanical-tree-selection.test.ts \
  test/mechanical-rollback-bar.test.ts \
  test/mechanical-manager-chrome.test.ts)

# 或前端全量（tsc --noEmit + node --test）：
(cd apps/desktop-ui && npm test)

# 文件行数门禁（本轮涉及文件均 ≤1000 行）：
python3 scripts/check-file-size.py
```

## 4. 本轮验证状态

- 测试：**NOT RUN**（按本轮实施约束，未运行任何测试/构建命令）。
- 构建：**NOT RUN**。
- 截图/真实宿主外观：**NOT RUN**（未使用系统截图工具，未运行实际宿主）。
- 已做静态自查：`git diff`、文件行数统计、CSS 选择器作用域与品牌词扫描（人工）。

## 5. 未验证点

1. 颜色在真实深/浅主题、实际 WebKit 像素下的观感与选中/抑制/回滚状态对比未实测。
2. 组件只给真实 feature 行加 tone class；`sketch` tone 虽已在 helper/CSS 中定义，
   草图行仍保持原图标与颜色（按本轮范围不动其它行）。
3. `reference` tone 当前无真实 token 使用，仅为词汇/样式预留。
4. 未运行 `npm test`/`tsc`/Vite 构建；类型检查与 Node 测试结果 **NOT VERIFIED**。
5. 未验证其它宿主载体（Windows/macOS/Android/Web）的视觉呈现（本轮无 Rust/宿主改动）。
