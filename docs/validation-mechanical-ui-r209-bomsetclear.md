# 验证记录：机械设计域第 209 轮 — `BOMSET` 两段式清除额外列（lane `bomsetsclear`）

分支：`solidworks/r209-centermark`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r209-centermark`，基于 main `d5e9082b2`，
含第 208 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了源码、测试与文档，所有验证由主控
统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未改依赖/patch、schema/minor、命令 ID/i18n/插件；
无新增诊断码（复用 `drawing.bom_argument` / `drawing.bom_field` / `drawing.bom_quantity` /
`drawing.bom_edited` 等既有码）。host 逻辑未改（空值清除路径既有）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`（804 → 818 行） | `parse_bomset_argument` 接受两段式 `BOMSET <item> <KEY>`（仅额外列键形状，value `""` 交 host 清除）；`QTY`/`PART` 两段仍按语法拒绝；`parts.len() < 2` 拒缺段；新 `[<value>]` 文案；注释同步 |
| `crates/cad-ui-core/src/session/tests/tests_commands/bom_arguments.rs`（160 → 190 行） | 两段式接受矩阵、两段式非法键 `bom_field`、`QTY`/`PART` 两段 `bom_argument`、pipeline trim 断言、空白 session 到达 host |
| `apps/desktop-ui/src/domains/drawing/bom.ts`（192 → 199 行） | `bomSetValueCommand` 空/纯空白值返回两段式 `BOMSET <item> <KEY>`（不清除 item/key 校验），非空保持三段式；doc 同步 |
| `apps/desktop-ui/src/domains/drawing/BomPanel.tsx`（657 → 659 行） | 仅注释：额外列空白输入走两段式清除；调用点/单 `invoke`/role=alert 未改（原逻辑本就把空值交给 builder） |
| `apps/desktop-ui/test/drawing-domain.test.ts`（343 → 346 行） | 旧断言 `bomSetValueCommand(1, 'DESCRIPTION', '   ') === null` → `'BOMSET 1 DESCRIPTION'`；补空串及无效 item/key 的空值拒绝 |
| `apps/desktop-ui/test/bom-clear.test.ts`（新增 53 行，4 个测试） | helper 空值/非空值/非法输入 + BomPanel 源扫描（见 §3） |
| `AGENTS.md`（1 行） | `BOMSET` 句改为 `BOMSET <item> <KEY> [<value>]`，注明省略 `<value>` 的两段式同样清除该列覆盖 |
| `docs/validation-mechanical-ui-r209-bomsetclear.md`（新增） | 本记录 |

所有改动文件均 ≤1000 行（`drawtitle_argument.rs` 818、`bom_arguments.rs` 190、`bom.ts` 199、
`BomPanel.tsx` 659、`drawing-domain.test.ts` 346、`bom-clear.test.ts` 53）。新增 TS 只用可剥离语法、
相对导入带 `.ts`、无硬编码中文、无 `enum`/`namespace`/参数属性；无新 i18n 键（总数保持 **11036**）。

## 2. 实现与规则

### 2.1 Rust 语法（`drawtitle_argument.rs::parse_bomset_argument`）

- 仍用 `argument.splitn(3, char::is_whitespace)`；仅在 `parts.len() < 2` 时拒绝（`""`、`1`）。
  缺段/两段 `QTY`/`PART`/空字段文案：
  `drawing.bom_argument: BOMSET takes <item> QTY <n>, <item> PART <name> or <item> <KEY> [<value>]; got {text}`
  （旧 `... <item> <KEY> <value>` 只改了方括号并加两段式说明；全仓仅 `bom_arguments.rs` 断言）。
- item：`u32` 且 `> 0`（旧行为/旧文案 `drawing.bom_argument: the item must be a positive integer`）。
- `field = parts[1].to_ascii_uppercase()`；`value`：
  - 有第三段：`parts[2].trim().to_string()`（旧行为；`1 MATERIAL ` 仍是三段 value `""`，直接调用不受影响）。
  - 无第三段（两段式）：若 `field` 为 `QTY`/`PART` 或空字段 → `drawing.bom_argument` 缺段文案；
    否则 `value = ""`，随后走既有字段校验（非 `QTY`/`PART` 且非额外键形状 → `drawing.bom_field`）。
