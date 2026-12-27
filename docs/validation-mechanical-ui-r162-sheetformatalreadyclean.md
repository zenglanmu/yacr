# 验证记录：机械设计域第 162 轮 — `SHEETFORMAT <同格式>` 清理叠加/重复/缺边/陈旧标题（`sheetformatalreadyclean`）

分支：`solidworks/r162-sheetformatalreadyclean`（基于 main `d673cf601`，含第 161 轮全部工作）
范围：`crates/cad-app/src/app_drawing_sheet/sheet_format.rs`（干净判定 + 同格式清理入口 + 标题迁移新规则）、
`crates/cad-app/src/tests/drawing/sheet_format_clean.rs`（新，6 项）、
`crates/cad-app/src/tests/drawing/sheet_format_clean_titles.rs`（新，5 项）、
`crates/cad-app/src/tests/drawing/mod.rs`（注册两个新测试模块）、
`crates/cad-app/src/tests/drawing/sheet_format_overlap.rs`（同步旧断言）、
`crates/cad-app/src/tests/drawing/sheet_format_partial.rs`（同步旧断言）、本文档。
**不改** `current_sheet_format` 识别算法、`sheet_size`、非 active sheet 行为、依赖/patch、
schema/`FORMAT_MINOR`/命令 ID/`command_payload.rs`/前端/i18n/插件/assembly/hole/loft/
EXTRUDECUT/DETAILVIEW/frame。

所有验证由主控执行；本 lane **未运行** 任何 `cargo test` / `cargo build` / `cargo check` /
`npm test` / `npm run build` / `npx tsc` / 截图命令。下方验证命令全部为 **NOT RUN**。
本 lane 只用 `rustfmt --edition 2021` 对改动的 Rust 文件做了本地格式化（不是
`cargo fmt --all -- --check` 结果）。

## 1. 行为变化（用户可见）

- 旧行为（r158 边界）：`SHEETFORMAT <格式>` 只要 `current_sheet_format` 识别出的格式等于目标格式，
  就早返回 `drawing.sheet_format_unchanged`（零写入、零对象），不检查图纸是否有叠加帧、重复模板线、
  缺边或陈旧的标准锚点标题文本。
- 新行为：`current == target` 时**先判定“已经干净”**：
  - **干净** → 保持既有 `drawing.sheet_format_unchanged` 零写入早返回，消息
    `SHEETFORMAT: layout {n} is already {FORMAT}` 不变；
  - **不干净** → 走既有迁移路径（删所有 70 条标准模板线匹配实体、标题按新规则收敛到目标锚点、
    插入目标 14 条模板线），诊断仍为 `drawing.sheet_format`，消息形如
    `SHEETFORMAT: sheet format A4 -> A4 on layout 1 (14 border, view-frame and title-block lines
    replaced, 0 title text rows moved); ...`。
- 由此 `SHEETFORMAT <同格式>` 会把多图框叠加（如 A4+A3 模板线）清理为仅目标 14 条线、把缺边补齐、
  把重复模板线去重、把其他标准格式锚点上的陈旧标题删除；再次执行同一命令即为干净零写入（幂等）。
- `current != target` 的跨格式迁移保留既有行为与诊断（`A4 -> A3` 等），只有“源不存在”的标题
  规则按第 3 节扩展，以保证迁移后同样幂等。
- 无新命令、无新诊断码、无 schema/minor/前端/i18n 变化。

## 2. “干净”判定（`sheet_format_is_clean`，`sheet_format.rs`）

对活动图纸的 active layout 判定，`target` 为目标格式：

### 2.1 模板线

- 收集 layer-0 paper-space LINE 实体（复用 `paper_line`：`space == Paper(layout)` 且
  `layer == LayerId(0)`），保留其坐标匹配 **任一** 标准格式 `template_lines(format)`
  （`SheetFormat::ALL` 5 格式 × 14 条 = 70 条）的实体集合。
