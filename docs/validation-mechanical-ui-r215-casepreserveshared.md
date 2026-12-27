# 验证记录：机械设计域第 215 轮 — shared 基座带文本/路径命令大小写保留（lane `casepreserveshared`）

分支：`solidworks/r215-casepreserveshared`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r215-casepreserveshared`，基于 main `5a93e1fb9`，
含第 214 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、`tsc`、门禁脚本与截图全部 NOT RUN**：只编辑了源码、测试与文档，所有验证由
主控统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未改 Rust、依赖/patch、schema/minor、命令 ID、
i18n、`command-domains.ts`；新增 8 个 `CASE_PRESERVING_ARGUMENTS` 谓词，均为前端转发层，
`splitCommandText` 仍返回整行大写规范形。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/commands/command-text.ts`（315 → 354 行） | 注释段补第 214/215 轮 shared 命令说明；`CASE_PRESERVING_ARGUMENTS` 新增 8 个选择子：`ACADINFO`、`HATCH`、`-HATCH`、`MLEADER`、`TEXT3D`、`SHAPE`、`MINSERT`、`VPLAYER` |
| `apps/desktop-ui/test/case-preserving-shared.test.ts`（新增 140 行） | 正/负例、`splitCommandText` 规范形、`admitCommandText` mechanical/cad2d（`TEXT3D` 按 concept 归属）端到端发出文本断言 |
| `apps/desktop-ui/test/argument-shared.test.ts`（316 → 326 行） | 第 214 轮端到端断言同步：`ACADINFO`/`MLEADER`/`TEXT3D` 的 accepted[0] 预期改为 tail 原样（旧→新见 §4） |
| `docs/validation-mechanical-ui-r215-casepreserveshared.md`（新增） | 本记录 |

所有改动/新增文件均 ≤1000 行；新增 TS 只用可剥离语法、相对导入带 `.ts`、无硬编码中文、无
`enum`/`namespace`/参数属性、无 `part<数字>` 命名。

## 2. 新增谓词（含 host 源码确认）

| 选择子 | 谓词 | 原因（host 实际处理） |
|---|---|---|
| `ACADINFO` | `() => true` | `session/commands/acadinfo_file.rs::parse_acadinfo_argument` 只对 `.json` 扩展名做 `eq_ignore_ascii_case`，整段 trim 后作为路径交给 `write_named_file(Path::new(&path))`；路径按原始大小写寻址（大小写敏感文件系统上大写会写错文件）。 |
| `HATCH` | `leadingWord(argument) === 'PATTERNFILE'` | `session/hatch_arguments.rs::parse_hatch_argument`：`PATTERNFILE` 走 `hatchedit.rs::parse_pattern_file_tokens`，path 与可选 name 均 `to_string()` 原样进入 `HatchPatternArgument::File`，path 再交 host 策略读文件；`PATTERN <name>` 用 `predefined_pattern` 大小写不敏感匹配内置表（纯常量），保持共享大写规范形。`argument` 来自 `splitCommandText`，已大写；`leadingWord` 仍统一 `toUpperCase()`，判断大小写不敏感。 |
| `-HATCH` | `leadingWord(argument) === 'PATTERNFILE'` | 与 `HATCH` 共用同一 parser/规则，仅 selector 不同。 |
| `MLEADER` | `() => true` | `session/commands/mleader.rs::parse_mleader_argument`：`STYLE <name>` 与 `CONTENT BLOCK <name>` 都以 `value.to_string()`/`name.to_string()` 保留原拼写；四坐标后的尾部文本 `rest.trim_start().to_string()` 原样存储；`STYLE`/`DOGLEG`/`DOGLEGANGLE`/`ATTACH`/`TEXTANGLE`/`ANGLE`/`CONTENT`/`MTEXT`/`TOLERANCE` 关键字用 `eq_ignore_ascii_case` 匹配，随键入小写发出无害。 |
| `TEXT3D` | `() => true` | `session/commands/text3d_grammar.rs::parse_text3d_argument`：font token 取 `rest[..font_end]` 后 `to_string()`，文本取 `rest[font_end..].trim()` 后 `to_string()`，内部空白与大小写保留；五个数字是语法 token。 |
| `SHAPE` | `() => true` | `session/commands/shape_block.rs::parse_shape_argument`：非全数字首 token 作为 `name` 以 `tokens[0].to_string()` 保留（全数字是 `u32` 代码，保留为 no-op）；`cad-app/src/app_drawing/shape.rs` 将 name-form 存为 `shape_name`，不解析/改写大小写。 |
| `MINSERT` | `() => true` | `session/commands/shape_block.rs::parse_minsert_argument`：首 token 以 `tokens[0].to_string()` 保留为 block 名；`cad-db` 的 `block_by_name`/`block_id_by_name` 先精确匹配、再 ASCII 大小写不敏感回退，块名拼写属用户数据；计数/坐标为数字。 |
| `VPLAYER` | `() => true` | `session/commands/paper_arguments.rs::parse_vplayer_argument`：token 以 `str::to_string()` 原样保留，操作词用 `to_ascii_uppercase` 匹配；`cad-app/src/app_layout_paper_name_is_a_layer.rs::resolve_vplayer_layer` 先 `layer_id_by_name` 精确匹配，再唯一 `eq_ignore_ascii_case` 回退（多个大小写近似层会 `vplayer.ambiguous_layer`），故层名大小写有语义。`?`/`REMOVEOVERRIDES`/`ALL`/索引保留为 no-op。 |

