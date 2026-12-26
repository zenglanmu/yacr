# 第 117 轮 lane `detailrectui`：Drawing 托盘局部视图面板矩形输入区验证记录

分支：`solidworks/r117-detailrectui`（基于 main `e7845407c`，含第 116 轮全部工作）。
本 lane 只编辑前端 Drawing 局部视图面板、纯命令构造器、机械作用域 CSS、i18n 与测试/文档；
**未运行**任何 `cargo test`/`cargo build`/`cargo check`、`npm test`/`npm run build`/`npx tsc`
或截图命令。所有编译与测试验证由主控完成，状态 **NOT RUN**。

## 1. 交付内容

### 1.1 纯命令构造器（`apps/desktop-ui/src/domains/drawing/detail.ts`）

- 新增 `detailRectCommand(x1, y1, x2, y2) -> string | null`：
  - 每个参数可为 `string` 或 `number`；
  - `number`：必须 `Number.isFinite`，否则返回 `null`；
  - `string`：先 `trim()`；空串（含全空白）返回 `null`；再 `Number(trimmed)`，非有限（`NaN`/`±Infinity`）
    返回 `null`；
  - 要求严格 `x1 < x2` 且 `y1 < y2`（等于、反向、退化均返回 `null`）；
  - 通过后返回 `` `DETAILVIEW RECT ${x1} ${y1} ${x2} ${y2}` ``（模板字符串直接插值 JS `number`，
    与既有圆形 `DETAILVIEW cx cy r` 的数字格式化方式一致，未引入新格式化 helper/科学计数法改写）。
- 既有圆形 `detailViewCommand` 未改一行；其校验/输出与第 116 轮完全相同。

### 1.2 面板（`apps/desktop-ui/src/domains/drawing/DetailPanel.tsx`）

- 现有圆形输入区（`CX`/`CY`/`R`，默认 `75`/`40`/`18`）与“创建局部视图”按钮保持在前面，行为不变。
- 在圆形按钮之后新增 `<fieldset className="drawing-detail__rect">`：
  - `<legend>{t('drawing.detail_panel.rect_title')}</legend>`；
  - 四个空字符串默认值的独立 state：`rectX1`/`rectY1`/`rectX2`/`rectY2`；
  - 四个 `<label className="drawing-fields__coord">` 各包一个 `<span>{t('drawing.detail_panel.rect_x1')}</span>` …
    `rect_y2` 与一个 `type="number" step="any"` 输入（`value` + `onChange` 直接写入对应 state）；
  - 矩形按钮 `t('drawing.detail_panel.rect_button')`，点击调用 `applyRect()`。
- 本地校验/派发：
  - `applyRect` 调用 `detailRectCommand(rectX1, rectY1, rectX2, rectY2)` 并把结果与翻译后的
    `t('drawing.detail_panel.rect_invalid')` 交给面板共享的 `run(command, invalid)`；
  - `run` 先清空 `error`/`notice`；`command === null` 时 `setError(invalid)` 并直接返回，
    **不调用 IPC**；
  - 非空命令经现有唯一 `invoke('cad_command', { command })` 漏斗发送；
    `accepted !== true` 时抛 `new Error(command)`，由 `catch` 写入 `error`；接受时 `setNotice(command)`；
  - 不改文档状态、不乐观更新；重复点击沿用既有模式（不新增 busy/disabled 锁）。
- 错误区：沿用面板单个共享 `error` state 与单个 `role="alert"` 输出行（矩形 invalid 与宿主拒绝
  共用该行）；沿用单个共享 `notice` state 显示被接受的命令行。未新增 `rectError`。
- disabled：读完现有组件后确认**圆形按钮本身没有任何 disabled 条件**（组件不读取文档/活动图纸
  store，也没有 props）；矩形按钮照现有结构同样不加 `disabled`，由宿主对无图纸/无视图等返回拒绝
  并在 `role="alert"` 显示。本 lane 未引入任何文档/图纸上下文读取。
