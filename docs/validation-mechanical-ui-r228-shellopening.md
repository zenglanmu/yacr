# 机械设计域能力复刻第 228 轮：`SHELLBOX` 开口面持久化到特征历史并在重建链重放（lane `shellopening`）

`SHELLBOX` 选中的非默认开口面（`+X`/`-X`/`+Y`/`-Y`/`-Z`）现在记录到特征历史的 shell
行 `opening` 键；`FEATUREEDIT`、`FEATURESUPPRESS`/`FEATUREUNSUPPRESS`、`FEATUREDELETE`、
`FEATUREREORDER`、`ROLLBACK`/`ROLLFORWARD` 与保存重开经 `rebuild_feature_chain` 按记录的
开口面重建（缺省 `+Z`），而不是硬编码回 `DEFAULT_OPENING`。这是真实修复：此前非 `+Z`
开口的壳在编辑壁厚/抑制解除/回滚/重开后几何会被静默重建为 `+Z` 开口。

`.ymodel` 新增可选 feature-history 行键 `"opening"`，`FORMAT_MINOR` 从 97 升到 **98**；
仅当存在带 `opening` 的行时写 98，旧档/默认 `+Z` 开口的 shell 行不抬高 minor。无新命令
ID/i18n/前端/插件/依赖。

分支 `solidworks/r228-shellopening`，基于 main `1f49d8a63`（含前 227 轮全部工作）。

**本 lane 未运行任何 cargo test/build/check、npm test/build/tsc 或截图**；只编辑文件，并在
改动 Rust 文件上运行了 `rustfmt --edition 2021`（纯格式化）与 `rustfmt --edition 2021 --check`
（通过，也证明改动语法可解析）。主控验证命令见 §7。

## 1. `opening` 记录 / 默认 / 解析规则

- `FeatureHistoryRow`（`crates/cad-app/src/feature_history.rs`）新增
  `pub opening: Option<String>`：
  - shell 行非默认开口存规范标签（`+X`/`-X`/`+Y`/`-Y`/`+Z`/`-Z`）；
  - `None` = 默认 `+Z` 开口，或旧档（minor ≤ 97）行，或非 shell 行；
  - `record`/`record_symmetric` 生成的行 `opening: None`；新增
    `pub(crate) fn record_shell(rows, target, wall, opening: Option<&str>)`（`SHELLBOX` 改用），
    `opening != DEFAULT_OPENING` 时传 `Some(opening.label())`，默认 `+Z` 传 `None`。
- `live_rows` / `to_json` 克隆并保留 `opening`；`to_json` 仅对 `operation == Shell` 且
  `opening = Some(label)` 写 `"opening": label`（默认 `+Z` 与非 shell 行不写键）。
- `from_json`：允许键集合新增 `"opening"`；值必须是六个规范标签之一（**精确大写**，
  `+x`/`+W`/`+Z ` /空串等拒绝），否则 `feature_history.opening: ...`；只有 `Operation::Shell`
  行可带 `opening`（非 shell 行带 `opening` 拒绝，同一 `feature_history.opening` 前缀）；
  非字符串拒绝 `feature_history.opening: row {index} is not a string`；旧 JSON 无键 → `None`。
- `FaceAxis` 已有 `PartialEq, Eq`，新增
  `pub(crate) fn parse_opening_label(&str) -> Option<FaceAxis>`（`app_shell/shell_wall_ratio.rs`），
  经 `app_shell.rs` re-export；`feature_history::from_json` 与 `feature_rebuild` 共用它做
  规范解析（标签 → `FaceAxis{axis, positive}`）。
- `SHELLBOX` 诊断 `shell.applied` 文案不变（仍含开口面标签）。

## 2. 重建链如何保持开口