- 干净当且仅当：
  1. 命中 70 条标准模板线的实体总数 **恰为 14**；
  2. 目标 `template_lines(target)` 的 14 条线段，每条被命中实体 **恰 1 条** 匹配
     （方向无关 `same_segment`，容差 `1e-9`）。
- 已核对 70 条标准模板线段两两互异（含跨格式），所以一条实体最多匹配一条标准线段，且各线段
  不会跨格式重合；上述两条件等价于“模板线集合 == target 14 条，且无重复、无缺边、无其它格式线”。
- 缺目标任一条、目标某条重复、存在其它标准格式的模板线（含残缺旧线）→ 不干净。
- 非模板自定义 layer-0 paper 线、其它图层线、model 空间线不参与判定、不计入命中总数，
  迁移时也不删除（沿用 r158 过滤）。

### 2.2 标题文本

对每个 `DrawingTitleField`（`Title`/`Sheet`/`Scale`，`DrawingTitleField::ALL`）：

- 收集该 layout 的 paper-space TEXT 实体中，位置匹配该字段**任一标准锚点**（5 个格式
  `format.width()` 的 `field.anchor_on(width)`，`anchor_matches` 容差 `1e-6`，不限制图层，
  沿用 r158 标题匹配）的实体。
- 干净当且仅当：集合为空（该字段没有文本，允许；不要求 3 个字段都存在），或恰为 1 条且其位置
  匹配目标锚点 `anchor_matches(position, field, target.width())`。
- 同锚点多条重复、位于非目标标准锚点 → 不干净。
- 拖离所有标准锚点的文本不算该字段的锚点文本，不影响干净判定，也不会被迁移删除。
- 视口、视图、其它文本、自定义线不影响判定。

`sheet_format()` 的入口条件改为：
`if current == target && sheet_format_is_clean(&drawing, layout, target) { unchanged }`；
否则走迁移路径（`current == target` 时 `old_width == new_width`）。

## 3. 迁移时的标题新规则（`sheet_format.rs`）

旧规则（r158）：源 = 旧锚点第一个 TEXT；源存在 → 移到目标锚点并删其它标准锚点陈旧文本；
源不存在 → 字段完全不动。问题：当 `current == target` 且源不在旧/目标锚点、但其它标准锚点有
陈旧文本时，旧规则迁移后仍不干净，下一次执行会再次迁移（非幂等）。

新规则对每个字段（`current != target` 和 `current == target` 统一适用）：

1. 收集该字段在 5 个格式宽度标准锚点上的 paper TEXT（实体遍历顺序）。
2. 选取保留源，优先级：
   - 旧格式锚点（`old_width`）的第一个 TEXT；
   - 否则：目标锚点（`new_width`）的第一个 TEXT；
   - 否则：任一标准锚点上的第一个 TEXT；
   - 都没有 → 字段无标准锚点文本，完全不动（不新造文本，不移动/删除拖离锚点的文本）。
3. 保留源若不在目标锚点：仅更新 position 到 `field.anchor_on(new_width)`（`after != before`
   才记入 `moved` / `objects` / 更新 patch；同位置时无变化不产生 update 对象）；其余所有标准锚点
   TEXT（含同锚点重复、其它格式锚点陈旧、以及旧锚点上的其余副本）作为 stale 删除。
4. 若保留源已在目标锚点（含 `current == target` 且源在目标锚点、或 `current != target` 但目标
   锚点已有文本且旧锚点无源）→ 不产生 `moved`，诊断计数 `0 title text rows moved`，其余陈旧删除。
5. 文本内容保持原样；拖离锚点的文本被跳过、不删不动。

最大差异（相对 r158）：**旧锚点无源、目标锚点也无文本，但其它标准锚点有文本**时，旧行为不动，
新行为把第一个其它标准锚点文本移到目标锚点并删其余。该规则使迁移后每字段为 0 条或恰 1 条且位于
目标锚点，保证幂等。

## 4. 幂等与事务

迁移后：

- layer-0 paper 模板线恰为目标 14 条（各 1），无其它标准格式线；
- 每个标题字段 0 或 1 条标准锚点文本，位于目标锚点；
- 因此再次执行 `SHEETFORMAT <target>` → `current == target && clean` → `drawing.sheet_format_unchanged`
  零写入、零对象、无 undo 步（测试已断言）。
