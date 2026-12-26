# 第 118 轮 lane `detailpolyui`：Drawing 托盘局部视图面板多边形输入区验证记录

分支：`solidworks/r118-detailpolyui`（基于 main `1821d6f8e`，含第 117 轮全部工作）。
本 lane 只编辑前端 Drawing 局部视图面板、纯命令构造器、机械作用域 CSS、i18n 与测试/文档；
**未运行**任何 `cargo test`/`cargo build`/`cargo check`、`npm test`/`npm run build`/`npx tsc`
或截图命令。所有编译与测试验证由主控完成，状态 **NOT RUN**。

## 1. 交付内容

### 1.1 纯命令构造器（`apps/desktop-ui/src/domains/drawing/detail.ts`）

- 新增 `detailPolyCommand(text: string) -> string | null`：
  - `text` 按 `/\s+/` 切分（空格/制表符/换行/回车等空白），丢弃空串 token；
  - token 总数 < 6（不足 3 个 (x, y) 顶点）或为奇数 → 返回 `null`；
  - 每个 token 经既有 `modelNumber` 解析（与矩形同一 helper：`trim` 后 `Number(token)`，非有限
    `NaN`/`±Infinity`/非数值 → `null`）；任一 token 不可用即整体返回 `null`；
  - 通过后返回 `` `DETAILVIEW POLY ${numbers.join(' ')}` ``：数字先转 JS `number` 再按普通 JS 数字
    格式化（与圆形/矩形一致，如 `1e2` → `100`、`007` → `7`、`1.0` → `1`、`-0.0` → `0`），
    空白全部规范为单个空格；空串/全空白 → 空 token 列表 → `null`。
- 既有 `detailViewCommand` 与 `detailRectCommand` 未改一行。

### 1.2 面板（`apps/desktop-ui/src/domains/drawing/DetailPanel.tsx`）

- 现有圆形输入区与“创建局部视图”按钮、矩形 fieldset 保持在前面，行为不变。
- 在矩形 fieldset 之后新增 `<fieldset className="drawing-detail__poly">`：
  - `<legend>{t('drawing.detail_panel.poly_title')}</legend>`；
  - 新 state `const [polyText, setPolyText] = useState('');`（默认空字符串）；
  - `<label className="drawing-fields__coord">`（复用既有坐标输入样式）包
    `<span>{t('drawing.detail_panel.poly_label')}</span>` 与一个
    `type="text"` 受控输入：`value={polyText}`、
    `placeholder={t('drawing.detail_panel.poly_placeholder')}`、`spellCheck={false}`、
    `onChange={event => setPolyText(event.currentTarget.value)}`；
  - 按钮 `t('drawing.detail_panel.poly_button')`，点击调用 `applyPoly()`。
- 本地校验/派发（照 `applyRect` 模式）：
  - `applyPoly`：`await run(detailPolyCommand(polyText), t('drawing.detail_panel.poly_invalid'))`；
  - 共享 `run(command, invalid)`：先清空 `error`/`notice`；`command === null` 时
    `setError(invalid)` 并直接返回，**不调用 IPC**；
  - 非空命令经现有唯一 `invoke('cad_command', { command })` 漏斗发送；`accepted !== true` 时抛
    `new Error(command)` 由 `catch` 写入 `error`；接受时 `setNotice(command)`；
  - 不改文档状态、不乐观更新；不新增 busy/disabled 锁。
- 错误区：沿用面板单个共享 `error` state 与单个 `role="alert"` 输出行（多边形 invalid 与宿主拒绝
  共用该行）；沿用单个共享 `notice` state 显示被接受的命令行。未新增 `polyError`。
- disabled：与现有圆形/矩形按钮一致**不加 `disabled`**；由宿主对无图纸/无活动视图等返回拒绝并在
  `role="alert"` 显示。本 lane 未引入任何文档/图纸上下文读取。
- 单漏斗：`DetailPanel.tsx` 中 `invoke('cad_command'` 源码出现次数保持 **1**（圆形/矩形/多边形共用
  `run`）；无新增 IPC、storage、命令名或宿主调用。

### 1.3 i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json` 成对）

`drawing.detail_panel.*` 从 10 个键增至 15 个键（新增 5 个）：