- `crates/cad-app/src/feature_rebuild.rs` Shell 分支：从 `row.opening.as_deref()` 解析
  开口，`None` → `crate::app_shell::DEFAULT_OPENING`，`Some(label)` →
  `parse_opening_label(label)`，无效标签报
  `CadError::InvalidInput("feature.rebuild_shell_opening: ...")`（在调用内核前拒绝，零写入）；
  `rebuild_shell_brep(modeler, stamp, brep, wall, opening)` 以该 `FaceAxis` 调
  `cavity_box(extents, wall, opening)`（不再硬编码 `DEFAULT_OPENING`）。
- `crates/cad-app/src/app_shell/opening_face.rs`：`rebuild_shell_brep` 签名新增
  `opening: FaceAxis`，文档更新（缺省 `+Z` 由调用方给出）。
- 全部重建路径共用 `Application::rebuild_feature_chain`，`source_rows` 克隆自
  `session.feature_history`（含 `opening`）：
  - `FEATUREEDIT`（`app_extrude/body_display_bounds.rs`）：传 `&session.feature_history`；
    仅回写 `stored.value`，`opening` 不动；
  - `FEATURESUPPRESS`/`FEATUREUNSUPPRESS`（`feature_suppress.rs`）：`rows_after` 克隆行、
    只改 `suppressed` 标志，重建前缀/全链时保留 `opening`；
  - `FEATUREDELETE`/`FEATUREREORDER`（`app_feature_delete.rs`/`app_feature_reorder.rs`）：
    `live_rows` 与行克隆都保留 `opening`；
  - `ROLLBACK`/`ROLLFORWARD`（`app_feature_rollback.rs`）：`live_feature_history` →
    `live_rows` 保留 `opening`；
  - 保存重开：`to_json` 写 `opening`，`install_snapshot` 经 `from_json` 严格校验后装回。
- 修复后几何（40×30×20 基准、wall w、`+X` 开口）：型腔 x∈[w,40]、
  y∈[w,30-w]、z∈[w,20-w]；w=2 → 体积 8192（默认 `+Z` 为 7152）；w=3 → 11568
  （默认 `+Z` 为 10128）；w=4 → 14496。

## 3. `.ymodel` minor 98：写入 / 读门 / 测试

- `crates/cad-db/src/snapshot/has_bom_rollup.rs`：新增
  `pub fn has_feature_history_shell_opening(&self) -> bool`（`TableKind::FeatureHistory` 任一行
  `row.get("opening")` 为非 null 字符串；参照 `has_feature_extrude_symmetric`）。
- `crates/cad-store-zip/src/minor/format_minor_plain.rs`：新增
  `pub(crate) const FORMAT_MINOR_FEATURE_HISTORY_SHELL_OPENING: u32 = 98;`；
  `const _` 链断言 97+1 == 98；`document_minor()` 最前新增 tier：存在 `opening` 键 →
  返回 98，否则继续旧 tier（默认 shell 行仍 38、普通文档仍 4、其它功能 tier 不变）。
- `crates/cad-store-zip/src/minor.rs`：文档 minor 表新增 98 行；re-export 新常量；顶层测试
  `the_top_tier_is_the_format_minor` 改为 98 == `cad_domain::ymodel::FORMAT_MINOR` 且
  97 == 98 − 1。
- `crates/cad-domain/src/ymodel/mod.rs`：`FORMAT_MINOR: u32 = 98` + 98 tier 文档段。
- 低 minor 读门：新文件 `crates/cad-store-zip/src/read/feature_history_opening_gate.rs`
  （从 `max_entry_bytes.rs` 抽出以保持 ≤1000 行，仿 `pierce_ellipse_segment_gate.rs`）：
  `minor < 98 && snapshot.has_feature_history_shell_opening()` →
  `StoreError::new(markers::UNSUPPORTED_MINOR, ...)`，消息含
  `an applied feature-history row in tables/feature-history.json carries an \`opening\` that only minor 98 models; refusing rather than silently rebuilding the shell with the default +Z opening`；
  `read.rs` 声明模块，`max_entry_bytes.rs` 在 symmetric gate 之后调用一行。
