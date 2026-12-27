# 验证记录：机械设计域第 164 轮 — `SHEETFORMAT <格式> ALL` 对全部图纸应用格式迁移/清理（`sheetformatall`）

分支：`solidworks/r164-sheetformatall`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r164-sheetformatall`，基于 main
`bd43ae364`，含第 163 轮全部工作）。

**本 lane 的编译、测试、check、clippy、前端测试/构建/tsc、截图与门禁脚本全部
NOT RUN**：只编辑了源码、测试、文档，所有验证由主控统一运行。运行事实全部
NOT VERIFIED。编辑时仅用 `rustfmt --edition 2021` 对改动的 Rust 文件做了本地格式化
（不是 `cargo fmt --all -- --check` 门禁，门禁仍 NOT RUN）。

## 范围与文件清单

- `crates/cad-app/src/command_payload.rs`（保持恰好 **1000 行**）：`SheetFormat` 文档注释
  更新为同时说明 `SHEETFORMAT <fmt> ALL`；新增 `SheetFormatAll(crate::SheetFormat)` 变体，
  与既有 `SheetFormat` 合并在同一物理行，净增 0 行。
- `crates/cad-app/src/app_drawing_sheet/sheet_format.rs`（722 行）：新增模块文档、每布局规划
  helper `plan_layout_sheet_format`、`sheet_format()` 对 `SheetFormatAll` 的分派与
  `sheet_format_all()`；单布局路径 `SheetFormat(format)` 的逻辑逐字保留（仅
  `drawing.sheet_format_payload` 文案追加 `[ALL]`，旧子串保留）。
- `crates/cad-ui-core/src/session/drawing_arguments/sheet_format_argument.rs`（87 行）：
  `parse_required_sheet_format_argument` 解析 `SHEETFORMAT <fmt> [ALL]`，返回
  `(SheetFormat, bool)`；`required_sheet_format_argument` 分派 `SheetFormat` /
  `SheetFormatAll`；`parse_sheet_format_argument`（`MAKEDRAWING`/`NEWSHEET`）逐字不变。
- `crates/cad-ui-core/src/session/tests/tests_commands/sheet_format_arguments.rs`（同步旧断言、
  新增 ALL 语法/分派/拒绝用例）。
- `crates/cad-app/src/tests/drawing/sheet_format_all.rs`（新，893 行）：
  `sheet_format_all` 迁移/混合/unchanged/缺框拒绝/同格式清理 5 项。
- `crates/cad-app/src/tests/drawing/sheet_format_all_context.rs`（新，224 行）：
  单 token 仅活动图纸、Model 活动空间、空布局拒绝、MAKEDRAWING+NEWSHEET 视口保持 4 项。
- `crates/cad-app/src/tests/drawing/mod.rs`：注册两个新测试模块。
- `apps/desktop-ui/src/commands/argument-drawing-sheet-grammar.ts`：
  `SHEETFORMAT` 独立 parse（1 token 或 `<fmt> ALL`，ALL 大小写不敏感）；
  `MAKEDRAWING`/`NEWSHEET` 仍只接受 1 token（不接 ALL）。
- `apps/desktop-ui/src/commands/catalog.ts`：仅注释更新为 `SHEETFORMAT <fmt> [ALL]`。
- `apps/desktop-ui/test/drawing-sheet-format.test.ts`：新增 `A3 ALL`/`a3 all`/`A2 aLl`/`a0 ALL`
  接受，`ALL` 单独、`A3 ALL X`、`A3 ALL ALL`、`ALL A3`、`A4 ALLX` 拒绝，
  `MAKEDRAWING`/`NEWSHEET` 拒绝 `A3 ALL`/`ALL`；`A4 X` 仍拒绝（未放宽）。
- 本文档。
- **未改**：依赖/patch、schema/`FORMAT_MINOR`/命令 ID、i18n 键、插件、其它面板、
  `frame.rs`/assembly/hole/detail/EXTRUDECUT、`SheetList` 面板（仍只发单 token）、
  `command_id/ids.rs` 与 `argument_table.rs` 的旧注释（不在本 lane 文件清单内，仅文档性）。

> 任务下发时假设 `SHEETFORMAT` 不在前端 `ARGUMENT_COMMANDS`；实际
> `apps/desktop-ui/src/commands/argument-drawing-sheet-grammar.ts` 有该行且只接受 1 token，
> 经主控追加授权后本 lane 同步了前端语法与测试（见上），使桌面命令行 `SHEETFORMAT A3 ALL`
> 能通过本地准入进入宿主。

## 1. 语法与载荷

- `SHEETFORMAT <A4|A3|A2|A1|A0>`（1 token，既有）：逐字保留，解析为
  `CommandPayload::SheetFormat(format)`，仅作用于活动图纸。
- `SHEETFORMAT <A4|A3|A2|A1|A0> ALL`（2 tokens）：第二个 token 用
  `eq_ignore_ascii_case("ALL")`（大小写不敏感），解析为
  `CommandPayload::SheetFormatAll(format)`。格式 token 仍用 `SheetFormat::parse`
  （大小写不敏感）。首 token 非法格式 + ALL 仍拒绝。
- 语法错误（沿用 `drawing.sheet_format:` 单字符串拒绝、`refuse_argument` 路径）：
  无格式、非法格式、第二 token 非 `ALL`、多 token（`A3 ALL X`、`A3 ALL ALL`、`ALL A3`）→
  `drawing.sheet_format: SHEETFORMAT takes a sheet format A4, A3, A2, A1 or A0 [ALL]; got <text>`。
  `A4 X`/`A3 FOO` 仍拒绝。
- `MAKEDRAWING`/`NEWSHEET` 只调用 `parse_sheet_format_argument`（1 token），
  `NEWSHEET A3 ALL`、`MAKEDRAWING A3 ALL` 仍拒绝（文案不变：`takes an optional sheet format
  A4, A3, A2, A1 or A0; got ...`）。
- 裸 `SHEETFORMAT` 仍走 name-only（`typed_command_argument` 返回 None），宿主 payload
  `None` 以 `drawing.sheet_format_payload` 拒绝；文案更新为
  `SHEETFORMAT takes a required sheet format A4, A3, A2, A1 or A0 [ALL]`（旧子串保留）。
- 会话层：`required_sheet_format_argument` 按解析结果的 bool 分别 dispatch
  `CommandPayload::SheetFormat(format)` / `CommandPayload::SheetFormatAll(format)`。
  `dispatch_typed_argument` 与 `ARGUMENT_SELECTORS` 选择器不变（无新命令 ID/前端别名）。
- 前端 `SHEETFORMAT.parse`：`isSheetFormatCommandArgument` 接受 1 token A 系列，或 2 tokens
  A 系列 + `ALL`（大小写不敏感）；`MAKEDRAWING`/`NEWSHEET` 继续用 `isSheetFormatArgument`
  （1 token）。`catalog.ts` 仅注释更新；i18n 无 SHEETFORMAT 语法/提示键，未改（键集不变）。

## 2. 宿主 `SHEETFORMAT <fmt> ALL` 语义

`sheet_format()` 匹配 `SheetFormatAll(format)` 后直接进入 `sheet_format_all`，不读
`session.active_space`、不切换活动空间；`SheetFormat(format)` 仍走既有单布局路径
（既有测试全部保留）。

- 布局枚举：`drawing.layouts()`（`BTreeMap<LayoutId, Layout>` 的值迭代）取全部 layout id，
  再 `sort_by_key(|layout| layout.0)` 明确按 `LayoutId` 升序。
- 空布局：没有任何 layout 的文档（`drawing.layouts()` 为空）→ `drawing.no_sheet`
  拒绝（`SHEETFORMAT ALL needs at least one drawing layout; this document has none`），
  零写入、revision 不变、无 undo。
- **任一布局无标准图框即整命令拒绝**：对每个 layout 调用 `current_sheet_format(&drawing,
  layout)`；任一为 `None` → 在任何写入/ID 分配之前返回 `drawing.sheet_frame_missing`，
  消息 `SHEETFORMAT ALL: layout {id} has no standard frame; no layout was changed`
  （含 layout 标识）；零写入、revision 不变、undo 为 0，其它可迁移布局也不被部分写入。
- 待迁移判定：`current != target || !sheet_format_is_clean(&drawing, layout, target)`
  （复用 r162 干净判定：70 条标准模板线中仅目标 14 条各 1 条、标题在标准锚点上 0/1 条
  且在目标锚点）。**干净且 `current == target` 的布局跳过**（不计入迁移/清理数）。
- 逐布局迁移（与 r162 单布局规则一致，每布局独立计算源格式）：
  - 源格式：该布局自己的 `current_sheet_format`（A4→A2、A3→A2、同格式脏→同格式清理等）；
    `old_width = current.width()`、`new_width = target.width()`。
  - 模板线：删除该布局 layer 0 paper-space 中匹配全部 5 格式 × 14 = 70 条标准模板线段的
    所有 LINE（`paper_line` 过滤只看 `SpaceId::Paper(layout)` + `LayerId(0)`）；
    非模板自定义 layer 0 paper 线、其它图层、Model 空间线不动。
  - 标题：每字段（Title/Sheet/Scale）源优先级 = 旧锚点第一条 → 目标锚点第一条 →
    任一标准锚点第一条；源移动到目标锚点（仅位置变化才记 moved/update）；同字段其余
    标准锚点陈旧 text 删除；无标准锚点文本的字段不动；拖离标准锚点的文本忽略。
  - 插入：该布局目标格式 14 条模板线（order 0–13，layer 0，paper space 该布局）。
  - 视图/视口/自定义实体坐标不变（测试覆盖 MAKEDRAWING+NEWSHEET 视口保持）。
- **事务与撤销**：先在原图副本上为所有待迁移布局规划（删/移/插），全部成功后再在
  `candidate` 上开**一个** `begin_drawing_transaction("sheetformat", next_transaction_id())`：
  依次 delete 全部、update 全部 moved、insert 全部新线，一次 commit；`scope.header()`
  标脏以持久化新实体 id 水位。一个 `DrawingUndoRecord { label: "sheetformat", patches }`
  （`layout_patches` 空，布局表不变），一次 `publish_candidate` → **所有布局共用一个
  revision、一步 undo**，undo 恢复全部布局的旧模板线/旧标题/缺边/叠加/旧实体数。
- 活动空间/活动图纸：`sheet_format_all` 不接收 `session`，既不要求活动空间为
  `SpaceId::Paper(_)`（活动空间为 Model 也能执行），也不改 `session.active_space`。
- outcome：
  - 全部布局干净且已是目标 → `CommandOutcome { objects: [], changes: None }` +
    诊断 `drawing.sheet_format_unchanged`，消息
    `SHEETFORMAT ALL: all {N} layout(s) are already {FORMAT}`；零写入、revision 不变、
    无 undo；重复执行仍 unchanged。
  - 有迁移/清理 → `objects` = 全部新插入模板线 id（按布局升序，各布局内 template 顺序
    0–13）再全部 moved 标题 id（按布局升序）；`changes: Some(...)`；诊断仅**一条**
    `drawing.sheet_format`，消息：
    `SHEETFORMAT {target} ALL: migrated {migrated} of {total} layout(s) to {target}
    ({inserted} border, view-frame and title-block lines replaced, {moved} title text rows
    moved; layout {id} {from} -> {target}; ...); existing views and viewports keep their
    coordinates`（`migrated` = 被迁移/清理的布局数，跳过的不列出；每条详情按 layout id
    升序）。
- 单布局 `SHEETFORMAT <fmt>`：活动空间必须为 Paper；`current_sheet_format` None →
  `drawing.sheet_frame_missing`；干净且同格式 → `drawing.sheet_format_unchanged` 消息
  `SHEETFORMAT: layout {n} is already {FORMAT}`；否则迁移并输出既有
  `drawing.sheet_format` 消息（计数/对象/undo/诊断逐字不变）。

## 3. 测试

新增 `crates/cad-app/src/tests/drawing/sheet_format_all.rs`（5 项）：

1. `all_migrates_two_layouts_to_a2_and_one_undo_restores_both`：A4+A3 两布局（各含自定义
   layer0 线、layer1 线、Model 线、3 条标题）→ `ALL A2`：各 14 条 A2 模板线无旧残留、
   自定义/其它层/Model 保持、标题移到 A2 锚点、旧锚点清空、`sheet_size=(594,420)`、
   `active_space` 不变；`objects=34`（28 线 + 6 moved）、revision +1、undo +1、单条诊断
   汇总计数；一步 undo 恢复两布局旧框/旧标题/实体数、revision +2、undo 深度恢复。
2. `all_migrates_partial_and_dirty_layouts_and_skips_the_clean_target_layout`：干净 A4（跳过）
   + 缺底边 A3（识别 A3、迁移到 A4）+ A4 叠加 A3（识别 A4、同格式清理）；断言
   `migrated 2 of 3`、`objects=31`（28 线 + 3 moved）、诊断不含 `layout 1 `、跳过布局
   线与标题逐项不变、陈旧 A3 标题删除、A3 锚点清空；undo 恢复缺边 A3（13 线）与叠加布局
   （28 线 + 6 text）。
3. `all_clean_target_layouts_are_unchanged_with_zero_writes_and_idempotent`：两 A4 干净布局
   `ALL A4` 两次均 `drawing.sheet_format_unchanged`、消息含 `all 2 layout(s) are already A4`、
   `changes None`、objects 空、revision/undo/实体数不变。
4. `all_refuses_every_layout_when_one_layout_has_no_standard_frame`：布局 1 为干净 A4，
   布局 2 只有标题栏 6 条模板线 + 自定义线（无边框 → `current_sheet_format None`）；
   `ALL A2` 返回 `drawing.sheet_frame_missing`、消息含 `layout 2 has no standard frame`；
   revision/undo/实体数不变，布局 1 帧与标题未被部分写入，布局 2 保持 7 线。
5. `all_cleans_a_same_format_overlay_and_a_second_run_is_unchanged`：单布局 A4+A3 叠加 + 两套
   标题，目标 A4 `ALL` 清理为 14 线/3 标题（`objects=14`、`0 title text rows moved`、
   entity count 34→17）、A3 标题删除；再次 `ALL A4` unchanged 零写入；undo 恢复 28 线+6 text。

新增 `crates/cad-app/src/tests/drawing/sheet_format_all_context.rs`（4 项）：

6. `single_format_sheetformat_still_targets_only_the_active_layout`：多布局 A4(A4 活动)+A3，
   单 token `SHEETFORMAT A2` 仅迁移活动布局（`objects=14`、消息含 `on layout 1`），
   非活动布局 A3 线与格式不变，活动空间不变。
7. `all_runs_without_an_active_paper_sheet_and_leaves_model_space_active`：活动空间设为
   `SpaceId::Model`，`ALL A2` 仍迁移两布局（`objects=28`）、活动空间保持 Model；
   undo 恢复两布局且活动空间仍 Model。
8. `all_refuses_a_document_with_no_layout_without_writing`：无布局文档（仅 layer 0）→
   `drawing.no_sheet`、消息含 `at least one drawing layout`、零写入。
9. `all_migrates_makedrawing_sheets_and_keeps_every_viewport`：`MAKEDRAWING A4` +
   `NEWSHEET A3` 两图纸各带 1 个视口 → `ALL A2`：两布局迁移（`objects=34`，含 6 moved
   默认标题）、视口 clip 坐标不变、标题值字段保持、默认标题移到 A2 锚点、活动图纸仍为
   第二张（不切换）；undo 恢复 A4/A3 模板、视口与活动图纸。

`crates/cad-ui-core/src/session/tests/tests_commands/sheet_format_arguments.rs` 同步/新增：

- `parse_required_sheet_format_argument` 返回 `(format, bool)`：旧单 token 断言改为
  `Ok((expected, false))`；新增 `A4 ALL`/`a3 all`/`A3 All`/` A2  aLl `/`A1 ALL`/`a0 all`
  → `Ok((expected, true))`。
- 拒绝集合新增/保留：`""`、`A5`、`A4 X`、`A`、`A40`、`A4,A3`、`a4 a3`、`ALL`、`A3 FOO`、
  `A3 ALL X`、`A3 ALL ALL`、`ALL A3`、`A4 ALLX`；断言错误前缀 `drawing.sheet_format:`、
  含 `SHEETFORMAT takes a sheet format A4, A3, A2, A1 or A0 [ALL];`、不含 `optional`、
  以 `got {text}` 结尾。
- `typed_command_argument("SHEETFORMAT A3 ALL")` → `Some(("SHEETFORMAT", "A3 ALL"))`，
  小写同理；裸 `SHEETFORMAT` 仍 None。
- `MAKEDRAWING`/`NEWSHEET` 拒绝列表新增 `A3 ALL`、`ALL`（不接 ALL）。
- 会话分派循环新增 `A2 ALL`/`a3 all`/` A1  ALL `；拒绝循环新增 `A9 ALL`、`A3 FOO`、`ALL`、
  `A3 ALL X`（均 `drawing.sheet_format:`）。

前端 `apps/desktop-ui/test/drawing-sheet-format.test.ts`：沿用 `ARGUMENT_COMMANDS` 快照测试，
新增 ALL 接受/拒绝与 `MAKEDRAWING`/`NEWSHEET` 不接 ALL 的断言；`SHEETFORMAT` 仍只
mechanical 域、catalog 单行、i18n 标签未变。

既有 `sheet_format.rs` / `sheet_format_partial.rs` / `sheet_format_overlap.rs` /
`sheet_format_clean.rs` / `sheet_format_clean_titles.rs` / `sheet_size_borders.rs` /
`sheet_numbers.rs` / `drawing_sheet.rs` / `multisheet.rs` 测试断言未改（单布局行为不变；
`drawing.sheet_format_payload` 旧子串仍包含）。

## 4. 边界与风险

- `SHEETFORMAT <fmt> ALL` 不依赖活动空间/活动图纸；单 token `SHEETFORMAT <fmt>` 仍只作用于
  活动 paper 图纸且要求活动空间为 Paper。
- 一布局判定失败（无标准图框/歧义/空文档无布局）→ 整命令拒绝，任何布局都不写入。
- 全部布局干净且已是目标 → `drawing.sheet_format_unchanged` 零写入；部分脏 → 只迁移/清理
  脏的或非目标布局，干净目标布局跳过。
- 同格式清理（如 A4 叠加 A3、缺边、重复/错位标题）走同一迁移规则，幂等。
- 活动空间/活动图纸在 `ALL` 下不变；视图、视口、自定义实体坐标不变。
- 标题迁移源仍按布局各自 `current` 的宽度；源不存在时不移动/不删除/不发明文本。
- 布局顺序按 `LayoutId` 升序；诊断/objects 顺序固定，测试按此断言。
- 边界（沿用 r162）：与 70 条模板坐标完全相同的手绘 layer 0 paper 线仍被视为模板线删除；
  标题文本匹配不限图层；已拖离标准锚点的文本不参与迁移。
- 无新诊断码（沿用 `drawing.sheet_frame_missing` / `drawing.sheet_format` /
  `drawing.sheet_format_unchanged` / `drawing.no_sheet` / `drawing.sheet_format_payload`）。
- 无 schema/`.ymodel` minor、无新命令 ID、无 i18n 键/值、无插件/依赖变化。
- 遗留文档注释（未在本 lane 允许文件内，未改）：`crates/cad-app/src/command_id/ids.rs`
  `SHEETFORMAT <A4|A3|A2|A1|A0>` 与 `crates/cad-ui-core/src/session/commands/argument_table.rs`
  注释仍只写单 token；`apps/desktop-ui/src/domains/drawing/SheetList.tsx` 面板仍只发单 token
  （保持不变，作用于活动图纸）。如需统一可另行同步注释/面板 UI（本 lane 不新增 UI）。

## 5. 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-app --lib sheet_format --locked          # NOT RUN
cargo test -p cad-app --lib drawing --locked               # NOT RUN
cargo test -p cad-ui-core --lib sheet_format --locked      # NOT RUN
cargo check -p cad-app -p cad-ui-core --all-targets --locked  # NOT RUN
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings  # NOT RUN
cargo fmt --all -- --check                                 # NOT RUN
python3 scripts/check-file-size.py                         # NOT RUN
python3 scripts/check-file-naming.py                       # NOT RUN
python3 scripts/check-command-docs.py                      # NOT RUN
python3 scripts/check-i18n.py                              # NOT RUN
(cd apps/desktop-ui && npm test)                           # NOT RUN（含 tsc）
(cd apps/desktop-ui && npm run build)                      # NOT RUN
cargo test -p cad-app --lib --locked                       # NOT RUN
cargo test -p cad-ui-core --lib --locked                   # NOT RUN
```

所有结论由主控统一运行后补记；本 lane 不声称任何测试/构建/门禁通过。
