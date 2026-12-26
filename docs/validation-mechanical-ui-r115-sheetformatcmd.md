# 机械设计域 UI / 能力复刻第 115 轮 lane `sheetformatcmd`（2026-12-26）

工作树：`/home/zenglanmu/sources/rust/yacr-worktrees/r115-sheetformatcmd`，分支
`solidworks/r115-sheetformatcmd`（基于 main `e1f5693a7`，含第 114 轮全部工作）。

本轮新增命令 **`SHEETFORMAT <A4|A3|A2|A1|A0>`**：更改活动图纸的图框/标题栏格式
（重定位图框、标题栏线并移动既有标题文本，保留自定义文本）。无 schema/minor 变更，
无前端组件（仅命令 catalog 标签、参数语法、域归属与 i18n）。

## 1. 支持格式（读自现有源码，复用同一份）

`crates/cad-app/src/command_payload/payload_extra/sheet_format.rs` 的
`SheetFormat` 已有全部 5 个 ISO A 系列格式（第 109/110 轮已接入
`view_region`/`sheet_size`）；本轮没有新增第二份尺寸表：

| 格式 | 宽 × 高 (mm) |
|---|---|
| A4 | 297 × 210 |
| A3 | 420 × 297 |
| A2 | 594 × 420 |
| A1 | 841 × 594 |
| A0 | 1189 × 841 |

`SheetFormat::ALL = [A4, A3, A2, A1, A0]`；`token()` / `parse()` 大小写不敏感。

## 2. 行为

### 2.1 前置与拒绝（按代码顺序，全部零写入）

| 情形 | 错误码/诊断码 | 说明 |
|---|---|---|
| payload 非 `CommandPayload::SheetFormat`（含裸命令 `None`） | `drawing.sheet_format_payload` | `SHEETFORMAT takes a required sheet format A4, A3, A2, A1 or A0` |
| 活动空间非 paper（无活动图纸） | `drawing.no_sheet` | 与 `DRAWTITLE` 同一前置码（`SHEETFORMAT changes the active paper sheet; switch to a sheet first`） |
| 文档不存在 | 既有 `self.drawing` 错误 `document not open` | 与 `DRAWTITLE` 相同 |
| 活动 layout 没有完整的标准图框 | `drawing.sheet_frame_missing` | `the active sheet has no standard frame` |
| 已是目标格式 | 无变化 outcome `drawing.sheet_format_unchanged` | `SHEETFORMAT: layout N is already A3`；`changes: None`、`objects: []`、不抬 revision、不留 undo |
| layer 0 锁定 | `layer.locked` | 由 `DrawingTransaction::stage` 的既有层锁 chokepoint 拒绝；事务保持为空，revision/history/几何不变 |
| 语法层未知/空/多 token | `drawing.sheet_format` | `SHEETFORMAT takes a sheet format A4, A3, A2, A1 or A0; got <text>`（`cad-ui-core` 参数解析，见 §4） |

失败路径都在克隆的候选库上进行；未 publish，原库零修改。

### 2.2 当前格式识别

- 只认 **layer 0、paper 空间、LINE** 实体。
- 若某格式 `border_segments(format)` 的 4 条矩形边框线段
  `(10,10)–(W−10,10)` / `(W−10,10)–(W−10,H−10)` / `(W−10,H−10)–(10,H−10)` /
  `(10,H−10)–(10,10)` 都能在活动 layout 中找到（端点任一方向、坐标容差 `1e-9`），
  则该格式匹配。
- 当前格式 = `SheetFormat::ALL` 顺序（A4→A0）中第一个匹配项；同一张纸若有多个标准
  图框并存，取此顺序第一个（文档化边界：不推断“更大/更小”）。
- 无任何匹配 → `drawing.sheet_frame_missing`。
- 检测只依赖图框 4 条线，不依赖 `sheet_size` 的“最长线段”启发式；图框缺任意一条即拒绝。

### 2.3 迁移（一事务 / 一步撤销，label `sheetformat`）

1. **删除旧模板线**：按检测到的旧格式 `W/H`，
   - 4 条旧图框线（`border_segments(old)`） +
   - 6 条旧标题栏线（`title_block_segments(old)`：底边 `(W−130,10)-(W−10,10)`、右边
     `(W−10,10)-(W−10,48)`、顶边 `(W−10,48)-(W−130,48)`、左边
     `(W−130,48)-(W−130,10)`、横分隔 `(W−130,29)-(W−10,29)`、竖分隔
     `(W−67,10)-(W−67,48)`）
   所有精确匹配（端点任一方向、容差 `1e-9`）的实体。其它线（用户自绘线、视口框、注释、
   第 110 轮 `create_sheet` 的 4 条视图区域框线等）不动；若存在用户自绘的完全重合副本，
   也会因“精确匹配模板”被删除（文档化）。
