# Round 59 lane `dim-text-format-2`：DIMTOLJ / DIMFRAC / 单位格式 / 角度公差

**范围**：`cad-domain` 的标注文字合成（`dimension_synthesis/text_format.rs`）、
`DimensionTextFormat`（`dimension/dimension_kind.rs`）、`.ymodel` 维度快照
（`style.text_format`，minor **126**）、`cad-db` 的 `DimStyle::resolved` 与快照 tier、
`cad-store-zip` 的 minor 126 常量/读门/断言、`cad-connector-acadrust` 的导入完整性/
DIMSTYLE 记录导出/测试、`cad-app` 的 `DIMSTYLE MODIFY` 文本消费测试。
**未运行**任何 `cargo test/check/clippy` 或 `npm`（lane 纪律：只允许静态门禁与 rustfmt）。
下列测试名/断言是写好的契约，需由主控合并后运行。

## 变量与语义

| 变量 | 快照字段 | 消费点 |
|---|---|---|
| `DIMTOLJ` | `text_format.tolerance_vertical`（默认 `1`，0..=2） | 仅偏差堆叠（`DIMTOL` 且 `DIMTP != DIMTM`，官方“仅 DIMTOL 开启时有效”）：`0`（下）把**下偏差放在主测量行**（`+upper\nmain lower`）；`1`（中，默认）与 `2`（上）保持 R58 的 `main upper\nlower` 两行布局（纯文本模型无半行垂直偏移，声明近似）。对称 `±`（单行）与 `DIMLIM` 极限不受影响（官方：`DIMLIM` 下 `DIMTOLJ` 无效果）。角度偏差同样消费。 |
| `DIMFRAC` | `text_format.fraction_format`（默认 `0`，0..=4） | 只作用于 `DIMLUNIT 4/5`（建筑/分数）：`0` 水平堆叠 `\S<num>#<den>;`、`1` 对角堆叠 `\S<num>/<den>;`、`2` 非堆叠 `num/den`；`3/4` 回落非堆叠并具名 `Partial`（`fraction_format_degradation`）。`DIMALTU` 自带 stacked/non-stacked 码，不读 `DIMFRAC`（官方：`DIMFRAC` 仅对 `DIMLUNIT 4/5`）。 |
| `DIMLUNIT` | `DimensionStyleValues.linear_unit_format`（已有字段） | `1` 科学（`1.23E+03`）、`2` 十进制、`3` 工程（英尺+十进制英寸 `2'-1.40"`）、`4` 建筑（英尺+分数英寸）、`5` 分数（无英尺混合分数）；`6`（Windows desktop）与未知码回落十进制并具名 `Partial`（`measurement_unit_degradation`）。建筑/分数的 `DIMDEC` 是分母指数（`2^DIMDEC`，`0`=整英寸，`4`=1/16）。 |
| `DIMALTU` | `text_format.alt_unit_format`（默认 `2`，1..=8） | `1` 科学、`2` 十进制、`3` 工程、`4` 建筑（水平堆叠）、`5` 分数（水平堆叠）、`6` 建筑（非堆叠）、`7` 分数（非堆叠）；`8`（Windows desktop）与未知码回落十进制并具名 `Partial`（`alternate_unit_degradation`）。`DIMALTD`/`DIMALTRND`/`DIMALTZ`/`DIMAPOST`/`DIMALTTD`/`DIMALTTZ` 沿用 R58 语义并套用该单位格式。 |
| `DIMZIN` / `DIMALTZ` / `DIMTZIN` | `zero_suppression` / `text_format.alt_zero_suppression` / `text_format.tolerance_zero_suppression` | 十进制位 `4`（前导零）、`8`（尾随零）照旧；**低 2 位（0..=3）**按官方表用于英尺-英寸格式：`0` 抑制零英尺和零英寸、`1` 都包含、`2` 包含零英尺/抑制零英寸、`3` 抑制零英尺/包含零英寸。仅工程/建筑格式生效；十进制与纯分数（`DIMLUNIT 5`）忽略低 2 位。 |
| 角度公差/极限 | `tolerance_generate`/`tolerance_limits` + 角度变量 | 角度标注现在合成公差/极限：主测量与极限用 `DIMAUNIT`/`DIMADEC`/`DIMAZIN`，偏差/对称允许值用 `DIMAUNIT` 单元格式 + `DIMTDEC` 小数位 + `DIMTZIN` 零抑制（十进制度带 `°`，度分秒带自身符号）；`DIMPOST` 后缀作用于允许值；`DIMTFAC` 照旧作用高度域；`DIMTOLJ 0` 对角度偏差同样换行；`DIMALT` 按官方不适用于角度。不再报 `Partial`。 |
| `DIMTFAC` | `text_format.text_fraction_scale` | 既有的公差/极限 `\H` 高度域之外，现在也按官方缩放**堆叠分数数字**：非 `1.0` 时 `\S...;` 外再包 `{\H<factor>x;...}`；`1.0` 不写控制码。 |
| `DIMDSEP` | `decimal_separator` | 十进制/科学尾数/工程的小数英寸等**十进制分量**使用；分数斜杠固定 `/`、英尺/英寸符号固定。 |

