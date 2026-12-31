# Round 58 lane `dim-text-format`：标注文字格式变量的真实消费

**范围**：`cad-domain` 的 `cad:Dimension` 文字合成、`cad-db` 的 DIMSTYLE 快照解析、
`.ymodel` 维度快照（minor **123**）、`cad-connector-acadrust` 的 DIMSTYLE 映射/导出、
`cad-app` 的 DIMSTYLE MODIFY 文法与命令级测试。**未运行**任何 `cargo test/check/clippy`
或 `npm`（lane 纪律：只允许静态门禁与 rustfmt）。以下测试名/断言是写好的契约，需由主控合并后运行。

## 变量与语义

| 变量 | 消费点 |
|---|---|
| `DIMTOL` | 公差文本：`DIMTP == DIMTM` 时对称 `±<值>`；否则上偏差在上、下偏差在下（`+` 加在正 `DIMTP` 前；下偏差显示 `-DIMTM`，故负数 `DIMTM` 显示 `+`） |
| `DIMLIM` | 极限文本：最大值（nominal + DIMTP）在上、最小值（nominal - DIMTM）在下；与 `DIMTOL` 互斥（`DIMSTYLE MODIFY` 按官方规则：打开一个会关闭另一个；旧档两者都置位时合成按极限优先，并在导入诊断 `import.dimstyle_tolerance_tol_and_lim_both_set` 报告） |
| `DIMTP`/`DIMTM` | 上/下允许偏差；按官方文档，`DIMTM` 接受有符号值，显示取负 |
| `DIMTDEC` | 公差/极限小数位（`0..=8`）；不作用于主测量 |
| `DIMTFAC` | 公差/极限文本高度相对 `DIMTXT` 的倍数；非 `1.0` 时用 MTEXT 相对高度域 `{\H<factor>x;...}`（`1.0` 不写控制码，默认输出逐字不变） |
| `DIMTZIN` | 公差/极限零抑制位域（十进制位 `4` 前导、`8` 尾随；`1/2/3` 英尺英寸位为十进制无操作，声明） |
| `DIMPOST` | 主测量前缀/后缀模板：`<>` 为测量占位；无 `<>` 按官方后缀形式；`.` 复位。**后缀同时作用于公差/极限值**（AutoCAD 官方文档），前缀仅主测量；极限的每一行都套完整模板 |
| `DIMALT` | 第二行（或多个附加行）换算单位块 `[<DIMAPOST 模板套用值>]` |
| `DIMALTF` | 换算系数（乘在经 `DIMLFAC`/`DIMRND` 处理的主 nominal 上；允许偏差不被 `DIMLFAC` 缩放） |
| `DIMALTD` | 换算单位小数位；`DIMALTRND` 为换算舍入（0 关闭），一并消费 |
| `DIMALTU` | 仅 `2`（十进制）实现；其它值回落十进制并在导入 `Completeness::Partial` 具名报告 |
| `DIMALTZ` | 换算单位零抑制（十进制位 `4/8`） |
| `DIMAPOST` | 换算单位前缀/后缀模板（在方括号内；`<>`/无 `<>`/`.` 语义同 `DIMPOST`；后缀作用于换算公差值） |
| `DIMALTTD`/`DIMALTTZ` | `DIMALT` + `DIMTOL/DIMLIM` 时换算公差的小数位/零抑制 |
| `DIMAUNIT` | 角度：`0` 十进制度、`1` 度分秒；`2/3`（百分度/弧度）回落十进制度并 `Partial` 具名报告 |
| `DIMADEC` | 角度小数位；`-1` 跟随 `DIMDEC`，`0..=8` 独立 |
| `DIMAZIN` | 角度零抑制：`1` 前导、`2` 尾随、`3` 两者（只作用于十进制度；度分秒保留零位） |
| `DIMRND` | 主 nominal 按比例舍入；本实现中公差/极限/换算的新路径使用舍入后的 nominal，允许偏差本身不被 `DIMRND` 取整 |
| `DIMZIN` | 主测量十进制零抑制位 `4/8`（既有行为；`1/2/3` 英尺英寸位仍无操作） |
| `DIMLFAC` | 主测量缩放；**不作用于角度**；不缩放 `DIMTP/DIMTM`；换算单位基于缩放后 nominal |
| `DIMDSEP` | 小数分隔符（主测量/公差/换算/角度十进制度统一使用） |

**默认行为**：`DIMTOL`/`DIMLIM`/`DIMALT` 默认关，`DIMTFAC` 默认 `1.0`，`DIMADEC` 默认 `0`（与
`cad_db::DimStyle::standard_metric` 的公制 Standard 一致）。非角度标注的默认文本逐字不变；角度默认
由 `DIMDEC` 改为官方 `DIMADEC=0`（整数角度既有测试 `45°/90°/135°/270°` 不变）。

## 快照与持久化

`cad_domain::DimensionTextFormat`（`DimensionStyleValues::text_format`）承载上述 19 个字段；
`cad_db::DimStyle::resolved` 填充并做范围/有限性清洗；DIMSTYLE 表已有这些列（minor 71/73），
无需新表键。`cad:Dimension.style.text_format` 在 `.ymodel` 中**稀疏**写入（仅非默认时），
新增 `FORMAT_MINOR = 123`、`cad-store-zip` 常量/断言、`document_minor` 判断、
`has_dimension_text_format` 与读门 `dimension_text_format_gate`（低 minor 带 `style.text_format`
按 `unsupported_minor` 拒绝，不伪装成 invalid document），并同步 25 个 `*_minor` 测试与 archive
断言从 122 到 123。**assoc-dims lane 约定占用 124**，主控合并时注意两者顺序。