2. **插入新模板线**：`template_lines(target)` 中图框 4 条（`draw_order` 0..3）与标题栏
   6 条（`draw_order` 8..13）经既有 `line_entity` 生成：`AcDbLine`、layer 0、目标
   layout 的 paper 空间、z=0；共 10 条新实体（新 `EntityId`，单调分配）。
   视图区域框线（模板索引 4..7，`view_region` 派生）**不**迁移、保持旧坐标；`view_region`
   只影响格式切换之后新建的视图/视图区。
3. **移动标题栏 TEXT**：对 `DrawingTitleField::ALL = [Title, Sheet, Scale]`，按旧格式锚点
   `field.anchor_on(old_width)`（与 `drawing_title::anchor_matches` 同判定，容差 `1e-6`）
   在活动 layout 的 paper 空间找**第一个**匹配 TEXT（与 `DRAWTITLE`/renumber 一致）；
   找到则只把 `position` 改为 `field.anchor_on(new_width)`（新锚点公式复用
   `DrawingTitleField::anchor_on`），文字内容、字高、样式、layer、`draw_order` 全部原样
   保留；找不到（缺失，或用户已把文本拖离旧锚点）→ 跳过，不报错、不伪造新文本。
   不重新编号 `SHEET n/N`（内容原样），也不改 Scale 文本。

新/旧锚点（`anchor_on`：Title/Scale 在 `left+3`，Sheet 在 `left+66`；`left = W−130`；
y 分别 33/33/15）：

| 格式 | Title | Sheet | Scale |
|---|---|---|---|
| A4 (W=297) | (170, 33) | (233, 33) | (170, 15) |
| A3 (W=420) | (293, 33) | (356, 33) | (293, 15) |

4. **不动的内容**：现有模型投影层、paper viewport 的 clip 与 `model_to_paper` 矩阵、
   BOM/表格纸面实体、注释、符号等全部保持原坐标（不缩放/不重排）。
5. **派生**：`sheet_size` 从新图框自动得到目标尺寸；`DRAWTITLE` 在运行时经
   `sheet_size` 读取图框宽，所以切换后 `DRAWTITLE` 读写新锚点（本轮测试覆盖 A3 后
   `DRAWTITLE TITLE/SHEET/SCALE` 三字段）；之后新建视图/剖面/局部视图/`DRAWMODELITEMS`
   使用新格式的 `view_region`。
6. **发布**：分配新 id 后调用 `change_set.scope.header()`（与 `create_sheet`/`drawdim`
   惯例一致，header id 计数器 dirty）；`publish_candidate` 记录一步 undo。

### 2.4 outcome

- `outcome.objects`：新建的 10 条线 id（先）+ 被移动的标题 TEXT id（后）；正常 A4→A3
  为 13 个。删除的旧线 id 不在 `objects` 中（实体已不存在）。
- `outcome.changes`：候选库一步事务的 `ChangeSet`。
- 诊断：成功为 `drawing.sheet_format`，消息含
  `SHEETFORMAT: sheet format A4 -> A3 on layout N (10 border and title-block lines replaced, 3 title text rows moved); existing views and viewports keep their coordinates`；
  no-op 为 `drawing.sheet_format_unchanged`。
- undo 记录补丁：旧模板线 `Some→None`，移动文本 `Some→Some`，新线 `None→Some`；
  一步 undo 恢复旧图框/旧标题栏/旧锚点并删除新线（测试覆盖）。

### 2.5 复用/重构

- 新增 `crates/cad-app/src/app_drawing_sheet/sheet_format.rs`：
  `border_segments` / `view_frame_segments` / `title_block_segments` / `template_lines`
  （14 条模板线，顺序与 `create_sheet` 原列表一致）、`paper_line` 匹配 helper、
  `current_sheet_format`、`Application::sheet_format`。
- `crates/cad-app/src/app_drawing_sheet/sheet_w.rs` 的 `create_sheet` 改为调用
  `super::sheet_format::template_lines(format)` 发出同样 14 条线（同坐标、同顺序、同
  `draw_order`），行为逐值不变；未改 `create_sheet` 的其它逻辑。