**默认回归**：`DIMTOLJ=1`、`DIMFRAC=0`、`DIMLUNIT=2`、`DIMALTU=2`、英尺英寸零位不影响十进制，
所以普通文档（`Standard` 默认）的文字逐字不变；R58 的 `text_format` 对象在两项新键保持默认时
仍写同样的 19 个键。

## 快照与持久化（`.ymodel` minor 126）

`DimensionTextFormat` 新增 `tolerance_vertical`（默认 `1`）与 `fraction_format`（默认 `0`）。
`cad_db::DimStyle::resolved` 从 DIMSTYLE 表行复制并清洗（越界回落 `1`/`0`）。
`cad:Dimension.style.text_format` 对象内这两键**稀疏**（仅非默认时写），因此：
- 旧 minor-123..=125 的 `text_format` 对象（只有 19 个旧键）字节与 minor 保持 123；
- 携带任一布局键的文档由 `DocumentSnapshot::has_dimension_text_format_layout()` 升到 **126**；
- 解码：旧 19 键仍严格必需；两个新键可缺省（=默认），出现非整数仍拒绝
  （`ObjectReader::i16_if_present`）；
- 读门 `reject_dimension_text_format_layout_below_minor` 在 123/125 门之前检查：低 minor 带任一
  布局键按 `unsupported_minor` 拒绝，消息点名 126 与键名；
- 常量/断言链：`FORMAT_MINOR = 126`、`FORMAT_MINOR_DIMENSION_TEXT_FORMAT_LAYOUT = 126` 与
  `FIELD_NESTED_CHILDREN(125)+1` 的编译期断言、`minor.rs` 顶部表/`top tier` 测试、
  `archive_two_writes...` 的 125→126 描述、28 处 `FORMAT_MINOR, 126` 顶层断言。

## 连接器（DXF/DWG 往返）

`export/dimension.rs::dimstyle_entry` 现在从**实体快照**写 `dimtolj`/`dimfrac`
（此前从表行），与 `dimlunit`/`dimzin`/`dimaltu`/`dimaunit` 等一致，保证重开后的文本一致；
内容块成员含 `\S`/`\H`/`\P` 仍按 MTEXT 导出（R58 已有），`\S<num>#<den>;`/`\S<num>/<den>;`
的堆叠语义随 MTEXT 组 1/3 原样保留。DWG 导出走同一 `emit_dimension`/`dimstyle_entry`
（测试只跑 DXF 往返，DWG 运行时 NOT VERIFIED）。导入完整性（`dimension_text/convert` 的 `unit_degradation`）
不再对角度公差/极限报 `Partial`，新增 `DIMFRAC` 降级原因；`DIMLUNIT 6`/`DIMALTU 8` 仍具名 `Partial`。
`DIMOVERRIDE` 的命令文法未放宽（不在本 lane 范围）：仍只接受 `DIMLUNIT 2` 与
`DIMZIN ∈ {0,4,8,12}`，其拒绝消息的措辞（“renders decimal only”）已过时，属已知后续项
（R60 已关闭：DIMOVERRIDE 现接受这些变量，见文末「R60 update」）；
经 `DIMSTYLE MODIFY`、DXF/DWG 导入或 `.ymodel` 打开的样式行可携带新值。

