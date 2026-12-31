# Round 60 lane `dimoverride-grammar`：DIMOVERRIDE 接受已消费的标注文字格式变量

**范围**：`cad-app` 的 DIMOVERRIDE 实体快照变量表/应用路径/测试、`cad-ui-core` 的
DIMOVERRIDE parser 文法测试、`docs/autocad-2026-command-coverage.md` 与
`docs/compatibility.md` 的 DIMOVERRIDE 行、R59/R58 过期备注更新。
**未运行**任何 `cargo test/check/clippy` 或 `npm`（lane 纪律：只允许静态门禁与 rustfmt）。
下列测试名与断言是写好的契约，需由主控合并后运行。

## 变量集

`DIMOVERRIDE <VAR> <value>` 仍是变量 + 逐字值（`cad-ui-core` 的
`parse_dimoverride_argument` 未改；前端 `DIMOVERRIDE` pred 仍未改，命令/参数表计数与 i18n
键数不变）。命令接受的全部变量 = 文本合成消费的 `DimensionStyleValues` 字段 +
`DimensionTextFormat` 全部 21 个字段：

- 已有 21 个：`DIMTXT`、`DIMASZ`、`DIMEXO`、`DIMEXE`、`DIMGAP`、`DIMCEN`、`DIMDLI`、
  `DIMTAD`、`DIMTVP`、`DIMLFAC`、`DIMDEC`、`DIMRND`、`DIMPOST`、`DIMZIN`、`DIMSE1`、
  `DIMSE2`、`DIMSD1`、`DIMSD2`、`DIMDSEP`、`DIMLUNIT`、`DIMTXSTY`。
- 新增 21 个（快照字段 → 变量域）：
  - `DIMTFAC` → `text_format.text_fraction_scale`，正有限；
  - `DIMTOL`/`DIMLIM` → `tolerance_generate`/`tolerance_limits`，布尔；官方互斥（ON 时关闭另一个）；
  - `DIMTP`/`DIMTM` → `tolerance_upper`/`tolerance_lower`，有限（带符号允许）；
  - `DIMTDEC` → `tolerance_decimals`，`0..=8`；
  - `DIMTZIN` → `tolerance_zero_suppression`，`0..=15`；
  - `DIMTOLJ` → `tolerance_vertical`，`0..=2`；
  - `DIMFRAC` → `fraction_format`，`0..=4`（3/4 合成回落非堆叠，R59 已声明）；
  - `DIMALT` → `display_alternate_units`，布尔；
  - `DIMALTF` → `alt_multiplier`，正有限；
  - `DIMALTD` → `alt_decimals`，`0..=8`；
  - `DIMALTRND` → `alt_round`，非负有限；
  - `DIMALTU` → `alt_unit_format`，`1..=7`（8 为声明降级，拒绝）；
  - `DIMALTZ` → `alt_zero_suppression`，`0..=15`；
  - `DIMAPOST` → `alt_post`，模板（`<>` 占位，`.` 复位）；
  - `DIMALTTD` → `alt_tolerance_decimals`，`0..=8`；
  - `DIMALTTZ` → `alt_tolerance_zero_suppression`，`0..=15`；
  - `DIMAUNIT` → `angular_unit_format`，`0..=3`（2/3 声明降级）；
  - `DIMADEC` → `angular_decimals`，`-1..=8`（-1 跟随 `DIMDEC`）；
  - `DIMAZIN` → `angular_zero_suppression`，`0..=3`。
- 范围放宽：`DIMLUNIT` 由仅 `2` → `1..=5`（`6` 为声明降级，现按
  `dimoverride.bad_value` 拒绝）；`DIMZIN` 由 `{0,4,8,12}` → `0..=15`（R59 起低 2 位
  英尺/英寸零抑制已被合成消费）。
- 仍按 `dimoverride.unsupported_variable` 具名拒绝（`DIMSTYLE MODIFY` 可存但实体快照
  `DimensionStyleValues`/`DimensionTextFormat` 没有槽、合成不读，绝不接受后静默不生效）：
  `DIMCLRD`/`DIMCLRE`/`DIMCLRT`、`DIMJUST`、`DIMATFIT`、`DIMTIX`、`DIMTOFL`、`DIMTIH`、
  `DIMTOH`、`DIMDLE`、`DIMSCALE`、`DIMCONTINUEMODE`、`DIMLTYPE`/`DIMLWD`/`DIMLWE`/
  `DIMLTEX1`/`DIMLTEX2`、`DIMARCSYM`、`DIMBLK1`/`DIMBLK2`/`DIMLDRBLK`、`DIMFXLON`/
  `DIMFXL`、`DIMJOGANG`、`DIMTFILL`/`DIMTFILLCLR`、`DIMTXTDIRECTION`、`DIMSOXD`、
  `DIMTMOVE`、`DIMUPT`、`DIMANNO`、`DIMTMZF`/`DIMTMZS`、`DIMALTMZF`/`DIMALTMZS`。
