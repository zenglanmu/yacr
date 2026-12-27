# 验证记录：机械设计域第 211 轮 — 前端命令行机械文本大小写保留（lane `casepreservemechanical`）

分支：`solidworks/r211-casepreserve`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r211-casepreserve`，基于 main `fc2a46a27`，含第 210 轮全部
工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、`tsc`、门禁脚本与截图全部 NOT RUN**：只编辑了源码、测试与文档，所有验证由主控
统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未改 Rust、依赖/patch、schema/minor、命令 ID、i18n、
`command-domains.ts`、`argument-commands.ts`；无新增命令名/i18n 键。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/commands/command-text.ts`（239 → 315 行） | 顶部注释补机械域文本命令说明；新增 `leadingWord`、`hasThirdToken`、`bomSetCarriesText` 三个纯 helper；`CASE_PRESERVING_ARGUMENTS` 追加 16 个机械域选择子 |
| `apps/desktop-ui/test/case-preserving-mechanical.test.ts`（新增 170 行） | 新增选择子的 `commandTextForHost` 正反例、`splitCommandText` 仍为大写规范形、`admitCommandText` 机械域准入/发出文本断言（复用 r210 的 `HOST_NAMES` + 7 个额外名） |
| `apps/desktop-ui/test/argument-bom.test.ts` | 仅同步 4 条受影响的 `ADMITTED` 旧断言（旧→新见 §4） |
| `docs/validation-mechanical-ui-r211-casepreserve.md`（新增） | 本记录 |

所有改动/新增代码文件均 ≤1000 行（`command-text.ts` 315、新测试 170、`argument-bom.test.ts` 419）。新增
TS 只用可剥离语法、相对导入带 `.ts`、无硬编码中文、无 `enum`/`namespace`/参数属性；i18n 键总数保持 **11036**。

## 2. 机制回顾

- `splitCommandText` 仍把整行 trim + upper-case（`split.argument` 是规范化后的大写参数）；
  `commandTextForHost(split, text)` 只在一块选择子的谓词对该参数为真时，改用原始 `text` 从首个空格/制表符之后
  的尾部原样拼回：`${split.name}${typed.slice(separated)}`（selector 来自拆分即大写，尾部逐字节保留）。
- 因此本轮只改“发出到 `cad_command` 的文本”，不改 `ARGUMENT_COMMANDS` 的本地语法准入（谓词仍接收大写参数）；
  host 解析器对关键字的大小写不敏感读取、对用户文本按原样存储，是下列谓词的前提。

## 3. 新增选择子与谓词规则（host 大小写行为均已读源码确认）

| 选择子 | 谓词 | host 文本确认 |
|---|---|---|
| `BOMSET` | `bomSetCarriesText`：`trim().split(/\s+/)` ≥3 段且字段大写后不是 `QTY`，为 `PART` 或 `1..=16` 位 `[A-Z0-9_]` → true；两段清除式（`BOMSET 1 MATERIAL`）与 `QTY` → false | `parse_bomset_argument` 的 field `to_ascii_uppercase`，value `trim().to_string()`；host `bom_set`：`PART` 存 `row.part = part.to_string()`、额外列值存 `row.values.insert(..., text.to_string())`，均保留大小写 |
| `BOMINSERT` | `() => true` | `split_quoted_tokens` 取引号内/裸 part，host `part.to_string()` 原样存（`parts[0]` 不加大小写处理；仅 qty 解析 u64） |
| `BOMCOLUMN` | `leadingWord(argument) === 'ADD'`（只有 ADD 头部文本保留；DELETE 无文本保持大写规范形） | `header = parts[2..].join(" ")`，host `input.header.trim().to_string()` 原样存；key/action 由 host 大写 |
| `BOMDERIVED` | `leadingWord(argument) === 'ADD'`（DELETE 保持规范形） | `header = parts[2..len-1].join(" ")`，host 原样存 header；key/source 由 host 大写 |
| `BOMTEMPLATE` | `leadingWord(argument) === 'HEADER'`（`WIDTH`/`HEIGHT`/`RESET` false） | `HEADER` 的 `value` 为 `parts[2..].join(" ")`，host `template.headers[index] = input.value.trim().to_string()` 原样存；field/slot 大小写不敏感 |
| `BOMTEMPLATESAVE` / `BOMTEMPLATEAPPLY` / `BOMTEMPLATEDELETE` | `() => true`（模板名大小写敏感） | `bom_template_preset`：`name = input.name.trim()`，用 `preset.name == name` 精确比较（SAVE 查找更新、APPLY 查找、DELETE retain），故必须保留大小写 |
| `DRAWTITLE` | `() => true` | `DrawingTitleField::from_token` 按 `to_ascii_lowercase()` 匹配字段；`value = value.trim().to_string()` 原样写入 TEXT 实体 |
| `DRAWNOTE` | `() => true` | 坐标解析 f64；`LEADER` 用 `eq_ignore_ascii_case`；`input.text.trim()` 原样写入文本实体 |
| `GEOMTOL` / `SURFACEFINISH` / `HOLECALLOUT` | `() => true`（修复既有命令文本被整行大写的断点） | 坐标解析 f64；`LEADER` 用 `eq_ignore_ascii_case`；`input.text.trim()` 原样存（`annotation_text` 只校验长度/控制字符） |
| `DATUMPLANE` / `DATUMAXIS` | `hasThirdToken`：`trim()` 非空且按空白 split 后 ≥3 段（有 name）→ true；仅 `<axis> <offset>` → false | 会话 parser 轴 `to_ascii_uppercase`、offset 解析 f64、`name = parts[2..].join(" ")`；host `validate_name` 返回 `name.to_string()`，层名 `DATUM_<name>` 原样显示（存在性比较 `eq_ignore_ascii_case`） |
| `WELDPROFILE` | `() => true`（ADD/RENAME/DELETE 都含 profile 名字文本） | 会话 parser action/kind `to_ascii_uppercase`、名字 `parts[...].to_string()`；host `session.weld_profiles` 用 `entry.name == name` 精确比较/保留，故必须保留名字大小写 |
| 无文本命令（`WELDSYMBOL`/`STRUCTURALMEMBER`/`ENDCAP`/`GUSSET`/`WELDBEAD`/`ENDTRIM`/`FEATURE*`/`ROLLBACK`/`DRAFTCHECK`/`THICKEN`/`DRAWDIM`/`DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW`/`BALLOON`/`DATUMFEATURE`） | 不加白名单 | 只有数字/关键字，整行大写规范形即所求 |

