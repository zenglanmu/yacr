# 机械设计域能力复刻第 275 轮：`INTERFERENCECHECK` 新增可选 `IGNOREHIDDEN` 选项（lane `interferencehidden`，2026-12-28）

**验证状态：NOT RUN。** 本 lane 只编辑文件，未运行任何 `cargo test` / `cargo build` / `cargo check`、
`cargo clippy` / `cargo fmt`、`npm test` / `npm run build` / `tsc` 或截图；下列测试与门禁结果由主控在合并后运行并记录。

分支：`solidworks/r275-interferencehidden`；基线：`main` `5715d230c`（含前 274 轮）。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `crates/cad-app/src/command_payload.rs` | 1000→**1000 行**：`CommandPayload` 新增 `InterferenceCheck { ignore_hidden: bool }`（位于 `DraftCheck` 之后；枚举带 `#[rustfmt::skip]`）。为保持 1000 行上限，合并了两处既有 doc comment 行（`COLOR`、`IMAGEADJUST` 的换行注释），无行为变化 |
| `crates/cad-app/src/app_interference.rs` | 654→**710 行**：模块/函数文档补 `IGNOREHIDDEN` 语义；新增 `selection_error(count)`（旧 `interference.selection` 文案）与 `reference_is_hidden(...)`；`interference_check` 接受 `CommandPayload::None`（裸命令→`ignore_hidden=false`）或 `CommandPayload::InterferenceCheck { ignore_hidden }`，其它 payload 仍 `interference.invalid_payload` 且旧文案不变 |
| `crates/cad-ui-core/src/session/commands/argument_table.rs` | 612→615：新增 `INTERFERENCECHECK_SELECTOR` 并加入 `ARGUMENT_SELECTORS` |
| `crates/cad-ui-core/src/session/commands.rs` | 277→278：re-export `INTERFERENCECHECK_SELECTOR` |
| `crates/cad-ui-core/src/session/point_style/argument_command.rs` | 563→566：argument dispatch 新 arm → `interferencecheck_argument` |
| `crates/cad-ui-core/src/session/drawing_arguments/interference_argument.rs` | 新文件 **44 行**：`parse_interference_hidden_argument`（仅一个大小写不敏感 `IGNOREHIDDEN`，其它/重复/多个 token → `interference.argument`）与 `CadSession::interferencecheck_argument`（dispatch `CommandPayload::InterferenceCheck { ignore_hidden: true }`） |
| `crates/cad-ui-core/src/session/drawing_arguments.rs` | 64→66：`mod interference_argument;` + `pub(crate) use ...parse_interference_hidden_argument` |
| `crates/cad-ui-core/src/session/tests/tests_commands/interference_arguments.rs` | 新文件 **130 行**：3 项解析/路由测试 |
| `crates/cad-ui-core/src/session/tests/tests_commands.rs` | 131→132：注册 `mod interference_arguments;` |
| `crates/cad-app/src/tests/drawing/interference.rs` | 810→810：11 处 `CommandPayload::None` → `CommandPayload::InterferenceCheck { ignore_hidden: false }`（断言逐字不变） |
| `crates/cad-app/src/tests/drawing/interference_multi.rs` | 609→609：11 处同上（断言逐字不变） |
| `crates/cad-app/src/tests/drawing/interference_ignore_hidden.rs` | 新文件 **497 行**：8 项 host 契约测试 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 748→750：注册 `mod interference_ignore_hidden;` |
| `crates/cad-cli-tools/tests/interference_check.rs` | 477→481：2 处 `CommandPayload::None` → `CommandPayload::InterferenceCheck { ignore_hidden: false }`（断言逐字不变） |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 仅更新既有 `mechanical.item.interference.hint` 文案（补 `IGNOREHIDDEN`、隐藏定义、过滤后 2..=8、裸命令旧行为不变）；键数保持 **11121** |
| `apps/desktop-ui/src/commands/argument-interference-grammar.ts` | 新文件 **17 行**：`isInterferenceCheckArgument`（仅一个大小写不敏感 `IGNOREHIDDEN`） |
| `apps/desktop-ui/src/commands/argument-commands.ts` | 530→538：import + `ARGUMENT_COMMANDS.INTERFERENCECHECK`（追加在表尾） |
| 前端既有 6 个测试 | `zoom-argument`/`point-display-sysvar`/`zoom-window-previous` 的 `Object.keys(ARGUMENT_COMMANDS)` deepEqual 列表末尾追加 `"INTERFERENCECHECK"`；`table-list-exports`/`design-table-import-command`/`revision-table-export` 的 `length 327→328`、`.at(-1) 'WELDSYMBOL'→'INTERFERENCECHECK'` |
| `apps/desktop-ui/test/mechanical-interference-ignore-hidden.test.ts` | 新文件 **94 行**：3 项前端准入/文案测试 |
| `AGENTS.md` | `INTERFERENCECHECK` 句改为 `INTERFERENCECHECK [IGNOREHIDDEN]`，写明隐藏定义、旧错误优先、过滤后 2–8、裸命令逐字不变、只读 |
| `docs/validation-mechanical-ui-r275-interferencehidden.md` | 本文件（NOT RUN） |

