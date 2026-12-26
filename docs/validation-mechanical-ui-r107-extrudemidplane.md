# 第 107 轮机械设计域：拉伸/拉伸切除的“两侧对称（中面）”选项 `extrudeSymmetric`

分支：`solidworks/r107-extrudemidplane`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r107-extrudemidplane`，基于 main `2740c4940`，
含第 106 轮全部工作）。本文件只记录事实与边界。

**本 lane 的测试/编译/构建/tsc/截图与门禁脚本均 NOT RUN**：只编辑了源码、测试与文档，所有
验证由主控统一运行。仅对编辑过的 Rust 文件执行过 `rustfmt --edition 2021`（成功），另运行了
静态的 `python3 scripts/check-file-size.py`（通过）、`python3 scripts/check-file-naming.py`
（通过）与 `python3 scripts/check-i18n.py`（通过，10922 keys / 2 catalogs）。未运行任何
`cargo test`/`cargo build`/`cargo check`/`npm test`/`npm run build`/`npx tsc`/截图命令，也
未运行 `cargo fmt --all -- --check` 或 clippy。

## 参数语义

- 新工具参数 `ToolParameter::ExtrudeSymmetric`：
  - 稳定键 `"extrudeSymmetric"`，`ToolParameter::ALL`/`COUNT` 追加到末尾（slot 70，总数
    71），默认 `ToolValue::Number(0.0)`，`ToolValueKind::Number`。
  - 只接受数字 `0`（单侧，默认）或 `1`（两侧对称）：
    `ToolParameter::validate` 用 `closed_choice(&[0.0, 1.0], "0 (one side) or 1 (both sides)")`，
    分数/负数/越界/非有限/非数字 kind 都按 `InvalidInput` 明确拒绝，不夹取、不折算。
  - 授权命令：`Extrude` 与 `ExtrudeCut`（两者都 Work-only；Viewer 下设置被既有
    `PermissionDenied` 拒绝）。`ExtrudeDistance` 原授权不变（仍只属于 `Extrude`）。
  - 命令层读取 `extrude_symmetric(session)`：`0` → 单侧，`1` → 对称；其它存储值（含非数字
    kind）返回稳定拒绝
    `extrude.symmetric_invalid: the extrude symmetry flag must be 0 (one side) or 1 (both sides)`。
    正常经工具参数通道写入时 `validate` 已先拒绝非法值，该命令层检查是针对被强制写入的
    会话状态（`force_tool_parameter`）的防御性检查。
- `EXTRUDE`（`app_extrude/edge.rs`）：
  - `extrudeSymmetric=0`：旧行为逐字不变——方向由 `ExtrudeDistance` 符号决定（正 `+Z` / 负
    `-Z`），距离为绝对值，轮廓不平移，诊断文本与 feature 行 `value`（有符号距离）不变。
  - `extrudeSymmetric=1`：忽略距离符号，总长 `total = |distance|`；轮廓沿平面法向平移
    `-total/2`（世界 `-Z`），再沿 `+Z` 以距离 `total` 单次 `ExtrudeProfile`。几何上关于轮廓
    平面两侧各 `total/2`。失败诊断单侧路径逐字不变；对称路径的 `extrude.applied` 文本为
    `... by <total> symmetrically about the profile plane ...`。
  - 距离与对称标志都在 `profile_from_refs`/kernel 之前校验；`extrude.symmetric_invalid`、
    `extrude.distance_invalid`、profile 拒绝与既有 modeler/忙检查仍发生在任何写入之前。
- `EXTRUDECUT`（`app_extrude/extrude_cut_selected.rs`）：
  - **源码事实**：`EXTRUDECUT` 是 through-all，**不读取** `ExtrudeDistance`；距离与方向由
    目标体显示包围盒与轮廓平面高度计算（本文件所述语义以该事实为准，而不是任务说明里对
    cut 使用距离参数的假设）。
  - `extrudeSymmetric=0`：旧行为逐字不变（单侧 through-all：`up = profile_z <= center_z`，
    `distance = reach + margin`，方向 `up ? +Z : -Z`，其中
    `margin = max((max.z - min.z) * 0.25, 1.0)`）。
  - `extrudeSymmetric=1`：仍保证“穿透整个目标”：取轮廓平面到目标两侧的较大距离
    `reach = max(|max.z - profile_z|, |profile_z - min.z|)`，令
    `total = 2 * (reach + margin)`，轮廓平移 `-total/2`，沿 `+Z` 一次 `ExtrudeProfile`，
    再一次 `Boolean Subtract`。刀具关于轮廓平面两侧对称，且仍覆盖目标整个 Z 范围及原有
    margin。`total` 仍受 `(0, MAX_EXTRUDE_DISTANCE]` 校验，否则
    `extrudecut.distance_invalid`。
  - `extrudecut.applied` 单侧文本逐字不变；对称路径文本为
    `... symmetrically (<total> total about the profile plane) ...`。
- 轮廓法向：`profile_from_refs` 只接受 XY 平行平面（链 z 常量或 circle 法向 `±Z`），因此
  统一平移 helper 沿世界 Z 平移；**不支持倾斜平面面 profile**（既有拒绝
  `extrude.not_planar` / `extrude.profile_unsupported` 不变）。
- 几何 helper（`app_extrude/midplane.rs`）：`translate_curves_z(curves, dz)` 对
  `BrepCurve::{Line, Circle, Arc}` 平移全部 z（点/圆心/端点），`normal`/`u_dir` 不变；
  `BrepCurve::Unsupported` 返回 `extrude.profile_unsupported` 拒绝（正常 profile 构造器
  不会产生它）。`symmetric_extrusion(...)` 统一实现“总长 `|d|`、`-total/2` 平移、`+Z`
  单次拉伸”。
- 回归边界：`tool-parameter-specs` 镜像更新——`draw.extrude` owner keys 为
  `['extrudeDistance', 'extrudeSymmetric']`；`extrudeSymmetric` 是闭集 `0/1` 的选择控件
  （标签 `status.tool_parameter.extrude_symmetric.{one_side,both_sides}`）；`cad_status`
  的 `CadToolParams` 新增 `extrude_symmetric: Option<f64>`，仅在 `draw.extrude` 活动时投影
  （EXTRUDECUT 无 draw tool，故不投影该参数；见“边界与风险”）。

## Feature history / `.ymodel` 决定

- 采用“加 additive 行字段 + 升 minor”：`FeatureHistoryRow` 新增 `pub symmetric: bool`；
  `feature_history::to_json` 仅在 `true` 时写 `"symmetric": true`（单侧行逐字不变），
  `from_json` 接受布尔 `symmetric`（非布尔按 `feature_history.symmetric` 拒绝，缺省
  `false`），未知键仍严格拒绝；`record` 保持旧签名（默认 `false`），新增
  `record_symmetric(...)` 供 EXTRUDE/EXTRUDECUT 写入创建时的对称性。
- EXTRUDE 的 feature 行：对称创建时 `symmetric=true`、`value=Some(|distance|)`（总长，恒为
  正）；单侧时旧值有符号不变。EXTRUDECUT 对称创建时 `symmetric=true`、`value=Some(total)`；
  单侧不变。
- `rebuild_feature_chain`（`FEATUREEDIT`/`FEATUREDELETE`/`FEATUREREORDER`/`ROLLBACK` 的
  重放）从行字段读取 `symmetric`：基础 extrude 调 `extrude_brep(..., base_row.symmetric)`，
  下游 cut 调 `cut_brep(..., row.symmetric)`。对称 extrude 的编辑值取绝对值后作为总长；
  对称 cut 的编辑值作为两侧总长（与创建时记录的总长同义），重建时同样 `-total/2` 平移、
  `+Z`、单次 `ExtrudeProfile`；单侧路径逐字保持旧逻辑。工具参数不持久化，因此重放不读
  会话 `extrudeSymmetric`（测试中创建后把会话参数重置为 0 仍能对称重放）。
- `.ymodel` minor **85**：
  - `cad_domain::ymodel::FORMAT_MINOR` 84 → 85；`FORMAT_MINOR_EXTRUDE_SYMMETRIC = 85`，
    链断言与 `minor.rs` 文档表/顶端断言同步。
  - `document_minor`：仅当快照任一 feature-history 行 `symmetric == true` 时写 85；单侧行
    仍为 38 档，普通文档仍为 4 档。
  - 读门（`cad-store-zip/src/read/max_entry_bytes.rs`）：`minor < 85` 且存在
    `symmetric: true` 的 feature-history 行 → `ymodel.unsupported_minor` 拒绝（不静默降级
    为单侧）。
  - `has_feature_extrude_symmetric()` 谓词在 `cad-db` 快照层（与 `has_feature_history` 同
    文件），只认布尔 `true`。
- 不新增 `CommandId`/`CommandPayload`/命令名；不触碰 feature-history 旧键语义。

## 测试改动

- 新增 `crates/cad-app/src/tests/drawing/extrude_profile/midplane.rs`（接入
  `extrude_profile.rs` 的 `mod midplane;`，fake modeler 记录请求）：
  - `symmetric_extrude_centers_the_profile_for_either_distance_sign`：`distance=+10/-10`,
    `extrudeSymmetric=1` → 轮廓 4 条线的 z 均为 `-5`，方向 `+Z`，距离 `10`，history
    `symmetric=true`、`value=Some(10.0)`；
  - `a_zero_symmetric_flag_keeps_the_one_sided_signed_extrusion`：`0` → 距离 `2.5`、方向
    `-Z`、轮廓 z 不变、history `symmetric=false`、`value=Some(-2.5)`；
  - `symmetric_extrude_also_centers_a_circle_profile`：圆 profile 圆心 z 平移 `-3`；
  - `an_out_of_domain_symmetric_flag_is_refused_before_the_kernel`：`2`/`-1`/`0.5`/`Flag(true)`
    经 `force_tool_parameter` 写入后命令返回 `extrude.symmetric_invalid`，零 revision、
    零 modeler 调用、零 history 行；
  - `a_symmetric_extrude_cut_centers_the_cutter_about_the_profile_plane`：unit box（z∈[0,1]）
    + 矩形 profile z=0，对称 cut → 刀具轮廓 z 均为 `-2`、`+Z`、`distance=4.0`（2×(1+1)）、
    one Subtract、history `BooleanSubtract`/`symmetric=true`/`value=Some(4.0)`；
  - `feature_edit_replays_a_symmetric_extrude_as_symmetric`：创建对称 10 → 重置会话参数为 0
    → `FEATUREEDIT` 改 4 → 重建调用轮廓 z `-2`、`+Z`、距离 4，history 仍 `symmetric=true`、
    `value=Some(4.0)`；
  - `feature_edit_replays_a_symmetric_cut_about_its_profile_plane`：种子链 base extrude +
    对称 cut（value 4）→ `FEATUREEDIT` cut 改 3 → 刀具轮廓 z `-1.5`、距离 3、base 仍单侧，
    history `symmetric=true`、`value=Some(3.0)`。
  - `line_a.rs` 的 `CutCall::Extrude` 增加 `profile: Vec<BrepCurve>` 捕获；`exact_target.rs`
    的既有单侧 cut 断言与 `rebuild_chain.rs` 断言同步（`feature_delete.rs`/`rollback.rs`
    中原 `assert_eq!` 精确比较改为对同一组字段的 `matches!`，仍校验 curves/direction/
    distance）。
- 工具参数：
  - `draw_tool/parameter/tests/line_dimensions_are_appended_after_every_existin.rs`：追加
    `ExtrudeSymmetric` 键/回环/index 70/kind/default 与 `0`/`1` 接受、`-1`/`0.5`/`2`/NaN/
    ∞/`Flag` 拒绝断言；
  - `the_hatch_pattern_index_is_a_one_based_closed_se.rs`：`COUNT`/`ALL.len()` 70 → 71
    （注释同步）；
  - `host/tests/tool_parameter.rs` 新增 `extrude_symmetric_is_a_work_only_extrude_and_cut_parameter`：
    Work 模式接收 `1`，非法值 `InvalidInput` 且不改变存储值，Viewer 模式 `PermissionDenied`；
  - `crates/cad-ui-core/src/session/tests/tests_typed_dimensions.rs`：EXTRUDE 活动时
    `params.extrude_symmetric == Some(0.0)`，设为 `1` 后为 `Some(1.0)` 且 JSON
    `extrudeSymmetric` 为 `1.0`；非 EXTRUDE 工具为 `None`/JSON `null`。
  - `crates/cad-ui-core/src/session/status/tool_params.rs` 新增字段、`tool.rs` 投影与
    Measuring 的 `None`、events 测试字面量同步。
- 持久化：
  - `crates/cad-app/src/feature_history.rs` 单测字面量补 `symmetric: false`；
  - 新增 `crates/cad-app/tests/feature_history_roundtrip.rs`
    `a_symmetric_flag_saves_and_reloads_and_one_sided_rows_omit_it`：快照含
    `"symmetric": true`、重开保留、单侧行不写该键；
  - 新增 `crates/cad-store-zip/tests/extrude_symmetric_minor.rs`：对称行写 85 并 round-trip、
    单侧行（无键或 `false`）保持 38、普通文档 4、minor-84 携带对称行拒绝
    `unsupported_minor`、minor-84 无该标志仍可打开；
  - `crates/cad-store-zip/tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs`：
    `FORMAT_MINOR` 断言 84 → 85 并追加说明；
  - 所有 `FeatureHistoryRow` 结构体字面量（cad-host 测试 9 处、cad-app 测试/库若干）补
    `symmetric: false`，不改变断言语义；
  - `crates/cad-store-zip/src/minor.rs` 顶端档位断言、文档表、re-export 同步；
    `format_minor_plain.rs` 链断言与 `document_minor` 最先判定同步；
    `read/max_entry_bytes.rs` 读门同步；`cad-db` 快照谓词新增。
- i18n：`crates/cad-ui-core/i18n/{zh-CN,en}.json` 成对新增
  `status.tool_parameter.extrude_symmetric`、`.one_side`、`.both_sides`、`.hint`（4 键 × 2）；
  前端 `tool-parameter-owners.ts`、`tool-parameter-specs-geometry.ts` 与
  `apps/desktop-ui/test/tool-parameters.test.ts`（新增闭集投影测试、spec 键清单加入
  `extrudeSymmetric`）。

## 主控待运行命令（全部 NOT RUN）

```bash
cargo test -p cad-app extrude_profile --locked
cargo test -p cad-app extrude_symmetric --locked
cargo test -p cad-app tool_parameter --locked
cargo test -p cad-app feature_history --locked
cargo test -p cad-app --test feature_history_roundtrip --locked
cargo test -p cad-ui-core extrude_distance --locked
cargo test -p cad-store-zip extrude_symmetric_minor --locked
cargo test -p cad-store-zip archive_two_writes --locked
cargo check -p cad-domain --all-targets --locked
cargo check -p cad-db --all-targets --locked
cargo check -p cad-app --all-targets --locked
cargo check -p cad-store-zip --all-targets --locked
cargo check -p cad-ui-core --all-targets --locked
(cd apps/desktop-ui && node --test test/tool-parameters.test.ts)
(cd apps/desktop-ui && npx tsc --noEmit)
python3 scripts/check-i18n.py
cargo fmt --all -- --check
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
python3 scripts/check-architecture.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## 边界与风险（NOT VERIFIED 项）