已确认既有 `TOLERANCE` / `MLEADEREDIT TEXT` / `REVISION` 白名单未动，r197 之前的纸面符号文本命令与本轮新增
选择子互补覆盖。

## 4. 旧测试同步（`argument-bom.test.ts` 的 `ADMITTED` 断言）

| 输入 | 旧期望 | 新期望 | 原因 |
|---|---|---|---|
| `bomset 2 material Al` | `BOMSET 2 MATERIAL AL` | `BOMSET 2 MATERIAL Al` | 额外列值文本保留（值 `Al`） |
| `bomtemplatesave Template_A` | `BOMTEMPLATESAVE TEMPLATE_A` | `BOMTEMPLATESAVE Template_A` | 模板名大小写敏感 |
| `DRAWNOTE 10 20 Note` | `DRAWNOTE 10 20 NOTE` | `DRAWNOTE 10 20 Note` | 注释文本保留 |
| `DRAWNOTE 10 20 LEADER 1 2 Note` | `DRAWNOTE 10 20 LEADER 1 2 NOTE` | `DRAWNOTE 10 20 LEADER 1 2 Note` | 注释文本保留 |

其余 `ADMITTED` 行输入本身已是大写或命令不在新白名单（如 `BOMSORT qty`、`DRAWVIEW front`），期望不变。
全仓 grep `commandTextForHost` / 新增选择子文本断言，未发现其它受影响测试（`weldcutlist-export`、
`design-center`、`mleader-tool` 的源码契约测试只读 `command-text.ts`，不匹配新增行；新文件 315 行 ≤1000）。

## 5. 主控验证命令（本 lane 未运行，全部 NOT RUN）

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

门禁用退出码判断，不要用管道吞退出码。

## 6. 风险点

- 谓词只看 `split.argument`（已大写），因此 `BOMSET` 的字段形状/`leadingWord` 判断与大小写无关；保留或否只
  影响发往 host 的文本，准入结果不变。
- `BOMSET` 的两段清除式（`BOMSET 1 MATERIAL`）为 false，仍发大写规范形；三段的额外列值与 `PART` 文本保留
  原样。`BOMSET 1  MATERIAL x`（双空格空字段）本地语法仍拒绝，谓词不会挽救非法行。
- `BOMCOLUMN`/`BOMDERIVED` 的 `ADD` 保留整条尾（含动作词与键的键入大小写），host 对这二者做
  `to_ascii_uppercase`，无害；`DELETE` 仍发大写规范形。
- `DATUMPLANE`/`DATUMAXIS` 仅在 ≥3 段时保留整条尾（含轴词大小写）；host 轴词大小写不敏感，offset 为数字，
  无 name 时走大写规范形。
- `WELDPROFILE ADD` 保留整条尾后 `RECT`/`TUBE` 也保键入大小写，host `to_ascii_uppercase` 后匹配；
  RENAME/DELETE 的名字按精确匹配，保留大小写正是所需。
- `BOMTEMPLATESAVE` 等三个选择子的名字谓词一律 true：名字为单 token，非空/无空白/无控制字符仍由本地
  `isBomTemplatePresetArgument` 与 host 检查；两词名字从不被准入，不会因保留而放行。
- 本轮无 Rust/i18n 改动；`command-text.ts` 从 239 行增至 315 行（余量充足）。未运行任何测试/构建，
  结论均待主控验证；真实界面/截图 NOT VERIFIED。