未加入谓词的 r214 shared 命令（已核对 Rust parser，只有关键字/数字或内置常量，无用户文本/路径）：
`-ARRAY`、`ARRAY`、`ARRAYCLASSIC`、`ALIGNSPACE`、`AUDIT`、`BASE`、`LIMITS`、`CAMERA`、`CENTERMARK`、
`CENTERLINE`、`CHAMFER`、`FILLET`、`JOIN`、`OFFSET`、`MIRROR`、`EXPLODE`、`CVPORT`、`ELEV`、`FSMODE`、
`MSTRETCH`、`VPSYNC`、`LAYFRZ`（只有视口索引）、`DIMSPACE`、`QDIM`、`DIST`、`PROTRACTOR`、`FLIP`、
`JULIAN`（日期纯语法）、`OVERKILL`、`WIPEOUT`、`TEXTMASK`、`TXT2MTXT`、`REFSET`、`REFCLOSE`。

## 3. 转发行为

- `commandTextForHost`：selector 用 `split.name`（大写规范形），tail 取原始 typed 文本首个分隔符后的
  全部内容（保留内部空白与大小写）；谓词为假或无空白时仍返回 `split.text` 全大写规范形。
- `CASE_PRESERVING_ARGUMENTS` 谓词接收的是 `split.argument`（已大写），因此不依赖原 tail 的大小写；
  `HATCH`/`-HATCH` 的 `leadingWord` 比较对它仍成立。
- `splitCommandText` 未改动：`acadinfo Report.Json` 仍为 `{name:'ACADINFO', argument:'REPORT.JSON',
  text:'ACADINFO REPORT.JSON'}`，`minsert MyBlock ...` 仍全大写。
- 保留后 host 关键字（`VPLAYER freeze`、`MLEADER STYLE`、`HATCH patternfile` 等）可能随键入小写发出；
  对应 host parser 全部用 `eq_ignore_ascii_case`/`to_ascii_uppercase` 匹配，行为不变。

## 4. 旧测试同步（旧 → 新）

`argument-shared.test.ts` 的 r214 端到端断言原统一期望
`` `${selector} ${accepted[0].trim().toUpperCase()}` ``；本轮对 tail 保留的 3 个 accepted[0] 同步为：

- `ACADINFO`：`ACADINFO /TMP/ACADINFO.JSON` → `ACADINFO /tmp/acadinfo.json`
- `MLEADER`：`MLEADER 0 0 10 2 NOTE` → `MLEADER 0 0 10 2 Note`
- `TEXT3D`：`TEXT3D 0 0 0 5 2 - HELLO` → `TEXT3D 0 0 0 5 2 - Hello`

其他 41 个选择子的 accepted[0] 都是大写本身或关键词/数字，预期不变（`-HATCH` 首 accepted 为
`PATTERN ANSI31`、`HATCH` 首 accepted 为 `pattern ansi31`，两者谓词为假，仍大写；`VPLAYER` 首
accepted 为 `?`，大小写无变化；`MINSERT`/`SHAPE` 首 accepted 本来全大写）。
全仓检索 `apps/desktop-ui/test` 未发现其他对 `ACADINFO`/`HATCH`/`MLEADER`/`TEXT3D`/`SHAPE`/
`MINSERT`/`VPLAYER` 断言 `admission.command` 的旧用例需要同步。

## 5. 主控验证命令

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py                    # 期望 11079
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

## 6. 风险点 / 未验证边界

- 本 lane 未运行任何构建/测试，所有 TS 编译、谓词矩阵、端到端准入与门禁结果 **NOT VERIFIED**，
  由主控执行 §5 命令确认。
- `MLEADER`/`TEXT3D`/`VPLAYER`/`MINSERT`/`SHAPE`/`ACADINFO` 采用整段 tail 保留，host 关键字也会保留
  键入大小写；host 解析器均为大小写不敏感关键字，但若未来出现大小写敏感的选项词需改为更细谓词。
- `HATCH PATTERNFILE` 的路径 token 由 host 按单 token 读取（不支持含空格路径，`parse_pattern_file_tokens`
  本身如此）；大小写保留不改变这一既有边界。`HATCH PATTERN` 仍走全大写规范形（内置表大小写不敏感）。
- `VPLAYER` 层名 host 先精确后唯一 ASCII 大小写不敏感回退，保留键入拼写可避免把 `Walls` 改成 `WALLS`
  后命中/歧义到另一图层。
- 新谓词只影响前端发出文本；host 仍负责全部语义拒绝、选择集、文档状态与事务写入。
- 未运行截图/视觉验证；本 lane 无 UI 布局或渲染改动。