- 迁移仍为一步事务、一个 revision、一步 undo；`undo` 恢复迁移前状态（叠加线/缺边/陈旧文本/
  旧标题位置）与实体数。`change_set.scope.header()` 保持（新 id 分配导致 id 水位变化）。
- 作为源但位置未变的标题文本不产生 update patch，也不计入 `objects`/`moved` 计数；被删除的
  stale 文本/模板线计入 deleted patch（undo 恢复）。

## 5. 新增测试（`src/tests/drawing/`，均注册于 `mod.rs`）

`sheet_format_clean.rs`（6 项，公共 fixture/helper，`pub(super)` 供标题规则模块复用）：
1. `clean_sheet_of_every_format_is_unchanged_with_zero_writes`：A4/A3/A2/A1/A0 完整干净图纸
   （MAKEDRAWING）→ 同格式 `unchanged`、零写入/零对象/无 undo、线集仍为目标 14 条。
2. `clean_sheet_with_missing_title_fields_or_off_anchor_text_is_unchanged`：无任何标题文本；
   仅 1 个目标锚点标题 + 拖离锚点 NOTE → 仍干净 `unchanged`。
3. `overlapping_same_format_frame_is_cleaned_preserving_custom_geometry`：A4+A3 叠加（current=A4）
   → `SHEETFORMAT A4` 清理为 14 条 A4（各 1）、无 A3、3 条 A4 标题（A4 源不动，A3 陈旧删）；
   自定义 paper 线、非 layer0 线、model 线、拖离锚点文本保留；再执行 → `unchanged` 零写入。
4. `same_format_overlap_of_a_makedrawing_sheet_keeps_its_viewport`：MAKEDRAWING A4 + 叠加 A3 线与
   A3 标题 → `SHEETFORMAT A4` 清理、视口坐标不变、默认 A4 标题保留；再执行 `unchanged`；
   undo 恢复 28 线与 6 条文本。
5. `missing_same_format_border_is_repaired_and_idempotent`：A3 缺底边（current=A3）→
   `SHEETFORMAT A3` 补齐 14 条（`A3 -> A3`，objects=14），再执行 `unchanged`，undo 恢复 13 线/实体数。
6. `duplicate_template_line_and_duplicate_title_are_cleaned`：重复 A4 模板线（某条 2 份）+
   同锚点重复标题 → 去重为 14 线（各 1）与每字段 1 条（保留第一个源），旧副本经 undo 恢复。

`sheet_format_clean_titles.rs`（5 项，标题新规则/幂等）：
1. `same_format_absent_source_moves_stale_other_anchor_title_to_target`：A4 图框无 Title 源，
   仅 A2 锚点 Title → `SHEETFORMAT A4`：移动到 A4 锚点（`1 title text rows moved`），
   再执行 `unchanged`，undo 恢复 A2 锚点。
2. `same_format_target_title_is_kept_and_other_anchor_stale_is_deleted`：A4/A2/A3 三处 Title
   文本 → 保留 A4 目标锚点文本，删 A2/A3 陈旧（`0 title text rows moved`）。
3. `cross_format_absent_source_moves_first_other_anchor_title_to_target`：A4 图框 + A2 锚点 Title
   → `SHEETFORMAT A3`：移到 A3 锚点；再执行 `unchanged`。
4. `cross_format_absent_source_keeps_target_title_and_deletes_other_anchor_stale`：A4 图框 +
   A3 锚点 Title + A2 陈旧 Title → `SHEETFORMAT A3` 保留 A3 文本、删 A2；`unchanged` 幂等。
5. `multiple_complete_frames_clean_to_either_target_format`：A4+A3 双完整框 + 两套标题 →
   target A3（跨格式迁移，17 objects）与 target A4（同格式清理，objects=14）；再执行 `unchanged`。

## 6. 旧测试同步点（按新事实，不放宽断言）