| 键 | zh-CN | en |
|---|---|---|
| `drawing.detail_panel.poly_title` | 多边形局部视图 | Polygonal detail |
| `drawing.detail_panel.poly_label` | 多边形边界（模型坐标） | Polygon boundary (model coordinates) |
| `drawing.detail_panel.poly_placeholder` | x1 y1 x2 y2 …（每对为模型坐标顶点） | x1 y1 x2 y2 … (pairs of model coordinates) |
| `drawing.detail_panel.poly_button` | 创建多边形局部视图 | Create polygonal detail |
| `drawing.detail_panel.poly_invalid` | 多边形边界无效：需要至少 3 个顶点（偶数个有限数值），按 x1 y1 x2 y2 … 顺序输入。 | The polygon boundary is invalid: at least three vertices (an even list of finite numbers) are required, as x1 y1 x2 y2 … |

同步更新 `drawing.detail_panel.hint`（两目录）在矩形之后补多边形边界与 `DETAILVIEW POLY x1 y1 x2 y2 …`：

- zh：`在模型坐标中输入圆形边界（圆心与半径）、矩形边界（X1、Y1、X2、Y2）或多边形边界（x1 y1 x2 y2 …，至少 3 个顶点），应用后把顶部视图的几何裁剪放大；命令行也支持 DETAILVIEW RECT x1 y1 x2 y2 的矩形边界与 DETAILVIEW POLY x1 y1 x2 y2 … 的多边形边界。`
- en：`Enter a circular boundary (center and radius), a rectangular boundary (X1, Y1, X2, Y2), or a polygonal boundary (x1 y1 x2 y2 …, at least three vertices) in model coordinates; Apply clips and enlarges the top-view geometry. The command line also accepts DETAILVIEW RECT x1 y1 x2 y2 for a rectangular boundary and DETAILVIEW POLY x1 y1 x2 y2 … for a polygonal boundary.`

未新增其它命名空间键；两目录键集保持相同（本地 python `json.load` 解析确认 10988 键且集合相等；
正式校验由主控运行 `check-i18n.py`）。

### 1.4 CSS（`apps/desktop-ui/src/style.css`）

在 `.drawing-detail__rect > legend` 规则后新增 2 条机械作用域规则（机械作用域、照矩形规则复用）：

- `:root[data-domain="mechanical"] .drawing-detail__poly`：flex 列、`gap: 4px`、`min-width: 0`、
  顶部 8px 外边距与 6px 上内边距、`border-top` 分隔矩形区与多边形区；
- `:root[data-domain="mechanical"] .drawing-detail__poly > legend`：10.5px 弱化标题色。

未改动现有 `.drawing-detail` 包装类或圆/矩形区样式。

## 2. 测试（已写，**NOT RUN**）

新增 `apps/desktop-ui/test/detail-poly-panel.test.ts`（218 行，纯 JS 断言 + 源码文本断言，无 DOM）：

1. `detailPolyCommand` 输出精确命令：三顶点、五顶点、四顶点、负数/小数；
2. 空白/制表符/换行/CRLF 折叠为单空格；指数与数字规范化（`1e2`→`100`、`007`→`7`、`1.0`→`1`、
   `+2`→`2`、`3.50`→`3.5`、`-0.0`→`0`）；
3. 拒绝空串/全空白/`\n\t`、奇数 token（5、7）、<6 token（1/2/3/4）、非数（`x` 在各位置）、
   `NaN`/`Infinity`/`-Infinity`；
4. 圆形 `detailViewCommand` 与矩形 `detailRectCommand` 精确回归；
5. 面板源码：`polyText` 默认空、`<fieldset className="drawing-detail__poly">`、
   `poly_title` legend、`poly_label` span、`type="text"`、受控 `value={polyText}`、
   `placeholder={t('…poly_placeholder')}`、`onChange` 写入 `polyText`、5 个 poly 键全部被静态
   `t(...)` 读取、3 个按钮、`applyPoly` 绑定、`detailPolyCommand(polyText)`、`role="alert"`、
   单个 error/notice state、多边形 fieldset 与按钮位于矩形区之后；
6. 本地校验先于派发：`invoke('cad_command'` 仅 1 处、`run` 内 `command === null` 分支先于 invoke、
   `setError(invalid)` 本地报错、`setNotice(command)` 仅在接受后、`applyPoly` 块含
   `poly_invalid` 且不调用 `setPolyText`（无乐观状态）、面板无 `disabled=`；