- `crates/cad-app/src/drawing_title.rs` 未改：复用既有 `anchor_matches` 与
  `DrawingTitleField::anchor_on`/`ALL`。

## 3. 命令接线清单（逐文件）

### Rust（cad-app）
- `crates/cad-app/src/command_id/ids.rs`：新增 `CommandId::SheetFormat`
  （`SHEETFORMAT <A4|A3|A2|A1|A0>`，Work-only）。文件仍为 **1000** 行（压缩了一条旧
  `DRAWSMARTDIM` 三行注释为一行以抵消新增 2 行）。
- `crates/cad-app/src/command_id/capabilities.rs`：`requires_work_mode` 的 `matches!`
  添加 `Self::SheetFormat`（Viewer 拒绝）。
- `crates/cad-app/src/application_edit_dispatch.rs`：编辑期 match 列表添加
  `CommandId::SheetFormat`（走 `drawing_command` + `reconcile_selection`；不在
  `is_viewport_frame_edit_command` 列表内）。
- `crates/cad-app/src/app_drawing/drawing_create/drawing_command.rs`：添加
  `CommandId::SheetFormat => self.sheet_format(session, command)`。
- `crates/cad-app/src/app_drawing_sheet.rs`：`mod sheet_format;`。
- `crates/cad-app/src/app_drawing_sheet/sheet_w.rs`：`create_sheet` 改用共享模板
  `template_lines(format)`（14 线）。
- `crates/cad-app/src/app_drawing_sheet/sheet_format.rs`（新）：命令、识别、模板与迁移。
- `crates/cad-app/src/command_payload.rs`：**未新增 payload 变体**（复用第 109 轮的
  `CommandPayload::SheetFormat(SheetFormat)`），仅更新变体注释提及 `SHEETFORMAT`；文件
  仍为 1000 行。
- `crates/cad-app/src/command_payload/payload_extra/sheet_format.rs`：模块注释补充
  `SHEETFORMAT` 语义（无代码改动）。

### Rust（cad-ui-core）
- `crates/cad-ui-core/src/session/commands/command_table/base.rs`：`("SHEETFORMAT", CommandId::SheetFormat)`。
- `crates/cad-ui-core/src/session/commands/argument_table.rs`：`ARGUMENT_SELECTORS`
  追加 `"SHEETFORMAT"`。
- `crates/cad-ui-core/src/session/point_style/argument_command.rs`：`"SHEETFORMAT" =>
  self.required_sheet_format_argument(...)`。
- `crates/cad-ui-core/src/session/drawing_arguments/sheet_format_argument.rs`：新增
  `parse_required_sheet_format_argument`（必选单 token）与
  `CadSession::required_sheet_format_argument`；既有 optional 解析器与文案不变。
- `crates/cad-ui-core/src/session/drawing_arguments.rs`：re-export
  `parse_required_sheet_format_argument`。
- `crates/cad-ui-core/src/session/tests/tests_commands/command_vocabulary.rs`：添加
  `SheetFormat => "SHEETFORMAT"`。
- `crates/cad-ui-core/src/session/tests/tests_commands/command_vocabulary/command_normalization_covers_every_variant.rs`：
  `EXPECTED_COMMAND_COUNT` **368 → 369**。
- `crates/cad-ui-core/src/session/tests/tests_commands/snap_grid/the_snapunit_grammar_is_the_documented_one_and_r.rs`：
  `ARGUMENT_SELECTORS` golden 末尾追加 `"SHEETFORMAT"`（`REVISIONTABLE` 之后）。
- `crates/cad-ui-core/src/session/tests/tests_commands/sheet_format_arguments.rs`：
  新增 2 个测试（见 §5）。

### 前端（apps/desktop-ui）
- `apps/desktop-ui/src/commands/argument-drawing-sheet-grammar.ts`：
  `DRAWING_SHEET_ARGUMENT_COMMANDS.SHEETFORMAT`（同一 `isSheetFormatArgument` 谓词，
  恰 1 个 token、大小写不敏感；不设 `requiresArgument`，裸命令保留 name-only 漏斗由宿主
  拒绝）。
- `apps/desktop-ui/src/commands/catalog.ts`：末尾追加
  `{ id: 'SHEETFORMAT', labelKey: 'draw.kind.sheetformat', icon: 'table', group: 'annotate' }`。