无新命令 ID、schema/minor、插件、依赖；i18n 键数保持 11121。

## 2. payload / 语法 / 隐藏规则 / 过滤顺序

- **payload**：新增 `CommandPayload::InterferenceCheck { ignore_hidden: bool }`。裸命令行（`CadSession::dispatch_command`）仍派发 `CommandPayload::None`，host 将其解释为 `ignore_hidden=false`（旧行为逐字不变）；`INTERFERENCECHECK IGNOREHIDDEN` 派发 `{ ignore_hidden: true }`；其它 payload（如 `Points`）仍 `interference.invalid_payload`，文案保持 `"INTERFERENCECHECK takes no payload; select 2 to 8 bodies/meshes"` 不变。
- **语法**：`INTERFERENCECHECK [IGNOREHIDDEN]`；关键字大小写不敏感、仅一个 token；空参数不进入 parser（bare 走 name-only 路径）；未知 token、额外 token、重复 `IGNOREHIDDEN`、`IGNOREHIDDENX` 等 → 稳定错误 `interference.argument: INTERFERENCECHECK takes an optional IGNOREHIDDEN keyword; got <原行>`，在任何 IPC/写入之前拒绝。前端 `admitCommandText` 同步：`INTERFERENCECHECK` bare / `IGNOREHIDDEN`（任意大小写/空白）admitted，非法尾部 `unsupported` + `command.unsupported`。
- **隐藏定义（host）**：对已校验的 body/mesh 行，`drawing.layer(entity.layer).is_some_and(|l| !l.visible)`（图纸图层表不可见）**或** `session.hidden_entities.contains(&SelectionRef { document, entity, instance: default, sub_element: None })`（会话 `HIDEOBJECTS`/`ISOLATEOBJECTS` 隐藏集）。临时图层覆盖（`layer_overrides`）与装配组件隐藏**不在**本命令声明范围。
- **过滤顺序**：
  - **裸（`ignore_hidden=false`）**：逐字旧流程——自动收集（Model 顶层 `Body3d`/`Mesh`，entity id 升序，不过滤隐藏）→ 先做 `2..=8` 数量校验 → 取 drawing → 逐引用校验（foreign_document → not_addressable → missing → not_solid）→ same_entity → 报告。
  - **`IGNOREHIDDEN`（`ignore_hidden=true`）**：自动收集（同旧，排序）或显式选择（保持 pick 顺序）→ **先**逐引用执行全部旧校验（foreign/not_addressable/missing/not_solid，隐藏的非 body 仍按旧错误优先）→ 对通过校验的行按上述隐藏定义跳过 → 对剩余行检查 `2..=8`（`got N` 为过滤后数量，N=0/1 或 >8 均 `interference.selection`）→ same_entity → 仅基于剩余可见行输出 `interference.bounds`/`interference.none`/`interference.volume`/`interference.candidate` 等诊断与 `objects`（诊断文案不加 ignore 字样，旧格式不变）。
  - 自动收集无可见行/1 行：`interference.selection` `got 0`/`got 1`；显式 1 可见 + 1 隐藏：`got 1`、零写入；9 选中含 2 隐藏 → 过滤后 7 成功，9 全可见仍 `got 9`。
- **只读**：不写 drawing、不建临时实体、不改 revision、不增撤销；`changes=None`、`measurement=None`、`point_report=None`；精确布尔预算/候选规则不变。

## 3. 测试矩阵

**`cad-app/src/tests/drawing/interference_ignore_hidden.rs`（8 项）**

