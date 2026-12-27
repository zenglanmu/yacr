# 验证记录：机械设计域第 208 轮 — `BOMSET` 接受额外列键（lane `bomsetcolumns`）

分支：`solidworks/r208-bomsetcolumns`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r208-bomsetcolumns`，基于 main `cf203fdc6`，
含第 207 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了源码、测试与文档，所有验证由主控
统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未改依赖/patch、schema/minor、命令 ID/i18n/前端/
插件；无新增诊断码（复用 `drawing.bom_field`/`drawing.bom_derived`/`drawing.bom_column`/
`drawing.bom_quantity`/`drawing.bom_part`/`drawing.bom_argument`）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs`（785 → 804 行） | 新增纯解析函数 `parse_bomset_argument`（`bomset_argument` 变薄包装并保持 `refuse_argument` 记录语义）：字段 `QTY`/`PART` 保持，其它字段按 `BomColumn::validate` 的键形状接受并直交宿主判定列存在/派生；缺段与非法字段文案更新 |
| `crates/cad-ui-core/src/session/drawing_arguments.rs`（+1 行） | `pub(crate) use drawtitle_argument::parse_bomset_argument;` |
| `crates/cad-ui-core/src/session/tests/tests_commands/bom_arguments.rs`（新增，155 行） | `BOMSET` 语法矩阵 3 项（§3） |
| `crates/cad-ui-core/src/session/tests/tests_commands.rs`（+1 行） | 注册 `mod bom_arguments;` |
| `crates/cad-app/src/app_drawing_bom_edit.rs`（738 → 740 行） | 未知字段错误文案更新（§2.2） |
| `crates/cad-app/src/tests/drawing/bom/column.rs`（378 → 511 行） | 新增 host 额外列值测试 1 项（§3） |
| `crates/cad-app/src/tests/drawing/bom.rs`（+1 导出） | 重新导出新测试函数（与既有惯例一致） |
| `AGENTS.md`（1 行） | `BOMSET` 句补 `<KEY>` 额外列值形式与空值清除覆盖 |
| `docs/validation-mechanical-ui-r208-bomsetcolumns.md`（新增） | 本记录 |

## 2. 实现

### 2.1 Rust 语法（`drawtitle_argument.rs::parse_bomset_argument`）

- 仍用 `argument.splitn(3, char::is_whitespace)`；`parts.len() < 3` 拒绝：
  `drawing.bom_argument: BOMSET takes <item> QTY <n>, <item> PART <name> or <item> <KEY> <value>; got {text}`
  （旧 `... QTY <n> or <item> PART <name>` 文案替换；仓库无旧文案断言）。
- item：`u32` 且 `> 0`（旧行为、旧文案）。
- `field = parts[1].to_ascii_uppercase()`（`material` → `MATERIAL`），`value = parts[2].trim().to_string()`
  （保留内部空格；尾部空白 trim 成 `""`，例如 `BOMSET 1 MATERIAL ` 的第三段为 `" "` → value `""`）。
- `QTY`：`value.parse::<u64>()` 失败 → `drawing.bom_quantity: QTY needs an unsigned integer`（旧行为）。
- `PART`：保持（空值 `""` 也放行给宿主，宿主 `drawing.bom_part` 拒绝，与旧行为一致）。
- 其它字段（已大写）：符合列键形状
  `!field.is_empty() && field.len() <= 16 && field.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')`
  → 放行并 dispatch `BomSetInput { item, field, value }`（与 host `BomColumn::validate` 的键规则逐字一致，
  允许首字符为数字/下划线；不在此处检查列是否存在/是否 derived，也不在此处拒绝 `ITEM` 等内建名——
  宿主按 `drawing.bom_field`/`drawing.bom_derived` 判定）；形状非法（空、>16、含 `-`/`.`/非 ASCII 等）
  → `drawing.bom_field: expected QTY, PART or an extra column key, got {field}`。
- 行为不变性：原来的分支都在 `bomset_argument` 内调用 `self.refuse_argument(...)`；现由纯解析返回
  `Err(String)`，`bomset_argument` 统一 `self.refuse_argument(reason)`，因此 `cad_status.error` 记录、
  返回文本与 dispatch 顺序均不变。纯解析与 `drawing_arguments` 中 `parse_sectionview_argument` /
  `parse_detailview_argument` 先例一致，便于直接断言 `(item, field, value)`。