- 其余变量名仍是 `dimoverride.unknown_variable`；非法/越域值 `dimoverride.bad_value`
  （零写入、不 clamp）。旧 `dimoverride.unsupported_value` 码已移除。

## 写路径

`apply_dimension_override` 只改选中标注的实体快照，随后 `rebuild_dimension` 经共享
`DimensionGeometry::synthesized` 重新合成，所以覆盖会实际改变显示文本；一条事务/一步撤销、
undo/redo 对称；DIMSTYLE 表不改；`DIMTOL`/`DIMLIM` 互斥只作用于实体快照。

## 测试（合并后运行；本 lane NOT RUN）

- `cargo test -p cad-app dimension_edit_override`：
  - `dimoverride_applies_the_closed_snapshot_set_and_refuses_the_rest`（扩展：新非法值/越域值
    `dimoverride.bad_value` 零写入、`DIMJUST`/`DIMTIH`/`DIMTOH`/`DIMLWD`/`DIMLWE`/`DIMSCALE`
    仍 `unsupported_variable`）；
  - `dimoverride_tolerance_variables_reach_the_synthesized_text`（对称/偏差/极限文本、
    `DIMTOLJ`/`DIMTFAC`、`DIMTOL`↔`DIMLIM` 互斥、DIMSTYLE 表不变）；
  - `dimoverride_unit_fraction_and_zero_suppression_variables_reach_the_text`
    （`DIMLUNIT 1/3/4/5`、`DIMZIN 1/3`、`DIMFRAC 0/2`、`DIMTOLJ` 文本断言）；
  - `dimoverride_alternate_unit_variables_reach_the_synthesized_text`
    （`DIMALT`/`DIMALTF`/`DIMALTD`/`DIMALTRND`/`DIMALTZ`/`DIMAPOST`/`DIMALTTD`/`DIMALTTZ`/
    `DIMALTU 1` 文本断言）；
  - `dimoverride_angular_format_variables_reach_the_synthesized_text`
    （`DIMADEC`/`DIMAZIN`/`DIMAUNIT`/角度公差 `DIMTDEC`/`DIMTZIN`/`DIMTOLJ` 文本断言）；
  - `dimoverride_text_format_undo_redo_restores_the_snapshot_pairwise`
    （两个选中维度的快照覆盖、一步撤销、重做对称、DIMSTYLE 表不变）；
  - `dimoverride_and_dimstyle_modify_stay_independent`
    （`DIMSTYLE MODIFY` 非追溯、`DIMOVERRIDE` 不写表/不影响未选中维度）。
- `cargo test -p cad-ui-core dimoverride_grammar_is_variable_plus_verbatim_value`
  （扩展正例：`DIMLUNIT 4`、`DIMZIN 3`、`DIMTOLJ 0`、`DIMFRAC 2`、`DIMADEC -1`、`DIMTOL ON`、
  `DIMAPOST <> mm`、小写变量；反例不变）。

静态门禁已运行并通过：`scripts/check-file-size.py`、`scripts/check-file-naming.py`、
`scripts/check-architecture.py`、`scripts/check-command-docs.py`、`git diff --check`；
改动 `.rs` 已用 `rustfmt --edition 2021 --config skip_children=true` 格式化。
**`cargo test/check/clippy`、`npm`：NOT RUN（本 lane 禁止）。**

## 边界

- `DIMOVERRIDE` 仍只接受一个 `<VAR> <value>`（值可取整段逐字 remainder，例如
  `DIMPOST <> mm`）；多对同一行不在本轮范围。
- 没有对话框/逐项确认；没有 DIMSTYLE 表级覆盖。
- `DIMLUNIT 6`、`DIMALTU 8` 仍不进入实体快照（按 `dimoverride.bad_value` 拒绝，
  表行/导入路径仍可携带并具名 `Partial`）；`DIMFRAC 3/4` 与 `DIMAUNIT 2/3` 按 R59
  声明降级合成。
- 不涉及 viewbase、hatch gap、tool-param、mleader、slice、dim jog/break、diesel。