- `apps/desktop-ui/src/commands/command-domains.ts`：`MECHANICAL_COMMANDS` 加
  `'SHEETFORMAT'`（mechanical 专属；cad2d/bim/concept 拒绝）。
- `crates/cad-ui-core/i18n/zh-CN.json` / `en.json`：各加
  `"draw.kind.sheetformat": "图纸格式"` / `"Sheet format"`（无 `.hint` 键，与
  `draw.kind.sheetlist` 同批无 hint）。两目录键集一致（各 10,970 键，实测 JSON 可解析）。
- 测试镜像：
  - `apps/desktop-ui/test/helpers-host-names-a.ts`：host 词表镜像加 `'SHEETFORMAT'`。
  - `apps/desktop-ui/test/point-display-sysvar.test.ts`、
    `zoom-argument.test.ts`、`zoom-window-previous.test.ts`：`Object.keys(ARGUMENT_COMMANDS)`
    精确快照末尾追加 `"SHEETFORMAT"`。
  - `apps/desktop-ui/test/ui-copy-clean-batch5.test.ts`：`draw.kind.*` 标签计数
    **884 → 885**。
  - `apps/desktop-ui/test/ui-copy-clean-batch10.test.ts`：`LABEL_COUNT` **884 → 885**；
    `LABEL_DIGEST` **更新**（见 §6）。
  - `apps/desktop-ui/test/drawing-sheet-format.test.ts`：新增 2 个测试（语法、域归属 +
    catalog 条目 + 两目录标签）。
- 未改：`mechanical-help-center` 条目数（164，SHEETFORMAT 只进 catalog，不进 ribbon/
  menu，故帮助中心行数不变）；`view3d.test.ts` 的局部词表；`gating-*` 文档作用域
  （`SHEETFORMAT` 不在 `DOCUMENT_SCOPED_COMMANDS`，与 `MAKEDRAWING`/`NEWSHEET`/
  `DRAWTITLE` 一致）。

### 文档
- 本文件 `docs/validation-mechanical-ui-r115-sheetformatcmd.md`（唯一文档改动）。
- `docs/compatibility.md`、`docs/mechanical-command-target.md`（新 ID 30→31/100）、
  `docs/shortcuts.md` 等 ledger 由主控同步；`scripts/check-command-docs.py` 的比对面
  （`docs/shortcuts.md` §2/§2b 与 `docs/autocad-2026-command-coverage.md` 测量选择子）
  只校验非权威名单不被发明：新增 `COMMAND_TABLE` 行不需要在 §2 加行（§2 是节选），
  本 lane 未改任何被该门禁读取的文档。

## 4. 参数语法（cad-ui-core）

- `SHEETFORMAT A3` / `sheetformat a0` → `typed_command_argument` 返回
  `Some(("SHEETFORMAT", "A3"))`；`ARGUMENT_SELECTORS` 含 `"SHEETFORMAT"`。
- 合法：`A4|A3|A2|A1|A0`（大小写不敏感，允许前后空白）。
- 拒绝（`drawing.sheet_format:` 前缀）：
  - 空参数（`SHEETFORMAT` 后无参数由 name-only 漏斗走宿主
    `drawing.sheet_format_payload`；直接调 parser 传 `""` 则参数拒绝）
  - 多 token（`A4 X`、`a4 a3`）、未知（`A5`、`A`、`A40`）、非格式（`A4,A3`）。
- 裸 `SHEETFORMAT` 是 canonical 选择子（`normalize_command("SHEETFORMAT") ==
  Some(CommandId::SheetFormat)`），由 `CommandPayload::None` 在宿主报
  `drawing.sheet_format_payload`；前端不设 `requiresArgument`（与 `DRAWTITLE` 一致）。
- 语法的拒绝文案为：
  `drawing.sheet_format: SHEETFORMAT takes a sheet format A4, A3, A2, A1 or A0; got <text>`。

## 5. 测试

### 新 `crates/cad-app/src/tests/drawing/sheet_format.rs`（11 个测试；已在
`tests/drawing/mod.rs` 注册 `mod sheet_format;`）

1. `sheetformat_a4_to_a3_relocates_border_title_block_and_texts` — 旧 A4 边框/标题栏
   10 行消失、新 A3 10 行出现（层 0、paper、`AcDbLine`、`draw_order` 0..3 / 8..13）、
   14 条 paper 线总数（4 条旧视图区框线保留）、viewport clip 不变、`sheet_size` =
   (420,297)、3 个标题 TEXT 移到 A3 锚点且自定义 Title/Scale 与 `SHEET 1/1` 内容保留、
   旧锚点清空、revision +1、undo +1、`outcome.objects` 13 个、诊断
   `drawing.sheet_format` 含 `A4 -> A3`。