- 新测试 `crates/cad-store-zip/tests/feature_history_shell_opening_minor.rs`
  （参照 `extrude_symmetric_minor.rs`，5 个测试，193 行）：
  - 非默认开口（`+X`/`-X`/`+Y`/`-Y`/`-Z`）→ manifest minor == 98，读回行保留 `opening`；
  - 无 `opening` 的 shell 行 → minor == 38，行无 `opening`；
  - 空文档 → minor == 4；
  - minor 97 归档带 `opening` → 读拒绝，marker == `ymodel.unsupported_minor`，消息含
    `opening`、`98`、`+Z`；
  - minor 97 归档无 `opening` → 正常打开。

## 4. 改动文件（行数）

| 文件 | 行数 |
|---|---|
| `crates/cad-app/src/feature_history.rs` | 687 |
| `crates/cad-app/src/feature_rebuild.rs` | 377 |
| `crates/cad-app/src/app_shell.rs` | 43 |
| `crates/cad-app/src/app_shell/shell_wall_ratio.rs` | 346 |
| `crates/cad-app/src/app_shell/opening_face.rs` | 253 |
| `crates/cad-app/src/tests/drawing/shell_opening_history.rs`（新） | 546 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 663 |
| `crates/cad-app/tests/feature_history_roundtrip.rs` | 318 |
| `crates/cad-app/tests/extrude_cut_rebuild.rs`、`feature_rollback_marker.rs`、`src/tests/drawing/extrude_profile/{rebuild_chain,feature_delete,feature_reorder,midplane,rollback,feature_suppress}.rs`（字面量补 `opening: None`） | ≤ 原行数 +3 |
| `crates/cad-host/src/tests/mechanical/{a_suppressed_feature_hides_its_body_and_filters,body_entity}.rs`（字面量补 `opening: None`） | 原行数 +6/+3 |
| `crates/cad-cli-tools/tests/solid_shell_opening.rs`（新） | 436 |
| `crates/cad-db/src/snapshot/has_bom_rollup.rs` | 200 |
| `crates/cad-store-zip/src/minor.rs` | 413 |
| `crates/cad-store-zip/src/minor/format_minor_plain.rs` | 913 |
| `crates/cad-store-zip/src/read.rs` | 271 |
| `crates/cad-store-zip/src/read/max_entry_bytes.rs` | 986（≤1000） |
| `crates/cad-store-zip/src/read/feature_history_opening_gate.rs`（新） | 33 |
| `crates/cad-store-zip/tests/feature_history_shell_opening_minor.rs`（新） | 193 |
| `crates/cad-domain/src/ymodel/mod.rs` | 583 |
| `AGENTS.md` | feature-history 句补 `opening`/minor 98 |
| `docs/ymodel/reference.md`、`docs/ymodel/zh-CN/reference.md` | FeatureHistory 行标注 symmetric 85 / shell opening 98 |

无新命令 ID/i18n/前端/插件/依赖；`docs/compatibility.md`、`docs/mechanical-command-target.md` 未改（主控维护）。

## 5. 旧测试同步（旧 → 新）

- 12 个 `.ymodel` minor 测试的顶层 pin：
  `assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 97);` → `98`
  （`pierce_ellipse_minor.rs`、`pierce_arc_minor.rs`、`tangent_constraint_minor.rs`、
  `symmetric_lines_minor.rs`、`midpoint_arc_minor.rs`、`fix_constraint_minor.rs`、
  `pierce_ellipse_arc_minor.rs`、`tangent_side_minor.rs`、`constraint_more_minor.rs`、
  `tangent_ellipse_minor.rs`、`pierce_constraint_minor.rs`、`symmetric_radials_minor.rs`）。
- `crates/cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`：
  `assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 97, "... to 97")` →
  `98`，消息末尾追加 `; the applied feature-history shell \`opening\` face to 98`。
