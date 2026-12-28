# 机械设计域能力复刻第 256 轮：Note 面板暴露 `DRAWNOTE` 旋转角度（lane `notepanelangle`，2026-12-28）

**验证状态：NOT RUN。** 本 lane 只编辑文件，未运行任何 `cargo test` / `cargo build` / `cargo check`、
`npm test` / `npm run build` / `tsc` 或截图；下列测试与门禁结果均由主控在合并后运行并记录。

分支：`solidworks/r256-notepanelangle`；基线：`main` `2660d167e`（含前 255 轮）。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `apps/desktop-ui/src/domains/drawing/note.ts` | 42 → 52 行：`drawNoteCommand` 增加第 8 参 `angle: string | number = ''`；非空 angle 校验有限数并输出 ` ANGLE <value>`；无 leader 与有 leader 两条返回均在 `${heightPart}` 后、文本前插入 `${anglePart}`；注释更新 |
| `apps/desktop-ui/src/domains/drawing/NotePanel.tsx` | 90 → 95 行：新增 `const [angle, setAngle] = useState('')`；HEIGHT 字段下方新增 `drawing.note_panel.angle` 标签的 `<input type="number" step="any" value={angle}>`（无 min）；`apply` 以第 8 参传 `angle` |
| `apps/desktop-ui/test/drawing-note.test.ts` | 236 → 311 行：新增 ANGLE 输出/规范化/空值/拒绝共 2 个测试；面板源断言补 angle state、`drawNoteCommand(..., height, angle)`、`drawing.note_panel.angle` 与 angle input；catalog 键表补 `drawing.note_panel.angle` 精确文案；既有断言保留 |
| `apps/desktop-ui/test/drawing-domain.test.ts` | 431 → 436 行：note write line 测试新增带 ANGLE 输出与非法 angle 返回 null 断言 |
| `apps/desktop-ui/test/pending-copy.test.ts` | `TOTAL_KEYS` 11104 → 11105；测试名 11104 → 11105 |
| `apps/desktop-ui/test/detail-ellipse-panel.test.ts` | 测试名 11104 → 11105；两处断言 11104 → 11105 |
| `apps/desktop-ui/test/detail-scale.test.ts` | 测试名 11104 → 11105；两处断言 11104 → 11105 |
| `apps/desktop-ui/test/revision-table-export.test.ts` | 两处断言 11104 → 11105 |
| `apps/desktop-ui/test/table-list-exports.test.ts` | 两处断言 11104 → 11105 |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 新增 `drawing.note_panel.angle`（zh `旋转角度（度，可选）` / en `Rotation angle (deg, optional)`）；总数 11104 → **11105**；既有 `drawing.note_panel.hint` / `.invalid` 文案补面板角度输入说明（键数不变） |
| `AGENTS.md` | Drawing 托盘 `DRAWNOTE` 句补 Note 面板“旋转角度（度，可选）”输入、空/0 等同不旋转、非法角度本地通用 invalid 提示且不派发 |
| `docs/validation-mechanical-ui-r256-notepanelangle.md` | 本文件（NOT RUN） |

无 Rust 改动、无新命令 ID、无新命令-name/参数语法命令名、无 schema/minor、无插件/依赖；新增 i18n 1 键。

## 2. helper 规则与输出（`drawNoteCommand`）

签名：`drawNoteCommand(x, y, text, leaderX = '', leaderY = '', border = false, height = '', angle = '')`

- `angle` 空（string 且 `trim() === ''`）→ 不输出 ANGLE，旧输出逐字不变。
- `angle` 非空（含数值 `0`、负值、任意有限大数）→ 取 `Number(trim)`（number 直接取值）；非有限
  （`NaN` / `Infinity` / `-Infinity` / `'abc'` / `'30x'` / `'1e999'`）整条返回 `null`。
- 规范化用模板字符串 `${value}` 等价 `String(Number(trim))`：`'30'`→`30`、`'2.50'`→`2.5`、
  `'1e2'`→`100`、`'-0'`→`0`、`0`（number）→`0`、`-30`→`-30`。
- 输出顺序：`DRAWNOTE [BORDER] <x> <y> [LEADER <tx> <ty>] [HEIGHT <mm>] [ANGLE <deg>] <text>`；
  `ANGLE` 严格在 `HEIGHT` 之后、文本之前。