2. `sheetformat_is_a_noop_when_the_sheet_is_already_the_target_format` — 同格式 →
   `changes: None`、objects 空、revision/undo/实体数不变、
   `drawing.sheet_format_unchanged` + `already A4`。
3. `sheetformat_refuses_a_payload_that_is_not_a_sheet_format_without_writing` —
   `None`/`Points` payload → `drawing.sheet_format_payload`，零写入、无 undo。
4. `sheetformat_refuses_a_sheet_without_a_complete_standard_frame` — 缺左边框的 3 线
   framework → `drawing.sheet_frame_missing`，零写入。
5. `sheetformat_requires_an_active_paper_sheet` — 活动空间 Model → `drawing.no_sheet`，
   零写入。
6. `sheetformat_refuses_a_locked_layer_zero_without_writing` — lock layer 0 →
   `layer.locked`，revision/undo/实体数不变，A4 模板仍在、A3 边框不出现。
7. `sheetformat_undo_restores_the_a4_frame_lines_and_anchor_positions` — undo 恢复 A4
   边框/标题栏、旧锚点（自定义 Title 保留）、`sheet_size` 回 (297,210)、A3 线消失。
8. `drawtitle_after_sheetformat_uses_the_new_format_anchors` — A3 后 `DRAWTITLE` 三字段
   写入新锚点 (293,33)/(356,33)/(293,15)，`drawing_title_fields` 找到 3 个字段。
9. `sheetformat_a3_to_a4_is_the_reverse_migration` — A3→A4 反向迁移 + 文本保留 + 尺寸。
10. `sheetformat_changes_only_the_active_sheet_of_a_multi_sheet_drawing` — 两张 A4 图纸
    仅活动 Sheet2 变 A3，Sheet1 保持 A4；活动空间不变；`SHEET 2/2` 保留。
11. `sheetformat_skips_a_title_text_the_user_moved_off_its_anchor` — 用户拖离锚点的
    Title TEXT 原样留在 (20,20)，仅移动 Sheet/Scale（objects 12 个），不伪造标题。

### cad-ui-core 参数测试（`sheet_format_arguments.rs` 新增 2 个）
- `sheetformat_requires_exactly_one_sheet_format_token` — command 映射、表项、
  `typed_command_argument`（大小写）、合法/非法 token 集合、必选文案（不含
  “optional”）。
- `sheetformat_session_argument_dispatches_the_required_format` — 5 个合法格式不产生
  `drawing.sheet_format` 解析拒绝；`A9` 报 `drawing.sheet_format:`。

### 前端（`drawing-sheet-format.test.ts` 新增 2 个）
- `SHEETFORMAT accepts exactly one A-series format token` — 本地语法谓词与
  `requiresArgument` 未设置。
- `SHEETFORMAT is mechanical-only and carries one catalog label in both catalogs` —
  `commandOwnerDomains('SHEETFORMAT') == ['mechanical']`，cad2d/bim/concept 拒绝，
  catalog 条目恰一次（labelKey/icon/group），两目录标签存在。

## 6. 同步的精确计数 / 摘要（旧 → 新）

| 位置 | 旧 | 新 |
|---|---|---|
| `command_normalization_covers_every_variant.rs` `EXPECTED_COMMAND_COUNT` | 368 | **369** |
| `ARGUMENT_SELECTORS` 字符串条目（含 `SHEETFORMAT`） | 无 | +`"SHEETFORMAT"` |
| `snapunit` golden `ARGUMENT_SELECTORS` | 无 | +`"SHEETFORMAT"`（末尾） |
| `ui-copy-clean-batch5` `zhKeys.length`（draw.kind.* 非 hint） | 884 | **885** |
| `ui-copy-clean-batch10` `LABEL_COUNT` | 884 | **885** |
| `ui-copy-clean-batch10` `LABEL_DIGEST['zh-CN']` | `5605b4e4fdc7dc22b1f4d8ae8a341d5927548c9b47050eebf8bfe16dc2b18067` | `07360575a5253e8924433e89a985cffb98c98dc8e62991b04d77e077d777352d` |
| `ui-copy-clean-batch10` `LABEL_DIGEST.en` | `86fd41fd7b265dc52b894e85e49027c405171d58079b6181a03f0cbd59aa23de` | `0d53d25fe5902a5330d6226d40baa1ae45cb2d8307102aeba11e629b37bcd2ba` |
| `draw.kind.*.hint` 数量（两目录） | 752 | 752（不变） |
| `Object.keys(ARGUMENT_COMMANDS)` 快照（3 文件） | 末尾 `"NEWSHEET"]` | 末尾 `"NEWSHEET", "SHEETFORMAT"]` |
| `helpers-host-names-a.ts` host 词表镜像 | 无 `SHEETFORMAT` | +`'SHEETFORMAT'` |