1. `auto_bare_keeps_hidden_layer_rows_and_ignorehidden_skips_them`：层 0 可见体 10/20、层 1 隐藏体 30；空选裸命令检查 `objects=[10,20,30]`、诊断 `bounds×3 + volume×3`；空选 `IGNOREHIDDEN` → `objects=[10,20]`、诊断与显式 `[10,20]` 的裸报告逐条相等。
2. `auto_ignorehidden_with_one_visible_body_is_the_old_arity_refusal`：1 可见 + 1 隐藏层 → `interference.selection` 含 `got 1`、revision/undo 不变、内核零调用；同 drawing 裸命令仍成功检查 2 个。
3. `auto_ignorehidden_skips_session_hidden_entities`：`hidden_entities` 隐藏体 30；空选裸命令仍 `[10,20,30]`，`IGNOREHIDDEN` → `[10,20]`；显式 `[30,20,10]` + `IGNOREHIDDEN` → `[20,10]`（保持 pick 顺序）。
4. `explicit_bare_keeps_all_three_and_ignorehidden_filters_the_hidden_row`：显式 `[20,10,30]` 裸命令 `objects=[20,10,30]`；`IGNOREHIDDEN` → `[20,10]`，诊断 `bounds×2 + volume×2`。
5. `explicit_one_visible_and_one_hidden_is_arity_refused_after_filtering`：显式 `[10,30]`（30 隐藏层）`IGNOREHIDDEN` → `interference.selection got 1`、零写入/零内核；裸命令同选择成功 `[10,30]`。
6. `hidden_non_body_and_bad_references_keep_the_old_errors_with_ignorehidden`：隐藏层 LINE 40 → `not_solid`（过滤前校验）；foreign/missing/not_addressable 引用 → 对应旧错误；均零写入、零内核调用。
7. `the_arity_limit_is_checked_on_the_filtered_rows`：9 选中（17/18 隐藏层）裸 → `got 9`；`IGNOREHIDDEN` → `[10..16]` 7 行、7 条 bounds、`changes=None`。
8. `ignorehidden_writes_nothing_and_adds_no_undo_entry`：显式 `[10,20,30]`（30 隐藏层）`IGNOREHIDDEN` → `[10,20]`；`changes/measurement/point_report` 全 None、revision/undo/实体数/层数不变、内核调用恰为 1 次 `Boolean Intersect` + 1 次 `Mass { density: 1.0 }`（仅剩一对重叠）。

**`cad-ui-core/.../tests_commands/interference_arguments.rs`（3 项）**

1. `interference_check_accepts_only_the_optional_ignorehidden_keyword`：`normalize_command` 大小写；`ARGUMENT_SELECTORS` 含该 selector；bare `typed_command_argument` 为 None；`IGNOREHIDDEN` 大小写/空白；parser 接受 4 种写法，拒绝空/`X`/多 token/重复/拼接/`SHOWHIDDEN` 并断言 `interference.argument` 前缀；payload 两种 bool 字段值。
2. `every_other_interference_argument_is_refused_before_dispatch`：5 条非法尾部经 `session.command` 拒绝且 `text` 以旧行结尾 `got <原行>`。
3. `interference_ignorehidden_reaches_the_host_handler`：合法大小写两行不返回 `interference.argument`/`interference.invalid_payload`/`unsupported CAD command`（空会话文档拒绝不算语法拒绝）。

**前端 `mechanical-interference-ignore-hidden.test.ts`（3 项）**

1. `ARGUMENT_COMMANDS.INTERFERENCECHECK` 存在、`requiresArgument===undefined`、接受 4 种 `IGNOREHIDDEN` 写法、拒绝 6 种非法（空/`X`/`SHOWHIDDEN`/多 token/重复/拼接）。
2. `admitCommandText` bare admitted；3 种大小写/空白 `INTERFERENCECHECK IGNOREHIDDEN` admitted 且 command 规范化为大写；4 条非法行 `unsupported` + `command.unsupported`。
3. zh/en 字典均 11121 键；hint 含 `IGNOREHIDDEN`/`hidden_entities`/`interference.selection`/`INTERFERENCECHECK`，zh 含“层不可见”“旧行为不变”，en 含 "layer is not visible"/"keeps its old behavior"。

## 4. 旧测试同步（逐个旧 → 新）