- 示例：
  - `drawNoteCommand(35,200,'TXT','','',false,'','30')` === `'DRAWNOTE 35 200 ANGLE 30 TXT'`
  - `drawNoteCommand(35,200,'TXT','','',false,'5','-45')` === `'DRAWNOTE 35 200 HEIGHT 5 ANGLE -45 TXT'`
  - `drawNoteCommand(35,200,'TXT',80,220,false,'','1e2')` === `'DRAWNOTE 35 200 LEADER 80 220 ANGLE 100 TXT'`
  - `drawNoteCommand(35,200,'TXT',80,220,true,'5','-45')` === `'DRAWNOTE BORDER 35 200 LEADER 80 220 HEIGHT 5 ANGLE -45 TXT'`
- `angle` 校验在 height 之后、leader 之前；坏 height 即使 angle 合法也返回 `null`，半填 leader 即使
  angle 合法也返回 `null`，空/超长/含控制字符文本仍返回 `null`（既有检查顺序不变）。

## 3. 面板输入与错误规则（`NotePanel.tsx`）

- 新 state：`angle` 默认 `''`，随 `setAngle` 更新；输入为 `type="number" step="any"`，无 `min`。
- 新字段：label 键 `drawing.note_panel.angle`，位于 `height` 字段之后、`border` 复选框之前，
  输入 markup 复用现有 `drawing-fields__field` 结构。
- `apply` 调用 `drawNoteCommand(x, y, text, leaderX, leaderY, border, height, angle)`；无新 funnel，
  仍唯一 `invoke('cad_command', ...)`。
- 非法 angle 由 helper 返回 `null`，沿用现有通用错误 `t('drawing.note_panel.invalid')`（`role="alert"`），
  不派发命令；未引入 per-field `aria-invalid`（与现有 height 字段保持一致，保持最小）。
- 空 angle 保持旧命令逐字不变；填 `0` 生成 `ANGLE 0`（宿主文档语义等同未给）。

## 4. i18n

- 新增 1 键：`drawing.note_panel.angle` = zh `旋转角度（度，可选）` / en `Rotation angle (deg, optional)`。
- 键总数：zh/en 均 11104 → **11105**。
- 既有键文案更新（键数不变）：
  - `drawing.note_panel.hint`：zh 旧 `…；命令行可在文本之前用 \`ANGLE <deg>\`（位于 HEIGHT 之后）只旋转注释文字。`
    → 新 `…；可选的旋转角度只旋转注释文字（命令行在文本之前用 \`ANGLE <deg>\`，位于 HEIGHT 之后）。`；
    en 旧 `…; the command line accepts \`ANGLE <deg>\` before the text (after HEIGHT) to rotate only the note text.`
    → 新 `…; an optional rotation angle rotates only the note text (the command line uses \`ANGLE <deg>\` before the text, after HEIGHT).`
  - `drawing.note_panel.invalid`：zh 补 `旋转角度必须为有限数字（留空表示不旋转）；`；en 补
    `the rotation angle must be a finite number (leave blank for no rotation); `。
- 既有 hint/invalid 测试正则（`/引线/`、`/leader/i`、`/高度/`、`/height/i`）仍匹配。

## 5. 旧测试同步（逐个旧 → 新）

| 文件 / 测试 | 旧 | 新 |
|---|---|---|
| `drawing-note.test.ts` 面板源测试 | `assert.match(source, /drawNoteCommand\(x, y, text, leaderX, leaderY, border, height\)/);` | `.../drawNoteCommand\(x, y, text, leaderX, leaderY, border, height, angle\)/` |
| `drawing-note.test.ts` 面板源测试 | 无 angle state/键/input 断言 | 新增 `const [angle, setAngle] = useState('');`、`drawing.note_panel.angle`、`type="number" step="any" value={angle}` 断言 |
| `drawing-note.test.ts` catalog 键表 | 8 个键循环 | 加 `drawing.note_panel.angle`（9 个键）；新增 zh/en 精确文案断言与 invalid 含 `/角度/`、`/angle/i` 断言 |
| `pending-copy.test.ts` | `const TOTAL_KEYS = 11104;` / 测试名 `11104-key set` | `11105` / `11105-key set` |
| `detail-ellipse-panel.test.ts` | 测试名 `11104-key set`、两处 `11104` | `11105-key set`、两处 `11105` |
| `detail-scale.test.ts` | 测试名 `11104-key set`、两处 `11104` | `11105-key set`、两处 `11105` |
| `revision-table-export.test.ts` | 两处 `11104` | 两处 `11105` |
| `table-list-exports.test.ts` | 两处 `11104` | 两处 `11105` |
| `zh-CN.json` / `en.json` `drawing.note_panel.hint` | 旧文案见 §4 | 新文案见 §4 |
| `zh-CN.json` / `en.json` `drawing.note_panel.invalid` | 旧文案（无角度） | 新文案（补旋转角度见 §4） |