- 两段式仅接受额外列键形状 `!field.is_empty() && field.len() <= 16 && all(ASCII uppercase / digit / '_')`：
  `1 MATERIAL` / `2 material` → `(item, "MATERIAL", "")`；`1 BAD-KEY` / `1 A.B` / `1 材料` /
  17 字符键 → `drawing.bom_field: expected QTY, PART or an extra column key, got {field}`；
  `1 QTY` / `1 PART` → `drawing.bom_argument`。列是否存在/是否 derived 仍由 host 判断
  （`drawing.bom_field` / `drawing.bom_derived`）。
- `QTY` 的三段数值校验（`drawing.bom_quantity`）与 `PART` 空值放行给 host 的旧行为不变。
- 命令管线 `typed_command_argument` 会 `trim_end()`：`BOMSET 1 MATERIAL ` 到达语法时已是
  `BOMSET 1 MATERIAL`（两段式），两条路径均被接受；直接调用 `parse_bomset_argument("1 MATERIAL ")`
  仍是三段 `value=""`。`normalize_command("BOMSET")` 仍映射 `CommandId::BomSet`。

### 2.2 宿主（未改）

`crates/cad-app/src/app_drawing_bom_edit.rs::bom_set` 早已对已定义额外列做
`value.trim()`，空串 `row.values.remove(key)`（清除覆盖），非空校验 ≤128 字节/无控制字符后写入；
`BOMSET <item> <KEY>` 到达 host 时 `value == ""`，因此无需改 host 逻辑或文案。cad-app 既有测试
`crates/cad-app/src/tests/drawing/bom/column.rs::bomset_extra_column_values_trim_clear_and_refuse_invalid_text`
保持（`BomSetInput` 字段/值/零写入/undo 断言不放宽）。

### 2.3 前端（`bom.ts` + `BomPanel.tsx`）

- `bomSetValueCommand(item, key, value)`：item 正整数、key `^[A-Z][A-Z0-9_]{0,15}$` 校验先于 value；
  `text = value.trim()`；`text === ''` → `BOMSET ${item} ${key}`；否则保持
  `BOMSET ${item} ${key} ${text}`（128 字节/控制字符校验只在非空值路径）。
- `BomPanel.tsx` 的 `applyRow` 把每个额外列输入原样交给 `bomSetValueCommand(row.item, column.key, value)`，
  value 默认 `''`；空输入现在得到非 null 的两段式清除命令并走同一 `run` → 单 `cad_command` 回收、
  role=alert、本地错误处理不变。无需改面板逻辑/调用点（仅注释同步）。
- 前端命令语法镜像：`grep BOMSET apps/desktop-ui/src/commands` 只有 `command-domains.ts` 的机械域名单，
  无 `ARGUMENT_COMMANDS`/`argument-extras-grammar.ts`/`command-text.ts` 解析器或镜像；本轮不新增
  （`ARGUMENT_COMMANDS` 键列表与 246 计数不变，三个精确列表测试仍为原值）。命令行的 BOMSET 两段式
  清除属于 Rust `cad-ui-core` 语法/管线（有 `bom_arguments.rs` 断言）；面板走直接 `invoke`。

## 3. 测试矩阵

### 3.1 `crates/cad-ui-core/.../bom_arguments.rs`

1. 接受矩阵新增：`1 MATERIAL` → `(1,"MATERIAL","")`；`17 material` → `(17,"MATERIAL","")`；
   `18 DESCRIPTION` → `(18,"DESCRIPTION","")`；`19 A1` → `(19,"A1","")`。既有三段式（含
   `9 MATERIAL `、`10 MATERIAL   `、`11 MATERIAL  AL  `、`8 MATERIAL stainless steel`）不变。
2. 拒绝矩阵：`1 MATERIAL` → `drawing.bom_argument` 改为接受（不在拒绝矩阵）；新增
   `1 `（空字段 → bom_argument）、`1 QTY`（bom_argument）、`1 BAD-KEY`/`1 A.B`/`1 材料`/
   `1 ABCDEFGHIJKLMNOPQ`（bom_field）；`1 PART` 与既有三段非法项不变；`1 QTY ` 仍 bom_quantity。
3. 新语法文案断言参数从 `["", "1", "1 MATERIAL"]` → `["", "1", "1 ", "1 QTY", "1 PART"]`，
   期望子串改为 `<item> <KEY> [<value>]`；`bom_field` 文案矩阵补两段式四条。
