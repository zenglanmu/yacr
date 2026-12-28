# 机械设计域 UI / 能力复刻第 239 轮 lane `viewpaletterotate` 验证记录（2026-12-28）

本轮把 r238 导入的 `DRAWVIEW ... ROTATE <deg>` 暴露到 Drawing 的 **View Palette** 托盘：
helper 增加可选第三参数，面板新增“旋转角度（度，可选）”输入框与本地错误提示，i18n 新增 2 键。
无 Rust 改动、无命令 ID / schema / `.ymodel` minor / 插件 / 依赖变更。

## 1. 变更摘要

| 域 | 文件 | 内容 |
|---|---|---|
| 前端模型 | `apps/desktop-ui/src/domains/drawing/view-palette.ts`（89 → 107 行） | `viewPaletteCommand(direction, scaleText = '', rotateText = '')`：scale 规则不变（空 → 无 `SCALE`；否则有限且 `(0,1000]`，`Number` 规范化 `String`，不满足返回 `null`）；rotation trim 后为空不附加，否则 `Number` 必须有限（任意有限，含 0/负数；`1e999`/NaN/Infinity 拒绝返回 `null`），在 SCALE 后追加 ` ROTATE <String(rotate)>`；方向为空仍 `null`；未知方向（含 `STANDARD`）照常按 `DRAWVIEW ${normalized}` 组合，由 host 拒绝。 |
| 前端面板 | `apps/desktop-ui/src/domains/drawing/ViewPalette.tsx`（174 → 208 行） | 新增 state `rotateText=''`/`rotateError=''`；scale 输入后新增同样结构（`__scale` label + `__scale-input` 输入，`aria-invalid={rotateError !== ''}`，`onChange` 清本字段错误）；`insert()` 独立校验 `scaleOk`（trim 空或有限且 `(0,1000]`）与 `rotateOk`（trim 空或有限）→ 各自设置 `drawing.view_palette.scale_invalid` / `drawing.view_palette.rotation_invalid`，任一非法 `return`（不派发；两者都非法时两条错误同时显示）；合法后调 `viewPaletteCommand(direction, scaleText, rotateText)`，仍保留 `command === null` 兜底；`STANDARD` + 非空旋转不在前端拦截，派发后 host 的 `drawing.view_rotate` 拒绝文字落在既有 `error` 区（`run` 的拒绝显示逻辑未改）。 |
| 前端样式 | `apps/desktop-ui/src/domains/drawing/drawing-view-palette.css`（151 → 156 行） | 新增作用域规则 `.drawing-view-palette .drawing-view-palette__section .drawing-view-palette__rotation-error { margin: 0; color: var(--danger); }`；既有 scale 规则不变。 |
| i18n | `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 各新增 2 键 `drawing.view_palette.rotation_label`（zh `旋转角度（度，可选）` / en `Rotation angle (deg, optional)`）与 `drawing.view_palette.rotation_invalid`（zh `旋转角度必须是有限数字。` / en `Rotation angle must be a finite number.`）；总数 11095 → **11097**；其余计数（`draw.kind`、`ui-copy-clean-batch*`）不变。 |
| 测试 | `apps/desktop-ui/test/view-palette.test.ts`（153 → 196 行）、`apps/desktop-ui/test/drawing-view-palette.test.ts`（257 → 334 行）、`apps/desktop-ui/test/{pending-copy,detail-ellipse-panel,detail-scale,revision-table-export,table-list-exports}.test.ts` | 见 §4；旧输出、旧错误逐字断言保留，按新事实更新总数与源扫描断言。 |
| 文档 | `AGENTS.md`、本文件 | View Palette 句补旋转角度输入、命令组合、`STANDARD` 旋转由 host 拒绝、r238 语义引用。 |

## 2. 规则矩阵

### helper `viewPaletteCommand(direction, scaleText, rotateText)`

| 输入 `(direction, scale, rotate)` | 输出 |
|---|---|
| `('FRONT', '', '90')` | `DRAWVIEW FRONT ROTATE 90` |
| `('FRONT', '2', '30')` | `DRAWVIEW FRONT SCALE 2 ROTATE 30`（SCALE 先、ROTATE 后） |
| `('ISO', '', '-30')` | `DRAWVIEW ISO ROTATE -30` |
| `('FRONT', '2.50', ' 2.50 ')` | `DRAWVIEW FRONT SCALE 2.5 ROTATE 2.5` |
| `('FRONT', '', '0')` / `('FRONT', '', '-0')` | `DRAWVIEW FRONT ROTATE 0`（原样传给 host，`ROTATE 0` 由 host 等同未给） |
| `('STANDARD', '', '30')` | `DRAWVIEW STANDARD ROTATE 30`（语法层放行，host 按 `drawing.view_rotate` 拒绝） |
| `(' iso ', '0.5', ' 1e2 ')` | `DRAWVIEW ISO SCALE 0.5 ROTATE 100` |
| rotate 为空/空白/省略 | 与旧输出逐字相同（`DRAWVIEW FRONT`、`DRAWVIEW FRONT SCALE 2`）；现有用例不改 |
| rotate ∈ `abc`/`NaN`/`Infinity`/`-Infinity`/`1e999`/`90x` | `null`（scale 合法时同样 `null`） |
| scale `'0'`/`'abc'` + rotate `'30'` | `null`（scale 规则优先） |
| direction `''` + rotate `'30'` | `null` |

### 面板本地校验/错误显示

- `scaleOk`：`scaleText.trim() === ''`，或 `Number(scaleText)` 有限且 `> 0 && <= 1000`。仅 scale 非法 →
  `setScaleError(t('drawing.view_palette.scale_invalid'))`、`aria-invalid` 置真。
- `rotateOk`：`rotateText.trim() === ''`，或 `Number(rotateText)` 有限（任意有限，含 0 与负数；无上下界）。仅 rotate 非法 →
  `setRotateError(t('drawing.view_palette.rotation_invalid'))`、`aria-invalid` 置真。
- 两者都非法 → 两条 `<p role="alert">` 同时显示，`if (!scaleOk || !rotateOk) return;` 在 helper 调用/派发前返回。
- 编辑某个输入只清空该字段自己的错误（`setScaleText(...); setScaleError('')` / `setRotateText(...); setRotateError('')`）。
- `STANDARD` + 非空旋转不在本地拦截：通过校验后 `viewPaletteCommand` 返回 `DRAWVIEW STANDARD ROTATE <deg>`，派发到
  `cad_command`，host 拒绝消息经既有 `run` catch → `error` 状态 → 既有 `<p role="alert">{error}</p>` 显示（host-free 模式同）。
- 旋转输入无 `min`（允许负角），`type="number" step="any"`，label 复用 `drawing-view-palette__scale`/`__scale-input` 类；
  两个输入堆叠在标准视图区，错误各占一行，不改变既有两个 section 结构与黄色 hint。

## 3. 测试矩阵（新增/更新）

`apps/desktop-ui/test/view-palette.test.ts`

- 新 `viewPaletteCommand appends a finite rotation after the scale`：上表全部接受/输出用例，含 `STANDARD` 放行、`-0` 规范化、空/空白旋转保持旧输出的逐字断言。
- 新 `viewPaletteCommand refuses non-finite rotation text`：6 个坏旋转 ×（仅旋转 / scale+旋转）→ `null`；坏 scale + 合法旋转；空方向 + 旋转。
- 既有 6 项测试（9 个标准 `DRAWVIEW` 拼写、顺序/图标、源视图映射、scale 用例、方向一致性、双语轴测标签、托盘/菜单）未改。

`apps/desktop-ui/test/drawing-view-palette.test.ts`

- 新 `the scale and rotation fields validate locally and do not dispatch on bad text`（由旧 `the scale field validates locally and does not dispatch on bad text` 扩展）：state（scale 默认 `'1'`、rotate 默认 `''`、两 error 初始空）、label/input 配对、两处 `aria-invalid`、`scaleOk`/`rotateOk` 精确表达式、两条错误键的精确 setter 调用、编辑只清本字段错误、`if (!scaleOk || !rotateOk) return;` 在 `viewPaletteCommand(direction, scaleText, rotateText)` 前、`command === null` 兜底在 `void run(command)` 前。
- 新 `the rotation field keeps its own error element and local style`：`drawing-view-palette__rotation-error` + `role="alert"`、`{rotateError}`、既有 scale error 元素逐字保留、CSS 规则 `margin: 0`/`color: var(--danger)`。
- 新的 `CATALOG_KEYS` 列表加入 `rotation_invalid`/`rotation_label`（按 `.sort()` 顺序）；该列表同时是 `t('...')` 字面量、两语目录 `drawing.view_palette.*` 键集的精确比较。
- 既有源扫描（图标网格、黄色 hint、no-sheet、源视图段、helper 唯一调用、无硬编码命令词/无存储）未放宽。

## 4. 旧测试同步（逐个旧 → 新）

| 文件 | 旧 | 新 |
|---|---|---|
| `apps/desktop-ui/test/pending-copy.test.ts` | `TOTAL_KEYS = 11095`；测试名 `...same 11095-key set...` | `TOTAL_KEYS = 11097`；测试名 `...same 11097-key set...` |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 测试名 `...11095-key set`；两处 `Object.keys(...).length, 11095` | 测试名 `...11097-key set`；两处 `11097` |
| `apps/desktop-ui/test/detail-scale.test.ts` | 测试名 `...11095-key set`；两处 `11095` | 测试名 `...11097-key set`；两处 `11097` |
| `apps/desktop-ui/test/revision-table-export.test.ts` | 两处 `11095` | 两处 `11097` |
| `apps/desktop-ui/test/table-list-exports.test.ts` | 两处 `11095` | 两处 `11097` |
| `apps/desktop-ui/test/drawing-view-palette.test.ts` | `CATALOG_KEYS` 8 项（无 rotation 键） | 10 项（插入 `rotation_invalid`/`rotation_label`，排序） |
| 同上 | `'the scale field validates locally and does not dispatch on bad text'` | `'the scale and rotation fields validate locally and do not dispatch on bad text'` |
| 同上 | `const command = viewPaletteCommand(direction, scaleText);` | `const command = viewPaletteCommand(direction, scaleText, rotateText);` |
| 同上 | `setScaleError(t('drawing.view_palette.scale_invalid'));` | `setScaleError(scaleOk ? '' : t('drawing.view_palette.scale_invalid'));`（并新增 `setRotateError(rotateOk ? '' : t('drawing.view_palette.rotation_invalid'));` 断言） |
| 同上 | 仅 `aria-invalid={scaleError !== ''}` / `role="alert"` | 追加 `aria-invalid={rotateError !== ''}`、`rotate` state/label/value、编辑清错断言；`role="alert"` 保留 |
| 同上 | null-guard 顺序断言仅 `if (command === null)` | 增加 `if (!scaleOk || !rotateOk) return;` 在 null-guard 与 `void run` 之前的两段顺序断言 |

既有 `viewPaletteCommand` 的旧输出/旧拒绝用例（153 行测试中的既有块）逐字保留未改；既有 `scale_invalid` 文案与
`scale_label` 输入未改。

## 5. 文件行数（编辑后）

- `apps/desktop-ui/src/domains/drawing/view-palette.ts`：107 行（≤1000）
- `apps/desktop-ui/src/domains/drawing/ViewPalette.tsx`：208 行（≤1000）
- `apps/desktop-ui/src/domains/drawing/drawing-view-palette.css`：156 行（≤1000）
- `apps/desktop-ui/test/view-palette.test.ts`：196 行；`apps/desktop-ui/test/drawing-view-palette.test.ts`：334 行
- 未触碰 `mechanical-help-center.test.ts`（989）、`argument-bom.test.ts`（471）、`argument-commands.ts`（999）。

## 6. 主控验证命令（本 lane 未运行，全部 NOT RUN）

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

## 7. 证据边界（NOT RUN）

本 lane 按约束只编辑文件，**未运行**任何 cargo test/build/check、clippy、fmt、npm test/build/tsc、截图或门禁；
上文验证命令全部为 **NOT RUN**，需主控执行。所有规则/输出断言基于源码阅读与 Node `Number` 语义人工推导。

## 8. 风险点

- 旋转输入使用 `type="number"`：浏览器对非数字文本可能阻止键入；本地校验仍按通用文本逻辑（空串/有限判断），
  与既有 scale 输入一致。
- `setScaleError`/`setRotateError` 现在每次 `insert()` 都显式设置（清空或报错），错误文案键按 `scaleOk`/`rotateOk`
  条件选择；若主控希望“未触碰字段不重设错误”，行为差异仅在重复点击时已清空字段的场景（仍显示空），不影响派发。
- 新 CSS 规则新增一条独立规则而非合并选择器，规则计数/作用域测试仍满足（所有选择器以 `.drawing-view-palette` 起）。
- `STANDARD` + 非空旋转依赖 host 拒绝（`drawing.view_rotate`）：在纯前端/host-free 宿主中派发会落到 `error` 区；
  若主控希望本地拦截 `STANDARD` 旋转，需改变现有 host-free 约定（本轮明确不做）。
- 旧测试中 `'the palette uses only its shipped catalog keys...'` 精确比较 `t('...')` 字面量集合与 `CATALOG_KEYS`；
  若未来组件新增其他 `t('drawing.view_palette.*')` 调用须同步该列表。