7. 无新 IPC/storage/硬编码 CJK：`invoke(` 共 1 次、无 `fetch(`/`localStorage`/`sessionStorage`、
   `DetailPanel.tsx` 无 CJK、继续从 `../../host/invoke.ts` 与 `./detail.ts` 导入（三 helper 导入）；
8. i18n 两目录键集相同、5 个 poly 键与 hint 的精确文案断言（含 `DETAILVIEW POLY x1 y1 x2 y2 …` 与
   保留 `DETAILVIEW RECT x1 y1 x2 y2`、圆形/矩形/多边形措辞）；
9. CSS 两条机械作用域规则存在；
10. `DetailPanel.tsx`（138 行）/`detail.ts`（55 行）/新测试（218 行）均 ≤1000 行。

### 2.1 既有测试同步（grep 后按新事实更新）

- `grep -rn "drawing.detail_panel" apps/desktop-ui`：只有 `DetailPanel.tsx`、两个 detail 面板测试、
  `drawing-domain.test.ts` 的托盘行 `['drawing.detail_panel', 'drawingDetail']`、以及
  `test/fixtures/mechanical-2024.json` 的托盘 id；无对 hint 或键总数的既有快照。
- `grep -rn "detailViewCommand\|detailRectCommand\|DetailPanel\|DrawingDetailBody" apps/desktop-ui/test`：
  只有 `drawing-domain.test.ts`（圆形 `detailViewCommand` 纯断言，未改）、`detail-rect-panel.test.ts`。
- `detail-rect-panel.test.ts` 两处精确断言因新增多边形区/导入而同步（旧→新）：
  - 按钮源码计数 `<button`：`2`（'circle and rectangle buttons'）→ `3`
    （'circle, rectangle and polygon buttons'）；
  - 导入行断言：`import { detailRectCommand, detailViewCommand } from './detail.ts';`
    → `import { detailPolyCommand, detailRectCommand, detailViewCommand } from './detail.ts';`。
  - 其它矩形断言（4 个 state/输入、rect 键、`applyRect` 块、`invoke('cad_command'` = 1、
    error/notice 各 1、无 disabled、CSS 两条、hint 含 RECT 与圆形/矩形措辞）均未改且仍成立。
- 源码计数变化记录：`DetailPanel.tsx` 按钮 2 → 3，`<input` 源码 5 → 6（渲染输入 3 圆 + 4 矩 + 1 多边
  形 = 8），`invoke('cad_command'` 1 → 1，error/notice state 各 1 → 1，
  `drawing.detail_panel.*` i18n 键 10 → 15，`detail.ts` 行数 38 → 55。
- 未放宽任何既有断言；未跑任何测试。

## 3. 主控验证命令（**全部 NOT RUN**）

```text
(cd apps/desktop-ui && node --test test/detail-poly-panel.test.ts)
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

- 无 Rust 改动：`DETAILVIEW POLY x1 y1 x2 y2 …` 语法/校验/写出由同轮 lane `detailpoly` 实现
  （≥3 顶点、偶数个有限数值）；本 lane 只提供前端入口，前端语法校验与后端契约一致
  （空白切分、有限数、偶数且 ≥6 token）。
- 数字格式化复用 JS `number` 模板/`join`（与圆形/矩形一致）：极大/极小值会输出科学计数法
  （如 `1e+21`），Rust `f64::from_str` 可解析，属于既有同款行为，未另做格式归一化。
- 前端不检查多边形退化/自交/共线（只校验 token 是否为偶数个有限数值并输出规范化命令串）；退化或
  自交边界由宿主按 `drawing.detail_*` 拒绝，在 `role="alert"` 原文显示。
- 多边形输入为 `type="text"`（非 `number`，因为是多值列表），用户可键入任意文本；本地校验失败时
  只显示 `poly_invalid`，不发命令。
- 多边形按钮无 disabled 门（与现有圆形/矩形按钮完全一致）；无文档/无活动图纸时仍由宿主拒绝并显示。
- i18n `hint` 文案有更新；若有未 grep 到的外部快照断言旧 hint，需同步（grep 未发现）。
- 本 lane 未运行任何构建/测试/截图；所有结论为源码与测试文本层证据，状态 NOT RUN。