## 测试（合并后运行）

- `cargo test -p cad-domain dimension_tests::text_format`：
  既有 11 个用例 + 新增
  `dimtolj_bottom_moves_the_lower_deviation_to_the_nominal_row`,
  `dimlunit_scientific_and_engineering_formats`,
  `dimlunit_architectural_and_fractional_use_dimfrac_and_dimzin`,
  `dimaltu_renders_scientific_engineering_architectural_and_fractional`,
  `angular_tolerance_and_limit_text_use_the_angular_format`
  （`text_format_degradations_are_named` 按新语义更新：`DIMLUNIT 1..=5`/`DIMALTU 1..=7` 无降级，
  用 `6`/`8`/未知码断言降级）。
- `cargo test -p cad-domain dimension_tests::dimdsep`：
  `dimlunit_other_than_decimal_is_a_declared_degradation`（改用 `6`/未知码）；
  `dimdsep_replaces_the_decimal_separator`、`dimzin_bit_two_suppresses_the_leading_zero` 未改。
- `cargo test -p cad-domain` payload 用例：
  `dimension_text_format_snapshot_round_trips_through_the_payload`（补充新键断言）、
  `a_default_text_format_writes_no_key_and_an_absent_key_decodes_to_default`、
  `a_present_text_format_object_is_strictly_decoded`、
  新增 `the_layout_keys_are_sparse_inside_text_format`。
- `cargo test -p cad-db`：
  `batch_a2_fields_feed_the_resolved_text_format_snapshot`（DIMTOLJ/DIMFRAC 现进入快照并清洗）、
  `standard_metric_pins_the_metric_defaults`（`fraction_format == 0`）、
  `batch_a1_fields_are_stored_only_...`、`batch_a3_fields_are_stored_only_...` 未改。
- `cargo test -p cad-store-zip --test dimension_text_format_minor`：
  `a_dimension_with_a_text_format_snapshot_is_minor_one_hundred_twenty_three`、
  `an_ordinary_dimension_keeps_the_lower_tier`、
  `a_lower_minor_archive_carrying_the_text_format_key_is_refused`、
  `a_lower_minor_archive_without_the_key_still_opens`、
  新增 `a_text_format_layout_key_is_minor_one_hundred_twenty_six`、
  `a_text_format_object_without_the_layout_keys_keeps_the_123_tier`、
  `a_lower_minor_archive_carrying_a_layout_key_is_refused`。
- `cargo test -p cad-connector-acadrust tests_dim_text_format::`：
  既有 3 个用例 + 新增
  `a_bottom_justified_tolerance_stack_round_trips_through_dxf`,
  `an_architectural_fraction_and_unit_format_round_trips_through_dxf`,
  `an_angular_tolerance_snapshot_round_trips_through_dxf`；
  `crates/cad-connector-acadrust/src/tests/dimension.rs` 的
  `non_decimal_dimlunit_is_declared_partial_not_a_silent_decimal` 改钉 `DIMLUNIT 6`；
  `export/tests/dimension/dimension_dimstyle_record_writes_the_snapshot_di.rs`
  的 architectural 绘制文本断言改为 `3'-6"`、降级用例改 `DIMLUNIT 6`。
- `cargo test -p cad-app dimstyle_text_format`：既有 5 个用例 + 新增
  `dimstyle_modify_unit_format_fraction_and_tolerance_justification_reach_text`。
- 旧默认回归：`resolve_measurement_text_suppresses_trailing_zeros`、`dimrnd_*`、`dimpost_*`、
  `flange_dimension_display_is_the_synthesis_of_its_own_definition` 等未改断言。

静态门禁已运行：`check-file-size.py`、`check-file-naming.py`、`git diff --check` 通过；
所有改动 `.rs` 已 `rustfmt --edition 2021 --config skip_children=true`。
**`cargo test/check/clippy`、`npm`：NOT RUN（本 lane 禁止）**。

## 具名边界

- `DIMTOLJ` 的纯文本近似：三档中只有 `0` 改变行归属；`1`（默认）与 `2` 共用两行布局
  （主测量与上偏差同行），因为 `SemanticGeometry::Text` 只有整块垂直锚点、无半行偏移；
  `DIMLIM` 极限与对称 `±` 不受影响（官方“仅 DIMTOL 开启时有效”）。不声称与 AutoCAD
  右对齐堆叠像素等价。