摘要用与 `ui-copy-clean-batch10.test.ts` 相同算法计算（`JSON.stringify` 排序后的
`[key, value]` 列表再 SHA-256），已用 node 对两目录 JSON 复核；`draw.kind` 标签数 885。
注：i18n 总键数当前为 10,970（两目录一致）。

## 7. 主控验证命令（本 lane 全部 **NOT RUN**）

```bash
cargo test -p cad-app sheet_format --locked
cargo test -p cad-app sheetformat --locked
cargo test -p cad-ui-core sheetformat --locked
cargo test -p cad-ui-core sheet_format --locked
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked
cargo test -p cad-ui-core the_snapunit_grammar_is_the_documented_one_and_reuses_the_argument_machinery --locked
cargo test -p cad-app drawing_sheet --locked
cargo test -p cad-app drawing --locked
cargo check -p cad-app --all-targets --locked
cargo check -p cad-ui-core --all-targets --locked
cargo fmt --all -- --check
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
(cd apps/desktop-ui && node --test test/drawing-sheet-format.test.ts)
(cd apps/desktop-ui && node --test test/ui-copy-clean-batch5.test.ts test/ui-copy-clean-batch10.test.ts)
(cd apps/desktop-ui && node --test test/commands.test.ts test/command-domains.test.ts test/argument-selector-rows.test.ts)
(cd apps/desktop-ui && node --test test/point-display-sysvar.test.ts test/zoom-argument.test.ts test/zoom-window-previous.test.ts)
(cd apps/desktop-ui && npm test)
```

## 8. 证据状态

- 以上验证命令：**全部 NOT RUN**。
- 本 lane 只编辑源码、测试与本文档；未运行 `cargo test`/`cargo build`/`cargo check`/
  `npm test`/`npm run build`/`npx tsc`/任何截图命令。已运行的仅为 `rustfmt`（仅本 lane
  改动的 Rust 文件）与 node 脚本（计算 i18n 标签数与摘要、校验 JSON/键集）。
- 无运行时段证据、无 UI/像素证据；行为仅为源码与契约测试设计。

## 9. 风险点 / 边界

- **多图框并存**：若同一 layout 同时存在多个标准图框（用户手绘/遗留），识别取
  `SheetFormat::ALL` 顺序第一个；目标等于该检测值时 no-op，否则迁移该检测格式的模板行，
  其它格式的线保持不动。未做“同时清理所有标准框”的推断。
- **重复模板线**：与旧模板精确重合的重复线会被一并删除（按“精确匹配模板”规则）。
- **视图区框线不迁移**：`create_sheet` 画的 4 条 `view_region` 框线保留旧坐标（既有视图
  不动），所以 A4→A3 后旧视口仍是 A4 框；新格式只影响后续视图/DRAWTITLE 锚点。这是
  按任务“现有视图/视口原坐标不动”的有意取舍。
- **文本被用户移动**：`anchor_matches` 找不到就不动；不会尝试按内容重新绑定标题文本。
- **前端本地语法**：`SHEETFORMAT A5` 等非法 token 在前端 admission 即被
  `command.unsupported` 拒绝，不会到宿主 `drawing.sheet_format:` 解析拒绝；宿主参数
  拒绝覆盖 CLI/直接路由/其他宿主。
- **无 UI 操作入口**：本轮只加 catalog 行与语法，没有 Drawing 托盘/ribbon 按钮/面板；
  用户需键入 `SHEETFORMAT <format>`（主控如需 UI 入口可另开 lane）。
- 文件行数：`command_id/ids.rs` 与 `command_payload.rs` 仍各 1000 行；新文件 305/775 行。
- `docs/compatibility.md` 与 `docs/mechanical-command-target.md` 的能力/账本行未改
  （按 lane 分工由主控同步新 ID 30→31/100 与能力条目）；本行为可能未反映在
  `docs/shortcuts.md` §2 节选（该节选本来只列部分命令）。