`cad-connector-acadrust` 的 `db_dim.rs` 早已把 DXF/DWG `DimStyle` 的全部字段映射进 `cad_db::DimStyle`；
本次只改 `export/dimension.rs::dimstyle_entry` 让 19 个变量从**实体快照**写进引用标注的 DIMSTYLE 记录
（非追溯语义），以及内容块中带 `\H/\S/\P` 的文本按 MTEXT 写出（避免单行公差的高度域被 TEXT 原样显示）。
`imported_ext.rs` 经 `DimStyle::with_overrides` + `resolved` 自动把 DSTYLE 的 `DIMTOL/DIMALT/DIMAUNIT`
等覆盖带进快照。

## 测试（合并后运行）

- `cargo test -p cad-domain dimension_tests::text_format`：
  `dimtol_symmetric_and_deviation_text_uses_the_official_signs`,
  `dimtfac_scopes_the_tolerance_and_limit_text_height`,
  `dimlim_maximum_over_minimum_and_lim_precedence`,
  `dimalt_appends_a_bracketed_second_line`,
  `dimalt_with_tolerance_uses_the_alternate_tolerance_fields`,
  `dimpost_prefix_suffix_reset_and_tolerance_suffix`,
  `dimrnd_rounds_the_nominal_of_the_new_paths`,
  `dimzin_decimal_bits_suppress_leading_and_trailing_zeros`,
  `angular_dimaunit_dimadec_dimazin_format_the_text`,
  `angular_degrees_minutes_seconds_format_and_carry`,
  `text_format_degradations_are_named`
- `cargo test -p cad-domain dimension_text_format_snapshot_round_trips_through_the_payload` /
  `a_default_text_format_writes_no_key_and_an_absent_key_decodes_to_default` /
  `a_present_text_format_object_is_strictly_decoded`
- `cargo test -p cad-db angular_fields_feed_the_resolved_text_format_snapshot` /
  `batch_a2_fields_feed_the_resolved_text_format_snapshot`（原 stored-only 断言按新语义更新；
  `DIMTOLJ`/`DIMFRAC` 仍为 stored-only 并保留断言）
- `cargo test -p cad-store-zip --test dimension_text_format_minor` 4 个用例（123 档/普通 4 档/低档带键拒绝/低档无键可开）
- `cargo test -p cad-connector-acadrust tests_dim_text_format::`
  `a_single_line_tolerance_height_scope_round_trips_through_dxf` /
  `a_tolerance_and_alternate_snapshot_round_trips_through_dxf` /
  `a_default_dimension_keeps_the_old_text_and_does_not_stamp_the_new_tier`
- `cargo test -p cad-app dimstyle_text_format`：
  `dimstyle_modify_tolerance_reaches_new_dimension_text` /
  `dimstyle_modify_limits_and_mutual_exclusion_reach_text` /
  `dimstyle_modify_alternate_units_reach_new_dimension_text` /
  `dimstyle_modify_dimatf_keeps_an_existing_dimensions_text` /
  `dimstyle_set_current_style_selects_the_text_format_for_new_dimensions`
- 旧默认回归：`resolve_measurement_text_suppresses_trailing_zeros`、`dimrnd_*`、`dimpost_*`、
  `flange_dimension_display_is_the_synthesis_of_its_own_definition` 等未改断言。

静态门禁已运行：`check-file-size.py`、`check-file-naming.py`、`check-architecture.py`、
`git diff --check` 均通过；所有改动 `.rs` 已 `rustfmt --edition 2021 --config skip_children=true`。
**`cargo test/check/clippy`、`npm`：NOT RUN（本 lane 禁止）**。

## 具名边界

- `DIMTOLJ`（公差堆叠相对主文字的垂直对正）未消费：`DimensionTextFormat` 不含该字段，
  DIMSTYLE 表仍保存/往返，文本合成不消费（`standard_metric` 测试保留 stored-only 断言）。
- `DIMFRAC` 及非十进制 `DIMLUNIT`/`DIMALTU` 不渲染（回落十进制并 `Partial` 报告）。
- 角度公差/极限不合成（`unit_degradation` 对角度 + `DIMTOL/DIMLIM` 报 `Partial`）；`DIMALT` 按官方不用于角度。
- 公差/极限/换算的版式是纯文本近似：偏差用两行（`main +upper` / `lower`）、极限两行、换算块另起
  `[ ]` 行（偏差/极限换算各带方括号）；真实 AutoCAD 的右对齐堆叠分数/垂直对正不声称为像素等价。
  `DIMTOLJ` 与 MTEXT `\S` 堆叠布局的差异如实记录。
- 角度 `DIMAUNIT 2/3`、`DIMALTU != 2` 降级在导入/导出报告；`DIMAZIN` 只作用于十进制度。
- `DIMGAP < 0` 的 Basic 框、`DIMTMOVE`/`DIMUPT` 等其它文字布局变量不在本 lane 范围。
- 用户文字覆盖（DXF 组 1）存在时：`<>` 只替换主测量（经 `DIMPOST` 套用的数值），公差/极限/换算单位不附加（沿用既有覆盖语义；与 AutoCAD 交互未逐项对照，声明）。