- 单漏斗：`DetailPanel.tsx` 中 `invoke('cad_command'` 源码出现次数保持 **1**（圆形/矩形共用 `run`）；
  无新增 IPC、storage、命令名或宿主调用。

### 1.3 i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json` 成对）

`drawing.detail_panel.*` 从 3 个键增至 10 个键（新增 7 个）：

| 键 | zh-CN | en |
|---|---|---|
| `drawing.detail_panel.rect_title` | 矩形局部视图 | Rectangular detail |
| `drawing.detail_panel.rect_x1` | X1（模型） | X1 (model) |
| `drawing.detail_panel.rect_y1` | Y1（模型） | Y1 (model) |
| `drawing.detail_panel.rect_x2` | X2（模型） | X2 (model) |
| `drawing.detail_panel.rect_y2` | Y2（模型） | Y2 (model) |
| `drawing.detail_panel.rect_button` | 创建矩形局部视图 | Create rectangular detail |
| `drawing.detail_panel.rect_invalid` | 矩形边界无效：需要四个有限数值，且 X1 < X2、Y1 < Y2。 | The rectangle is invalid: four finite numbers with X1 < X2 and Y1 < Y2 are required. |

同步更新 `drawing.detail_panel.hint`（两目录）说明面板也接受矩形边界（X1/Y1/X2/Y2），并保留
`DETAILVIEW RECT x1 y1 x2 y2` 命令行字样：

- zh：`在模型坐标中输入圆形边界（圆心与半径）或矩形边界（X1、Y1、X2、Y2），应用后把顶部视图的几何裁剪放大；命令行也支持 DETAILVIEW RECT x1 y1 x2 y2 的矩形边界。`
- en：`Enter a circular boundary (center and radius) or a rectangular boundary (X1, Y1, X2, Y2) in model coordinates; Apply clips and enlarges the top-view geometry. The command line also accepts DETAILVIEW RECT x1 y1 x2 y2 for a rectangular boundary.`

未新增 `hole.*`/`drawing.sheet.*`/`drawing.item.*` 键；两目录键集保持相同（本地 python 解析确认
10981 键且相等；正式校验由主控运行 `check-i18n.py`）。

### 1.4 CSS（`apps/desktop-ui/src/style.css`）

在 `.drawing-fields__coord input` 规则后新增 2 条机械作用域规则（复用既有 `.drawing-fields__coords`/
`.drawing-fields__coord` 输入行与 `.assembly-mates__apply-button` 按钮样式）：

- `:root[data-domain="mechanical"] .drawing-detail__rect`：flex 列、`gap: 4px`、`min-width: 0`、
  顶部 8px 外边距与 6px 上内边距、`border-top` 分隔圆形区与矩形区；
- `:root[data-domain="mechanical"] .drawing-detail__rect > legend`：10.5px 弱化标题色。

未改动现有 `.drawing-detail` 包装类或圆形区样式。

## 2. 测试（已写，**NOT RUN**）

新增 `apps/desktop-ui/test/detail-rect-panel.test.ts`（221 行，纯 JS 断言 + 源码文本断言，无 DOM）：

1. `detailRectCommand` 输出精确矩形命令：整数/字符串、带空格、负数/小数、指数输入（`1e2` → `100`）；
2. 拒绝空串/全空白/非数/`NaN`/`±Infinity`、`x1==x2`、`x1>x2`、`y1==y2`、`y1>y2`、四个相同边界；
3. 圆形 `detailViewCommand` 精确回归（`DETAILVIEW 75 40 18`、`r<=0` → null）；
4. 面板源码：四个 `useState('')`、fieldset/legend、四个静态 `t('drawing.detail_panel.rect_x1'…)`
   标签、rect 键全部被静态 `t(...)` 读取、2 个按钮、`apply`/`applyRect` 各自绑定、
   `detailRectCommand(rectX1, rectY1, rectX2, rectY2)`、`role="alert"`、单个 error/notice state、
   矩形区位于圆形按钮之后；