1. `cad-app/src/tests/drawing/interference.rs`（11 处）：旧 `payload: CommandPayload::None`（裸检查）→ 新 `CommandPayload::InterferenceCheck { ignore_hidden: false }`；其中 `the_check_refuses_bad_selections_and_a_payload` 末尾的非法 payload 用例仍为 `CommandPayload::Points(vec![])` 不改。所有断言/消息/对象列表逐字不变。
2. `cad-app/src/tests/drawing/interference_multi.rs`（11 处）：同上替换，断言逐字不变。
3. `cad-cli-tools/tests/interference_check.rs`（2 处，`check`/`check_empty_selection`）：`CommandPayload::None` → `CommandPayload::InterferenceCheck { ignore_hidden: false }`（多行排版），断言不变。
4. `apps/desktop-ui/test/zoom-argument.test.ts`、`point-display-sysvar.test.ts`、`zoom-window-previous.test.ts`：`Object.keys(ARGUMENT_COMMANDS)` 期望列表末尾由 `..., "WELDSYMBOL"]` → `..., "WELDSYMBOL", "INTERFERENCECHECK"]`（新增表尾行）。
5. `apps/desktop-ui/test/table-list-exports.test.ts`、`design-table-import-command.test.ts`、`revision-table-export.test.ts`：`Object.keys(ARGUMENT_COMMANDS).length` 327→**328**；`.at(-1)` `'WELDSYMBOL'`→`'INTERFERENCECHECK'`。
6. `crates/cad-ui-core/i18n/zh-CN.json`/`en.json` 的 `mechanical.item.interference.hint`：仅追加 `IGNOREHIDDEN` 说明；键数 11121 不变；`domain-pending-copy.test.ts` 的旧关键词断言仍全部满足（原文保留）。

## 5. 主控验证命令

```bash
cargo test -p cad-app --lib interference
cargo test -p cad-ui-core --lib interference
cargo check -p cad-app -p cad-ui-core --all-targets --locked
# 10-crate clippy（按主控既定 crate 列表）
# cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
# 门禁：check-file-size / check-i18n / check-architecture / check-command-docs 等
cargo test -p cad-cli-tools --test interference_check
```

以上均 **NOT RUN**（本 lane 未运行任何构建/测试/截图命令）。

## 6. 风险点

- **裸路径兼容**：host 同时接受 `CommandPayload::None`（裸命令行实际派发）与 `{ ignore_hidden: false }`；若主控希望彻底移除 `None` 接受，需要同时改 session 的 bare 派发（本轮为保证裸命令逐字不变未改）。
- **显式选择校验先于过滤**：`IGNOREHIDDEN` 下隐藏的 LINE/缺实体/foreign 引用仍按旧顺序报错（与 lead 规则一致）；而“1 个可见 + 1 个隐藏”因校验通过后过滤才变成 `interference.selection got 1`。显式选择不做 Model 空间检查（沿用旧规则）；若将来要求显式 Paper 体也拒绝，是行为变更需另立轮次。
- **隐藏定义范围**：只认图层表 `Layer.visible` 与会话 `hidden_entities`；临时层覆盖 `layer_overrides`（LAYISO/LAYERP 等）与装配组件可见性不参与；图纸复制层体/网格在 Model 空间仍会被自动收集（与旧自动收集一致）。
- **前端键表顺序**：`INTERFERENCECHECK` 追加在 `ARGUMENT_COMMANDS` 最后，改变了 `.at(-1)` 期望（6 个前端测试已同步）；如主控后续追加新 argument 行，这些 pin 需再次同步。
- **command_payload.rs 行数**：以合并两处注释换行保持 1000 行；若主控 `cargo fmt` 对非 `#[rustfmt::skip]` 区域重排不影响该枚举，但新增变体若再加行会突破门禁。
- 未运行编译：手写 payload 变体、新测试的字段/类型（如 `InstancePath(vec![EntityId(1)])`、`Call::Mass { density }`、`CommandOutcome` 导入）需主控 `cargo check --all-targets` 与 `npm test`（tsc）验证。

## 主控验证修正（2026-12-29）

- 主控修复：`interference_argument.rs` `interferencecheck_argument` 改 `pub(crate)`（被 `point_style/argument_command.rs` 调用）；`app_drawing_note.rs` CIRCLE 边框椭圆改用边框矩形 `box_width=right-left`/`box_height=top-bottom` 计算长半轴与 ratio（原误用不含 padding 的文字 width）；`interference_ignore_hidden.rs` 两体过滤诊断期望改为 2 bounds + 1 volume；前端旧断言同步（Note 面板调用 11 参含 `borderShape`、`setBorderShape(next)`；interference 键数 11121→11122）；`snap_grid` argument selector 期望列表补 `INTERFERENCECHECK`；`cargo fmt --all`。
- 主控验证：`cad-app --lib interference` 28 passed、`cad-ui-core --lib interference` 3、`cad-app --lib drawnote` 44、`cad-ui-core --lib note` 28、`cad-app --lib` 5579 / 3 ignored、`cad-ui-core --lib` 1653 / 1 ignored、10-crate clippy、fmt、`npm test` 6825 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11122、file-size 7554、architecture 42）通过。