其余旧 DRAWNOTE 输出/错误断言（默认输出、BORDER、LEADER、HEIGHT 输出与拒绝）全部逐字保留未改。

## 6. 新测试矩阵

### `drawing-note.test.ts`

- `drawNoteCommand emits ANGLE deg after the height and before the text`：
  - 无 leader 无 height：`'30'` → `DRAWNOTE 35 200 ANGLE 30 TXT`
  - 带 height：`'5'` + `'-45'` → `DRAWNOTE 35 200 HEIGHT 5 ANGLE -45 TXT`
  - 带 leader：`80 220` + `'1e2'` → `DRAWNOTE 35 200 LEADER 80 220 ANGLE 100 TXT`
  - 带 BORDER + LEADER + HEIGHT：`'5'` + `'-45'` → `DRAWNOTE BORDER 35 200 LEADER 80 220 HEIGHT 5 ANGLE -45 TXT`
  - 数值 angle：`0` → `ANGLE 0`；`-30` → `ANGLE -30`
  - 规范化：`'2.50'`→`2.5`；`' 30 '`→`30`；`'-0'`→`0`
  - 空 angle 逐字旧输出：`''`、`'   '` → `DRAWNOTE 35 200 TXT`；带 BORDER/LEADER/HEIGHT 空 angle →
    `DRAWNOTE BORDER 35 200 LEADER 80 220 HEIGHT 5 TXT`
- `drawNoteCommand refuses non-finite angles`：
  - 非法 angle：`'abc'` / `'NaN'` / `'Infinity'` / `'-Infinity'` / `'1e999'` / `'30x'` / `NaN` / `Infinity` → `null`
  - 坏 height + 合法 angle (`'0'`, `'30'`) → `null`；半填 leader + 合法 angle → `null`；空白文本 + 合法 angle → `null`
- 面板源测试：新增 angle state、第 8 参调用、键引用、input 断言（见 §5）。

### `drawing-domain.test.ts`

- note write line 测试新增：
  - `drawNoteCommand(35, 200, 'NOTE', '', '', false, '5', '-45')` === `'DRAWNOTE 35 200 HEIGHT 5 ANGLE -45 NOTE'`
  - `drawNoteCommand(35, 200, 'NOTE', '', '', false, '', 'x')` === `null`

## 7. 行数

- `note.ts` 52 行（上限 1000）
- `NotePanel.tsx` 95 行
- `drawing-note.test.ts` 311 行
- `drawing-domain.test.ts` 436 行
- 未触碰 998/999/989/992/957/968/957/900/859 边缘文件；`note.ts`/`NotePanel.tsx` 均远低于 1000 行。

## 8. 主控验证命令（NOT RUN）

```text
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

## 9. 风险点 / 边界

- `angle` 为任意有限数：不做范围限制、不做 `[0,360)` 归一化，与宿主 `DRAWNOTE ANGLE` 语义一致；
  面板数字输入 `0` 生成 `ANGLE 0`，宿主视为与未给相同。
- `ANGLE` 输出使用 JS 模板字符串 `${value}`（等价 `String(Number(trim))`）；极大有限数可能以
  指数形式输出（如 `1e+21`），由宿主 `f64` 解析接受；`1e999` 归一化为 `Infinity` 被本地拒绝。
- 错误提示沿用单一通用 `drawing.note_panel.invalid`，未告知具体哪一字段；已在该文案补“旋转角度必须为有限数字”，
  未新增 per-field `aria-invalid`（与既有 height 字段一致）。
- `drawing.note_panel.hint` / `.invalid` 既有文案被更新（键数不变），若其它 lane 对这些文案做逐字断言需同步；
  本 lane 全仓 grep 仅 `drawing-note.test.ts` 以正则断言，已保留匹配。
- 无 Rust 改动、无命令 ID/schema/minor/插件/依赖变化；未运行任何命令验证，以上均为静态编辑结果。

## 主控验证修正（2026-12-29）

- 主控前端测试 `id-join-layiso-catalog.test.ts::no rendered copy still claims the retired OFFSET/MIRROR entity limits` 失败：新 `en/drawing.note_panel.hint` 中 `rotates only the note text (the command line...` 的 "only ... line" 触发旧词扫描正则（假阳性）→ 文案改为 `rotates the note text (...); the border and leader stay unrotated.`（移除 "only"），中文 hint 未触发；`npm test` 6763 passed / 0 failed、`npm run build` OK。
- 主控验证：`npm test` 6763、`npm run build`、门禁（i18n 11105、file-size 7499、architecture 42）通过；本轮无 Rust 改动，未跑 cargo。