- 所有 `FeatureHistoryRow { ... }` 字面量（跨测试与 `feature_history.rs` 内部构造合计 38 处；
  新增的 `shell_row` 测试辅助带 `opening` 参数）补 `opening: None`：`feature_history.rs` 内部构造、`cad-host/src/tests/mechanical/{a_suppressed_feature_hides_its_body_and_filters,body_entity}.rs`、
  `cad-app/tests/{extrude_cut_rebuild,feature_history_roundtrip,feature_rollback_marker}.rs`、
  `cad-app/src/tests/drawing/extrude_profile/{rebuild_chain,feature_delete,feature_reorder,midplane,rollback,feature_suppress}.rs`。
  无精确 JSON 断言需要放宽（`opening` 为 None 时不写，旧输出不变；现有 minor 85/97 测试行为不变）。

## 6. 新增测试矩阵

- `crates/cad-app/src/feature_history.rs` 单元测试（库内）：
  - `record_shell_stores_the_opening_label_and_leaves_the_default_empty`
  - `an_opening_key_is_written_only_for_a_shell_row_that_carries_one`
    （写/读/live_rows 保留、默认不写、非 shell 不写）
  - `from_json_accepts_every_canonical_opening_label`（6 个标签）
  - `from_json_rejects_a_noncanonical_or_non_shell_opening`（非规范/小写/空/非字符串/
    非 shell 带 opening 全部 `feature_history.opening:`）
  - `an_old_shell_row_without_an_opening_decodes_as_the_default`
  - `an_undone_extrude_value_is_rederived_from_the_body`（原有，补 `opening: None`）
- `crates/cad-app/tests/feature_history_roundtrip.rs`（集成，经 `HostController`）：
  `a_shell_opening_saves_and_reloads_and_default_rows_omit_it`——`opening: "+X"` 写出、
  `has_feature_history_shell_opening()` 为真、重开保留；
  默认 `+Z` 行不写 `opening` 键且 predicate 为假。
- `crates/cad-app/src/tests/drawing/shell_opening_history.rs`（fake modeler 记录
  `PrimitiveSpec`/boolean/extrude 调用，单元测试；选 +X 面→`SHELLBOX`）：
  - `shellbox_records_a_selected_side_opening_and_opens_that_face`（行 `opening == Some("+X")`、
    壁厚 0.1、腔体型腔 origin/length/width/height 精确为 +X 开口：origin (0.1,0.1,0.1)、
    length 1.0、width 0.8、height 0.8）
  - `a_side_opening_diagnostic_names_the_removed_face`（`shell.applied` 含 `+X`）
  - `shellbox_without_a_face_selection_keeps_the_default_top_opening`（行 `opening` 为 None、
    诊断含 `+Z`、腔体 +Z 精确尺寸 0.8/0.8/1.0 且 origin z=0.1）
  - `feature_edit_rebuilds_the_recorded_side_opening_not_the_default_top`
    （`FEATUREEDIT` 0.1→0.2：行保持 `Some("+X")`/value 0.2、重建腔体 origin (0.2,0.2,0.2)、
    length 1.0、width 0.6、height 0.6；extrude 调用 2 次、cavity 2 次）
  - `feature_edit_without_a_recorded_opening_rebuilds_the_default_top_opening`
  - `feature_edit_refuses_an_unknown_recorded_opening_without_writing`
    （`feature.rebuild_shell_opening:`；无 revision/undo/几何变化，行原样）
  - `suppress_and_unsuppress_rebuild_the_recorded_side_opening`
    （抑制跳过一次 cavity、`opening` 保持；解除抑制重放 +X 腔体）
  - `rollback_and_rollforward_rebuild_the_recorded_side_opening`
    （回滚到 base 跳过 cavity；前滚重放 +X 腔体）