- 所有行为证据来自 fake modeler 的请求捕获，**不是真实 solidcore 内核结果**：真实内核上对称
  拉伸/切割的 B-Rep 朝向、布尔结果、精度与性能 **NOT VERIFIED**。
- EXTRUDECUT 在当前代码里是 through-all、不读 `ExtrudeDistance`。因此对称切割的“总长”
  不是用户距离，而是 `2 * (max(两侧 reach) + margin)` 的计算值（在 history 行 `value` 中
  记录）；这也是与 `FEATUREEDIT` 重建保持一致的依据。把 cut 做成“中面 blind 深度”不在本轮
  范围，且没有对应定长参数。
- 轮廓仅支持 XY 平行平面（链/圆），所以平移基于世界 Z；**倾斜面 profile 的对称切割未实现**
  （沿用 `extrude.not_planar` 等既有拒绝）。`translate_curves_z` 对 `Arc` 也做了平移，但
  `profile_from_refs` 目前不会产生 Arc/Unsupported profile。
- 前端：`extrudeSymmetric` 只在 `draw.extrude` 活动时由既有通用参数栏投影；`EXTRUDECUT`
  没有 draw tool / 状态栏 owner，因此桌面 UI 没有专门的 EXTRUDECUT 参数行（可通过
  `cad_set_tool_parameter` 或先在 EXTRUDE 工具中设置后取消再执行 EXTRUDECUT 设置）。
  这是本轮未新增 cut 专用工具的已知可达性限制。
- 旧版本（≤84）读取含 `symmetric: true` 的 `.ymodel` 会被 minor 门拒绝；这是有意的，
  避免静默按单侧重放。单侧文档 minor 不变。
- 工具参数校验错误文本沿用通道惯例
  `tool parameter 'extrudeSymmetric' must be one of 0 (one side) or 1 (both sides), got ...`；
  命令层防御性检查使用稳定码 `extrude.symmetric_invalid`。两者测试分别覆盖。
- 未做真实 GUI/浏览器/截图/GPU/真机验证；前端改动只有 Node 源码/纯函数契约测试与静态
  i18n 检查（本 lane 均 NOT RUN，由主控运行）。