- `DIMFRAC` 的堆叠：本仓 MTEXT 布局把 `\S` 分数**内联平铺**为 `num<sep>den`（既有
  `STACKED_FRACTION_FLAT` 问题，会在显示诊断中出现）；`#`/`/` 仍按 MTEXT 语义导出，
  AutoCAD 等 MTEXT 消费者得到真正的水平/对角堆叠。非堆叠样式不写控制码。
- 单位格式的数值语义：工程/建筑把绘图数值视为**英寸**（官方读法）；`DIMDEC` 在建筑/分数
  是分母指数（公差/极限/换算的允许值同理用 `DIMTDEC`/`DIMALTTD`/`DIMALTD` 作分母指数）；
  `DIMLUNIT 6` 与 `DIMALTU 8`（Windows desktop，含系统分组/分隔符）不建模，
  回落十进制（`DIMDSEP`）并 `Partial`；`DIMFRAC` 3/4 回落非堆叠并 `Partial`。
- 英尺-英寸零抑制只对工程/建筑与 `DIMALTU 3..=7` 的英制输出生效；十进制、科学、纯分数
  忽略低 2 位（与官方“0-3 仅影响英尺-英寸标注”一致）。
- 角度：`DIMAUNIT 2/3`（百分度/弧度）仍回落十进制度并 `Partial`；`DIMALT` 按官方不用于角度
  （不输出、不报降级）；角度允许值用 `DIMTDEC`（不是 `DIMADEC`）小数位与 `DIMTZIN` 零抑制。
- 公差/极限的换算块、用户文字覆盖语义、`DIMGAP<0` 的 Basic 框、`DIMTMOVE`/`DIMUPT` 等布局
  变量不在本 lane 范围；`DIMTOLJ` 不改变换算块（`[ ]`）内部的行序。
- `DIMOVERRIDE` 文法未放宽（只接受 `DIMLUNIT 2`、`DIMZIN ∈ {0,4,8,12}`）；新单位格式/英尺
  英寸零位经 `DIMSTYLE MODIFY`、DXF/DWG 导入或 `.ymodel` 生效。（R59 时点；R60 已放宽，见文末）
- `cad-app` 的 DIMSTYLE 表行/状态投影（`cad-ui-core`）不加新字段：`DIMTOLJ`/`DIMFRAC` 已在表行
  与状态行中；仅实体快照新增两个嵌套键。

## R60 update（2027-01-01）

`DIMOVERRIDE` 的过时拒绝已关闭（lane `dimoverride-grammar`）：命令现接受
`DIMLUNIT 1..=5`、`DIMZIN`/`DIMALTZ`/`DIMTZIN`/`DIMALTTZ 0..=15`，以及
`DimensionTextFormat` 的全部快照变量（`DIMTOL`/`DIMLIM` 互斥、`DIMTP`/`DIMTM`/`DIMTDEC`/
`DIMTZIN`/`DIMTOLJ 0..=2`/`DIMFRAC 0..=4`/`DIMTFAC`/`DIMALT`/`DIMALTF`/`DIMALTD`/
`DIMALTRND`/`DIMALTU 1..=7`/`DIMALTZ`/`DIMAPOST`/`DIMALTTD`/`DIMALTTZ`/`DIMAUNIT`/`DIMADEC`/
`DIMAZIN`）。旧的 `dimoverride.unsupported_value`（“renders decimal only”与英尺英寸位未实现）
已移除：域外/非法值是 `dimoverride.bad_value`；无快照槽的 `DIMSTYLE` 字段（颜色、文字适配、
`DIMJUST`/`DIMTIH`/`DIMTOH`、`DIMLWD`/`DIMLWE`、箭头块、填充等）保持
`dimoverride.unsupported_variable`。覆盖经共享合成重建并实际改变显示文本（DIMSTYLE 表不变），
一条事务/一步撤销、undo/redo 对称。`DIMOVERRIDE` 的命令文法仍是变量 + 逐字值，parser 与前端
grammar 判定/计数不变。上面“文法未放宽”的记录是 R59 时点状态，现由本条取代。