5. 本地校验先于派发：`invoke('cad_command'` 仅 1 处、`run` 内 `command === null` 分支先于 invoke、
   `setError(invalid)` 本地报错、`setNotice(command)` 仅在接受后、`applyRect` 块不调用 `setRect*`
   （无乐观状态）、面板无 `disabled=`（与圆形按钮一致）；
6. 无新 IPC/storage/硬编码 CJK：`invoke(` 共 1 次、无 `fetch(`/`localStorage`/`sessionStorage`、
   `DetailPanel.tsx` 无 CJK、继续从 `../../host/invoke.ts` 与 `./detail.ts` 导入；
7. i18n 两目录键集相同、7 个矩形键与 hint 的精确文案断言（含命令行 `DETAILVIEW RECT x1 y1 x2 y2`）；
8. CSS 两条机械作用域规则存在；
9. `DetailPanel.tsx`（117 行）/`detail.ts`（38 行）/新测试（221 行）均 ≤1000 行。

### 2.1 既有测试同步（grep 结果：无既有 detail 面板测试）

- `grep -rn "drawing.detail_panel\|DrawingDetailBody\|DetailPanel\|drawing-detail" apps/desktop-ui/test`
  结果只有：`drawing-domain.test.ts` 中托盘的 `['drawing.detail_panel', 'drawingDetail']` 行与
  `detailViewCommand` 纯函数断言（均不改，继续通过；新增 `detailRectCommand` 测试放在新文件）；
  `ui-copy-clean-batch*`/`mechanical-copy-clean.test.ts`/`i18n.test.ts` 不包含 detail 面板断言；
  未发现对 detail 面板输入数/按钮数/invoke 字面量计数的既有精确断言。
- 因此本 lane 对既有断言**零改动**，不存在旧→新断言放宽。相关源码计数变化记录：
  `DetailPanel.tsx` 按钮源码出现 1 → 2，`invoke('cad_command'` 出现 1 → 1（共用 `run`），
  `<input` 源码出现 1（圆形 map 模板）→ 5（模板 + 4 个显式矩形输入；渲染输入 3 圆 + 4 矩 = 7），
  error/notice state 各 1 → 1，`drawing.detail_panel.*` i18n 键 3 → 10。
- 既有 `drawing-domain.test.ts` 的圆形 `detailViewCommand` 断言未改、未放宽；未跑任何测试。

## 3. 主控验证命令（**全部 NOT RUN**）

```text
(cd apps/desktop-ui && node --test test/detail-rect-panel.test.ts)
(cd apps/desktop-ui && node --test test/drawing-domain.test.ts)
(cd apps/desktop-ui && npm test)
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
```

## 4. 风险点

- 无 Rust 改动：`DETAILVIEW RECT x1 y1 x2 y2` 语法/校验/写出沿用第 116 轮
  （`drawing.detail_rect`/`drawing.detail_argument`/`drawing.detail_empty` 等）；本 lane 只提供前端入口。
- 数字格式化完全复用 JS `number` 模板插值（与圆形一致）：极大/极小值会输出科学计数法
  （如 `1e+21`），Rust `f64::from_str` 可解析，但属于既有圆形同款行为，未另做格式归一化。
- 面板沿用共享 error/notice 状态与既有 `new Error(command)` 拒绝显示模式（宿主接受字面量）；
  未改圆形 UI 的既有错误显示语义。
- 矩形按钮无 disabled 门（与现有圆形按钮完全一致）；无文档/无活动图纸时仍由宿主拒绝并显示。
- i18n `hint` 文案有更新；若有未 grep 到的外部快照断言旧英文/中文 hint，需同步。
- 本 lane 未运行任何构建/测试/截图；所有结论为源码与测试文本层证据，状态 NOT RUN。