4. 管线/空白 session 测试：新增
   `typed_command_argument("BOMSET 1 MATERIAL") == Some(("BOMSET","1 MATERIAL"))` 与
   `typed_command_argument("BOMSET 1 MATERIAL ")` 同结果（trim 证明）；接受循环新增
   `1 MATERIAL` / `2 material` / `3 DESCRIPTION` / `10 MATERIAL `（均到达 `drawing.no_sheet`）；
   拒绝循环把 `1 MATERIAL` 换成 `1 QTY`/`1 PART` 并补 `1 BAD-KEY` / 17 字符键（bom_field）。

### 3.2 前端 `apps/desktop-ui/test/bom-clear.test.ts`

1. 空值/纯空白/tab+newline → `BOMSET 3 MATERIAL`；`A1`、16 字符键空值同样两段式。
2. 非空 trim 后三段式（含内部空格、128 字节边界）。
3. item 0/-1/1.5/NaN、key 空/小写/含 `-`/`.`/过长/数字开头/下划线开头 → null；
   129 字节与控制字符 → null（空值路径不绕过 item/key 校验）。
4. BomPanel 源扫描：`bomSetValueCommand(row.item, column.key, value)` 调用存在、读取
   `extra[...] ?? ''`、存在两段式注释、无 `if (value.trim() === '')` 本地预拦截、
   单 `invoke(`、role=alert。

### 3.3 旧测试同步（旧 → 新）

| 位置 | 旧 | 新 |
|---|---|---|
| `bom_arguments.rs` 拒绝矩阵 | `("1 MATERIAL", "drawing.bom_argument")` | 移入接受矩阵 `("1 MATERIAL", 1, "MATERIAL", "")` |
| `bom_arguments.rs` 语法文案参数 | `["", "1", "1 MATERIAL"]` | `["", "1", "1 ", "1 QTY", "1 PART"]` |
| `bom_arguments.rs` 语法文案期望 | `... or <item> <KEY> <value>; got` | `... or <item> <KEY> [<value>]; got` |
| `bom_arguments.rs` host 到达拒绝项 | `("1 MATERIAL", "drawing.bom_argument")` | `("1 QTY", ...)` / `("1 PART", ...)`；新增两段式 bom_field 项 |
| `drawing-domain.test.ts` | `bomSetValueCommand(1, 'DESCRIPTION', '   ') === null` | `=== 'BOMSET 1 DESCRIPTION'`（并补空串/非法 item/key） |

既有 `drawing-bom-panel-actions.test.ts` 未改（其源扫描断言仍成立：单 `invoke`、无中文、
无 `'BOMEXPORT'`/`'BOMROLLUP'`/`'BOMDERIVED'` 字面量、行数 ≤1000）。

## 4. 风险点 / 边界

1. 前端命令行准入仍没有 `BOMSET` 的 `ARGUMENT_COMMANDS` 行（既有缺口，本轮按 lane 范围未新增）；
   面板通过直接 `invoke('cad_command')` 工作，Rust 会话语法覆盖两段式清除。若主控要求
   “在命令栏键入 `BOMSET ...`”也本机准入，需要另开一轮加 `isBomSetArgument` 并同步三个
   `Object.keys(ARGUMENT_COMMANDS)` 精确列表与 246 计数（本轮未改）。
2. 两段式 `BOMSET 1 QTY` / `BOMSET 1 PART` 按 lead 要求仍返回 `drawing.bom_argument`（缺值），
   即使管线 trim 后与三段空值形式同名；三段 `BOMSET 1 QTY ` 直接解析仍 `drawing.bom_quantity`
   （`typed_command_argument` 会 trim 成两段并拒绝为 `bom_argument`），这是 trim 的既有边界。
3. `1 BAD-KEY` 两段式错误码为 `drawing.bom_field`（形状非法，与三段一致）；`1 MATERIAL`
   的列存在/派生判断仍在 host（`drawing.bom_field`/`drawing.bom_derived`），本轮未改变。
4. 前端 key 正则要求首字符大写字母，Rust 语法/host 允许首字符数字/下划线（r208 既有更严准入）；
   本轮未改。
5. 未运行任何验证：主控运行后若 `cargo fmt` 调整换行或测试断言与真实行为不符，以主控结果为准。

## 5. 主控验证命令（本 lane 全部 NOT RUN）

```bash
cargo test -p cad-ui-core --lib bom --locked
cargo test -p cad-app --lib bom --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
```