- `crates/cad-cli-tools/tests/solid_shell_opening.rs`（**真实 `solidcore`**，新文件）：
  - `shellbox_on_a_selected_plus_x_face_records_and_uses_that_opening`
    （40×30×20，wall 2，`+X` 开口体积 **8192**，与默认 `+Z` 7152 相差 >100）
  - `feature_edit_replays_the_plus_x_opening_and_keeps_the_label`
    （wall 3 → 体积 **11568**；与默认 `+Z` 10128 相差 >100）
  - `a_reopened_plus_x_shell_chain_keeps_the_opening_and_rebuilds_again`
    （快照 `has_feature_history_shell_opening()` 为真；重开后 wall 2 体积 8192；
    `FEATUREEDIT` wall 4 → **14496**；行保持 `Some("+X")`）
  - `suppress_unsuppress_rollback_and_rollforward_replay_the_plus_x_opening`
    （抑制/回滚到 24000；解除抑制/前滚回 8192；行保持 `Some("+X")`）
  - `a_default_top_shell_records_no_opening_and_keeps_the_old_chain`
    （整选 shell 行 `opening` None；体积 7152；`FEATUREEDIT` wall 3 → 10128；
    行仍 None）
- `crates/cad-store-zip/tests/feature_history_shell_opening_minor.rs`（5 个测试，见 §3）。

## 7. 主控验证命令（本 lane 全部 NOT RUN）

```bash
cargo test -p cad-app --lib feature_history --locked
cargo test -p cad-app --lib shell --locked
cargo test -p cad-app --lib feature --locked
cargo test -p cad-app --test feature_history_roundtrip --locked
cargo test -p cad-store-zip --test feature_history_shell_opening_minor --locked
cargo test -p cad-store-zip --test extrude_symmetric_minor --locked
cargo test -p cad-store-zip --test feature_history_minor --locked
cargo test -p cad-store-zip --locked            # 覆盖 12 个全 minor pin 更新 + archive 测试
cargo test -p cad-cli-tools --test solid_shell_opening --locked
cargo test -p cad-cli-tools --test solid_feature_edit_shell --locked
cargo test -p cad-cli-tools --test solid_feature_suppress_geometry --locked
cargo test -p cad-host --lib mechanical --locked
cargo check -p cad-app -p cad-db -p cad-store-zip --all-targets --locked
cargo clippy -p cad-app -p cad-db -p cad-store-zip -p cad-domain -p cad-cli-tools -p cad-host --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-architecture.py
```

未运行：`cargo test --workspace --locked -- --test-threads=1` 全量、全量 clippy、npm/web/wasm、
其它平台、真实宿主运行/截图、真实 GPU/物理显示器验收。

## 8. 证据边界与风险点

- 本轮“完成”仅为源码编辑 + `rustfmt --check`（语法可解析、格式通过）；**未运行任何 cargo
  test/build/check、npm 或截图**，真实内核测试是否能通过由主控运行结果为准。
- 新增错误文案 `feature.rebuild_shell_opening`（重建遇到无效历史标签）与
  `feature_history.opening`（反序列化非法/非 shell opening）；未新增诊断消息码；
  两者复用 `CadError::InvalidInput` 文本。
- 真实内核测试 `solid_shell_opening.rs` 依赖真实 tessellator 为 EXTRUDE 生成的显示网格
  带 `face_sources`（与既有 `solid_shell.rs` 的 BOX 面选择同路径）；若主控运行发现 EXTRUDE
  产出 body 的 face_sources 与 BOX 路径不同，需回退该测试为 fake modeler 覆盖（cad-app
  的 `shell_opening_history.rs` 已独立覆盖同一逻辑）。
- 默认 `+Z` 行与旧档的 minor 仍为 38（无 `opening` 键），不抬高档位；非默认开口才写 98。
- `max_entry_bytes.rs` 现为 986 行（距 1000 上限余 14 行），新读门已抽到
  `read/feature_history_opening_gate.rs`；后续改动 `max_entry_bytes.rs` 前需注意行数门。
- 未改 `docs/compatibility.md`/`docs/mechanical-command-target.md`（主控维护）。