- `sheet_format_overlap.rs`：
  - `unchanged_target_leaves_a_second_standard_frame_in_place` → 更名为
    `same_format_overlap_is_cleaned_to_one_target_frame`：A4+A3 叠加且 current=target=A4 不再是
    `unchanged`；改为 `changes.is_some()`、objects=14、revision+1、undo+1、仅 14 条 A4 线、
    3 条 A4 标题、A3 标题锚点清空。完整清理/自定义线/幂等/undo 恢复由新测试覆盖。
  - `a_field_without_source_text_is_left_untouched` → 更名为
    `a_field_without_old_anchor_source_moves_its_standard_anchor_text_to_the_target`：
    A4→A3，Sheet 字段旧锚点无源、A2 锚点有文本 → 结果移到 A3 锚点（356,33），
    `drawing_title_fields` 返回 title/sheet/scale 三项，A2 锚点清空。
- `sheet_format_partial.rs`：
  - `sheetformat_unchanged_does_not_repair_a_partial_frame` → 更名为
    `sheetformat_same_format_repairs_a_partial_frame_and_another_run_is_unchanged`：A3 缺底边 +
    `SHEETFORMAT A3` 现在补齐（`A3 -> A3`、objects=14、revision+1、undo+1、14 线完整），
    再次执行 `unchanged` 零写入，undo 恢复 13 线/原实体数。
  - `multiple_complete_frames_report_the_first_format_in_all_order` 末段：A3+A4 仅边框共 8 条线 +
    `SHEETFORMAT A4` 原断言 `unchanged`，改为同格式清理（`A4 -> A4`、objects=14、
    paper 14 条全 A4、无 A3 边框）。
- `sheet_format.rs`、`sheet_size_borders.rs`、`sheet_numbers.rs`、`drawing_sheet.rs` 既有测试未改；
  已核对：干净 MAKEDRAWING 图纸仍 `unchanged`；拖离锚点文本、旧线缺失、跨格式迁移、多图纸
  active-only 等断言与新规则一致（源存在时的行为不变）。

## 7. 边界与未覆盖

- 仅 `current_sheet_format` 能识别的图纸进入本命令；无法识别/平局/缺框仍按
  `drawing.sheet_frame_missing` 零写入拒绝。
- `current == target` 时缺的是**边框**仍能识别目标格式（r157 规则）→ 本命令补齐；若缺到无法唯一
  识别则命令拒绝（不在本命令修复范围）。
- 模板线重复按实体计数（同坐标两条算 2）；标题重复按实体计数（同锚点两条算不干净）。
- 拖离全部标准锚点的标题文本保留原坐标，迁移后仍不受管理；缺字段不属于不干净。
- 非 layer-0 paper 线、model 线、自定义线即使坐标与模板线相同也不计入/不删除。
- 标题匹配不限制图层（沿用 r158 标题匹配）；线匹配仅 layer 0（沿用 `paper_line`）。
- 无 schema/minor 变化；无新命令/诊断码；无前端/i18n/插件变更；仅 active sheet。
- 本轮未运行任何构建/测试 → 行为结论均为源码审查 + 主控待验证项。

## 8. 主控验证命令（全部 NOT RUN）

```text
cargo test -p cad-app --lib sheet_format_clean --locked          NOT RUN
cargo test -p cad-app --lib drawing::sheet_format --locked      NOT RUN
cargo test -p cad-app --lib drawing --locked                    NOT RUN
cargo test -p cad-app --lib sheet --locked                      NOT RUN
cargo check -p cad-app --all-targets --locked                   NOT RUN
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings   NOT RUN
cargo fmt --all -- --check                                      NOT RUN
python3 scripts/check-file-size.py                              NOT RUN
python3 scripts/check-file-naming.py                            NOT RUN
python3 scripts/check-command-docs.py                           NOT RUN
python3 scripts/check-i18n.py                                   NOT RUN
```

证据边界：本轮仅完成源码、测试与文档编辑；上述命令未在本 lane 运行，主控执行结果才构成证据。
无真实 GPU/界面/前端/跨平台结论。