### 2.2 宿主（`app_drawing_bom_edit.rs::bom_set`）

- 逻辑未改（host 早已完整支持额外列：`QTY` ≤1e6；`PART` trim 非空 ≤128；derived 键 →
  `drawing.bom_derived`；已定义额外列 → trim、≤128 字节、无控制字符，空串则
  `row.values.remove(key)` 否则插入；其它 → `drawing.bom_field`）。
- 唯一改动：未知字段文案
  `unknown BOM field {other:?} (expected QTY or PART)`
  → `unknown BOM field {other:?} (expected QTY, PART or a defined extra column)`。
  全仓 grep 旧文案仅此一处，无旧测试断言旧文案（既有测试只断言 `drawing.bom_field` 码）。

### 2.3 前端检查（未改）

- `apps/desktop-ui/src/domains/drawing/bom.ts`：`bomSetValueCommand(item, key, value)` 校验
  `^[A-Z][A-Z0-9_]{0,15}$`（比宿主键形状更严：要求首字符为大写字母；不允许 `_X`/`1A`）、
  `value.trim()` 非空、≤128、无控制字符，输出 `BOMSET ${item} ${key} ${text}`。
  `bomColumnAddCommand` 先用 `key.trim().toUpperCase()` 再以同一正则校验，且拒绝 `ITEM`/`PART`/`QTY`，
  因此前端可定义的列键全部落在新 Rust 语法的键形状内；前端不存在“允许小写/长度>16/非法字符”的宽松
  入口。`bomSetValueCommand` 拒绝空值（面板输入为空时不发命令），属于前端本地 UI 准入，不是宿主/语法
  不一致；本轮未改（避免引入未要求的空值清除 UI 行为）。
- `apps/desktop-ui/src/commands/argument-extras-grammar.ts`、`argument-commands.ts`：grep 无 `BOMSET`
  语法镜像；命令词表 `command-domains.ts` 只列命令名；无需同步。
- 前端测试 `apps/desktop-ui/test/drawing-domain.test.ts` 现有断言为 `BOMSET 1 QTY 5`、`BOMSET 2 QTY 0`、
  `BOMSET 1 DESCRIPTION BRACKET`、`BOMSET 1 DESCRIPTION BRACKET`（trim），均仍成立；未改前端测试。

### 2.4 旧测试同步

- 全仓 `grep -rn "expected QTY or PART\|BOMSET takes\|unknown BOM field"`（Rust/TS/TSX/MD，排除
  `docs/handoff-archive`）在改动前只命中两处源码（`drawtitle_argument.rs:196/214` 与
  `app_drawing_bom_edit.rs:245`），**无旧测试断言需同步**（`command_vocabulary.rs`/
  `the_snapunit_grammar_is_the_documented_one_and_r.rs` 只列命令名，未动）。
- host 既有测试 `crates/cad-app/src/tests/drawing/bom/column.rs`：
  `bomcolumn_refuses_reserved_duplicate_and_unknown_keys` 对未定义键 `WEIGHT` 只断言
  `drawing.bom_field` 码，不依赖旧文案，保持不变；`bomcolumn_adds_editable_description_and_material_columns`
  已覆盖额外列写入/重渲染/删除保留值；`bomderived_computes_qty_times_an_extra_column` 已覆盖派生列拒绝。

## 3. 测试矩阵

### 3.1 `cad-ui-core`（`bom_arguments.rs`，3 项）

1. `bomset_parses_qty_part_and_extra_column_keys`：逐项断言 `parse_bomset_argument` 返回完整 payload：
   `QTY 5`/`qty 7`（大写）；`PART BRACKET`/`PART `（`value ""` 放行）；`MATERIAL AL`；
   `material Al` → `field "MATERIAL"`、`value "Al"`；`DESC_1 text`；`A1 12.5`；
   `MATERIAL stainless steel`（内部空格保留）；`MATERIAL ` 与 `MATERIAL   ` → value `""`；
   `MATERIAL  AL  ` → value `"AL"`；`1A x` 与 `_X y`（首字符数字/下划线，与 `BomColumn::validate` 一致）；
   16 字符键 `ABCDEFGHIJKLMNOP`；`ITEM x`（键形状合法，交宿主拒绝/接受）；`PART ` 空值放行。
2. `bomset_refuses_malformed_operands_and_names_the_new_syntax`：拒绝并断言稳定码与文案：
   空串/`1`/`1 MATERIAL`/`1 PART` → `drawing.bom_argument`；`0`/`abc`/`-1` item → `drawing.bom_argument`；
   `QTY x`/`QTY -1`/`QTY `（空）→ `drawing.bom_quantity`；
   `BAD-KEY`/`A.B`/`材料`/17 字符键/双空格（field 为空）→ `drawing.bom_field` 且文案为
   `expected QTY, PART or an extra column key, got {field}`；缺段文案含新语法
   `BOMSET takes <item> QTY <n>, <item> PART <name> or <item> <KEY> <value>`。
3. `bomset_admitted_forms_reach_the_host_and_parse_refusals_do_not`：
   `normalize_command("BOMSET"/"bomset") == Some(CommandId::BomSet)`；
   `typed_command_argument("BOMSET 1 MATERIAL AL") == Some(("BOMSET", "1 MATERIAL AL"))`；
   `ARGUMENT_SELECTORS` 含 `BOMSET`；空白 session（无活动 paper 图纸）下合法形式（含小写 `material`、
   额外键、值含空格、空值清除、`ITEM`）均到达宿主并返回 `drawing.no_sheet`，不出现语法码；非法形式
   返回对应 `drawing.bom_*` 语法码。

### 3.2 `cad-app` host（`tests/drawing/bom/column.rs`，新增 1 项）

`bomset_extra_column_values_trim_clear_and_refuse_invalid_text`：
- 未定义 `MATERIAL`：`BomSet` payload 拒绝 `drawing.bom_field`，文案逐字
  `unknown BOM field "MATERIAL" (expected QTY, PART or a defined extra column)`，revision 不变、行值仍空；
- `BOMCOLUMN ADD MATERIAL` 后 `field: "material"`（小写 payload，宿主内部再大写）、`value: "  AL 6061  "`
  → `row.values["MATERIAL"] == "AL 6061"`、纸面文本含 `AL 6061`、revision +1、undo +1、诊断
  `drawing.bom_edited`；
- `value` 为 129 字节或含控制字符（`A\u{1}B`）→ `drawing.bom_column`，revision 不变、值仍 `AL 6061`；
- `value: "   "`（trim 为空）→ `row.values` 不含 `MATERIAL`、纸面 `AL 6061` 消失、revision +1；
- 一步 `Undo` 恢复纸面 `AL 6061`，会话行仍保持最后编辑（空），与 BOMSET 既有“行/几何分离”文档一致。

## 4. 风险点

1. **首字符规则**：Rust 语法与 host `BomColumn::validate` 允许首字符为数字/下划线（如 `1A`、`_X`），
   前端 `bom.ts` 的 `bomColumnAddCommand`/`bomSetValueCommand` 正则要求首字符大写字母。通过命令行
   `BOMCOLUMN ADD _X` 定义的列可用 `BOMSET 1 _X v` 编辑，但面板 helper 不会生成该键；这是前端既有
   更严准入，不是本轮引入的分歧（未改前端）。
2. **UI 面板不能清空额外列值**：`bomSetValueCommand` 对空/纯空白值返回 `null`，而命令行/语法支持
   `BOMSET <item> <KEY> ` 空值清除；面板如需清除需另轮改 UI 准入（本轮未要求、未改）。
3. **`ITEM` 等内建名**：语法按“键形状”放行 `ITEM`，宿主按未知字段 `drawing.bom_field` 拒绝（`BOMCOLUMN`
   定义时 `BomColumn::validate` 也拒绝内建名）。行为明确但错误码仍是 `drawing.bom_field` 而非
   `drawing.bom_column`，与 host 既有分支一致。
4. **`parse_bomset_argument` 可见性**：仅 `pub(crate)` 导出供 `cad-ui-core` 测试直接断言 payload；
   不改变公开 API/命令契约。
5. **未运行验证**：本 lane 未执行任何构建/测试/格式化/门禁；主控运行后若 rustfmt 调整换行或测试断言
   与真实 fixture 有差异，需按实际结果为主。

## 5. 主控验证命令（本 lane 全部 NOT RUN）

```bash
cargo test -p cad-ui-core --lib bom
cargo test -p cad-app --lib bom
cargo test -p cad-app --lib bom_rollup
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
```

前端本轮未改；若主控按全量门禁执行：`(cd apps/desktop-ui && npm test && npm run build)`（本 lane NOT RUN）。
