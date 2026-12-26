# 第 110 轮机械设计域：`GEOMCONSTRAINT TANGENT`（LINE 与 CIRCLE/ARC 相切，`.ymodel` minor 86）

分支：`solidworks/r110-tangentconstraint`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r110-tangentconstraint`，基于 main `3f730c997`，
含第 109 轮全部工作）。本文件只记录事实与边界。

**本 lane 的测试/编译/构建/tsc/截图与门禁脚本均 NOT RUN**：只编辑了源码、测试与文档，所有
验证由主控统一运行。仅运行了静态的 `python3` JSON 键集校验（`en.json`/`zh-CN.json` 键集一致，
各 10942 键）与对编辑过的 Rust 文件的 `rustfmt --edition 2021`（格式/解析；其中模块文件用
`--config skip_children=true --check` 检查并按 diff 手动同步）。未运行任何 `cargo test`/
`cargo build`/`cargo check`/`npm test`/`npm run build`/`npx tsc`/截图命令，也未运行
`cargo fmt --all -- --check` 或 clippy。

## 求解器原语

- `cad_constraint::Constraint::Tangent { a, b, center, radius, side }`（`crates/cad-constraint/src/solve/constraint.rs`）：
  - 线段 `a -> b` 与圆心点 `center`、半径变量 `radius` 相切；残差一行：
    `signed_distance(center, line(a, b)) - side * radius`。
  - 有符号距离约定：`u = (b - a)/|b - a|`，
    `signed = cross(u, center - a) = u.x*(center.y - a.y) - u.y*(center.x - a.x)`；
    `center` 在 `a -> b` 左侧为正、右侧为负（例如 `a=(0,0), b=(10,0), center=(5,5)` →
    `signed=+5`）。
  - `side ∈ {+1, -1}`：只接受这两个值；其它值（含非有限）在 `residuals` 返回
    `SolveError::InvalidTangentSide`。`side=+1` 要求圆心在左侧距离 `radius` 处；
    `side=-1` 要求右侧距离 `radius` 处。
  - 退化线（`|b - a| <= 1e-12`）沿用 `direction()` 的 `SolveError::Degenerate { a, b }`
    （与 Parallel/Perpendicular/Angle 相同）；半径变量缺省走 `RadiusIndexOutOfRange`。
  - Jacobian 是有限差分（`jacobian.rs` 对 `residuals` 采样），无需解析行。
  - 求解是**局部投影**（有限差分 Gauss-Newton/LM，默认 60 步、容差 1e-9），不保证全局收敛；
    rank < variables 时成功状态为 `UnderConstrained`，仍由应用层接受。
- 求解器测试（`crates/cad-constraint/src/tests.rs`）：
  直线 `y=0` 与圆 `(5,5) r=2` 从远/近初值、`side=±1` 均收敛到
  `|signed - side*radius| < 1e-6`（半径变量也可移动）；退化线、缺半径变量、非法 `side`
  按名拒绝。

## 域行 / 应用层

- `cad_domain::constraint::ConstraintKind::Tangent`（`crates/cad-domain/src/constraint.rs`）：
  - token `"tangent"`、arity 2、`value` 必须为 `None`（带值按既有
    `constraint.value: row N (tangent) is not dimensional` 拒绝）；JSON 行形如
    `{ "kind": "tangent", "entities": [line_id, circle_id] }`（不存 side/value）。
- `SketchConstraint::Tangent`（`crates/cad-app/src/constraint/sketch_constraint.rs`）：
  token `"TANGENT"`、`needs_two() == true`。
- 命令路径（`crates/cad-app/src/constraint/tangent.rs`）：
  - `GEOMCONSTRAINT TANGENT` 需要**恰好两个**选中实体：一个 `SemanticGeometry::Line`
    与一个 `CIRCLE`/`ARC`，顺序任意。
  - 选择边界（与既有 LINE/CIRCLE 选择校验一致）：同文档（外文档
    `constraint.foreign_document`）、无 instance/子元素（`constraint.not_addressable`，
    比 `CONCENTRIC` 的 radial 选择更严，按 LINE 选择规则）、模型空间
    （`constraint.not_model_space`）、实体仍存在（`constraint.selection_changed`）；
    **不**按构造标记（`render_attributes.construction`）或隐藏状态拒绝（同 CONCENTRIC）。
  - 空选择 `constraint.selection_required`；数量/几何组合不符（两个 LINE、两个圆、LINE+POINT、
    3 个实体、只有 POINT 等）统一 `constraint.tangent_entities`（消息
    `TANGENT needs one LINE and one CIRCLE or ARC` / 数量形式）。
  - 幂等：同一 LINE+CIRCLE 对已存在时不重复加行；关系行归一化为
    `entities = [line_id, circle_id]`（line-first）。
  - 行写入后 `solve_relations` 重解整个会话关系集（`relation_constraints` 新增 Tangent 分支）：
    按当前几何计算 `side`（有符号距离 < 0 → -1，否则 +1；恰好为 0 取 +1），用 `model.points`
    当前坐标求值，不持久化 side。`SolveModel` 的 line 端点/圆心/半径写回逻辑已覆盖
    `Constraint::Tangent` 移动的变量（ARC 的 `start`/`sweep` 保留）。
  - 冲突（`SolveStatus::Conflict | NotConverged`）返回 `constraint.conflict`，零几何/零关系写入
    （单事务、单撤销步）。
  - `DELCONSTRAINT` 删除引用选中实体的 tangent 行（session state，几何不变）；
    `relations_to_table`/`relations_from_table` 与 `solve_imported_relations` 同步支持 tangent。
  - 重开：`loaded_constraint_residual` 经同一 `relation_constraints` 映射重解 tangent，
    残差验收；快照 round-trip 测试覆盖。

## `.ymodel` minor 86

- 提档依据：constraint 行的 `kind` 是 serde 闭合枚举 token；旧读者遇到未知 `"tangent"` 会
  拒绝整行（不会静默丢弃），因此含 tangent 行的文档必须写 minor **86**，而普通约束表仍写
  其低档（仅普通约束 → 33，无约束 → 4）。
- `cad_domain::ymodel::FORMAT_MINOR` 85 → **86**。
- `cad-store-zip/src/minor/format_minor_plain.rs`：
  - 新增 `FORMAT_MINOR_TANGENT_CONSTRAINT = 86` 与链断言
    `FORMAT_MINOR_EXTRUDE_SYMMETRIC + 1 == FORMAT_MINOR_TANGENT_CONSTRAINT`。
  - `document_minor` 最先判断 `snapshot.has_tangent_constraint()` → 86；
    其余档位判定不变。
- `cad-db` 快照谓词 `DocumentSnapshot::has_tangent_constraint()`
  （`crates/cad-db/src/snapshot/bytes_equal.rs`）：`tables/constraints.json` 中任一行
  `kind == "tangent"`。
- 读门（`crates/cad-store-zip/src/read/max_entry_bytes.rs`）：`manifest.format.minor < 86`
  且快照含 tangent 行 → `ymodel.unsupported_minor`（拒绝，不静默保留/丢弃）。
  `minor == 85` 且不含 tangent 行的普通约束表仍可打开。
- `crates/cad-store-zip/src/minor.rs` 文档表加 86 档、顶端档位断言 85 → 86 链更新、re-export
  加 `FORMAT_MINOR_TANGENT_CONSTRAINT`。
- `archive_two_writes_of_one_snapshot_are_byte_identical.rs` 的 `FORMAT_MINOR` 断言 85 → 86
  并同步说明文本。
- DXF/DWG 连接器（编译所需 exhaustive match 同步）：`ConstraintKind::Tangent` 导出为
  `ACTANGENTCONSTRAINT`（`AssocConstraintNodeData::Geometrical`，几何须一 LINE 一
  CIRCLE/ARC）；导入端把 `ACTANGENTCONSTRAINT` 映射回 `ConstraintKind::Tangent`（顺序不敏感，
  一 LINE 一圆/弧）。`tests_export_constraints.rs` 的 `rows()` 夹具加入 tangent 行参与
  DXF/DWG round-trip。

## 语法 / UI / i18n

- Rust 语法：`crates/cad-ui-core/src/session/constraint_arguments.rs`
  `parse_geomconstraint_kind` 增加 `"TANGENT" | "TAN" => SketchConstraint::Tangent`，
  未知 kind 错误列表加 TANGENT。
- 前端本地语法：`apps/desktop-ui/src/commands/argument-constraint-grammar.ts` 的
  `GEOMCONSTRAINT` 准入加入 `'TANGENT', 'TAN'`；`constraint-argument.test.ts` 同步。
- Parametric 选项卡：`apps/desktop-ui/src/ribbon/parametric-panels.ts` 的 TANGENT 从
  pending 行改为真实按钮 `GEOMCONSTRAINT TANGENT`；`ribbon-parametric-panels.test.ts`
  的接线清单与准入断言同步（COLLINEAR 仍为未准入示例）。
- 约束徽标：`apps/desktop-ui/src/components/ConstraintGlyphs.tsx` 增加 `TANGENT: 'T'` 与
  `constraint.kind.tangent` 标签映射；宿主 `constraint_glyphs` 未加特例，走通用 LINE 回退
  （锚点在线段中点）。
- i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json` 成对）：
  - 更新 `draw.kind.geomconstraint.hint`、`ribbon.parametric.geometric.hint`、
    `mechanical.pending.constraint`（支持列表加入同心/相切）；
  - 删除已不再使用的 `ribbon.parametric.tangent.pending`（两目录成对）；
  - `ui-copy-clean-batch6.test.ts` 的键清单与 `relationKeys` 同步移除该键
    （`KEYS.length` 24 → 23）。

## 测试改动清单

- `crates/cad-constraint/src/tests.rs`：4 个 tangent 求解器测试（+side/-side/近远初值/
  退化线/缺半径/非法 side）。
- `crates/cad-domain/src/constraint.rs`：`tangent_row_round_trips_through_json_without_a_value`、
  `tangent_rejects_a_value_and_needs_two_entities`。
- 新增 `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_tangent.rs`（接入
  `constraint_roundtrip.rs` 的 `mod`）：
  - line+circle（选择顺序 [circle, line]）求解、line-first 行、snapshot/重开重解、单撤销步
    恢复几何；
  - 圆在线下方时保持 `-side`；
  - ARC 替代 CIRCLE 且 `start`/`sweep` 不变；
  - 空选择/1 个/两个 LINE/两个圆/LINE+POINT/3 个/仅 POINT 的选择拒绝码与零写入；
  - 用 CoordinateY/CoordinateYEnd + RADIUS 固定两条线高度与半径后，两个相反侧的 tangent
    产生 `constraint.conflict` 且几何、关系集、undo 深度均不变；
  - 同一对重复添加仍只有 1 条关系；
  - DELCONSTRAINT 删除 tangent 行且几何不变；
  - Viewer 模式 `PermissionDenied` 且零写入。
- 新增 `crates/cad-store-zip/tests/tangent_constraint_minor.rs`（5 个）：
  tangent 行写 86 并 round-trip（含 `FORMAT_MINOR == 86` 断言）；普通约束表保持 33；
  空文档保持 4；minor-85 携带 tangent 行 → `unsupported_minor`；minor-85 无 tangent 行仍可开。
- `crates/cad-ui-core/src/session/tests/tests_constraint_arguments.rs`：新增
  `geomconstraint_accepts_tangent_case_insensitively`；未知 kind 拒绝列表去掉 TANGENT
  （改为 TANGENT 2）。
- 前端测试：`constraint-argument.test.ts`、`ribbon-parametric-panels.test.ts`、
  `ui-copy-clean-batch6.test.ts` 同步。
- 连接器测试：`crates/cad-connector-acadrust/src/tests_export_constraints.rs` 的 `rows()`
  夹具加入 `ConstraintKind::Tangent`（LINE id 1 + 圆 id 4）参与现有 DXF/DWG round-trip。

## 主控待运行命令（全部 NOT RUN）

```bash
cargo test -p cad-constraint --locked
cargo test -p cad-domain constraint --locked
cargo test -p cad-store-zip tangent_constraint_minor --locked
cargo test -p cad-store-zip archive_two_writes --locked
cargo test -p cad-store-zip constraints_minor --locked
cargo test -p cad-app --test constraint_roundtrip --locked
cargo test -p cad-app constraint_import --locked
cargo test -p cad-ui-core constraint_arguments --locked
cargo test -p cad-connector-acadrust constraint --locked
cargo check -p cad-domain --all-targets --locked
cargo check -p cad-db --all-targets --locked
cargo check -p cad-constraint --all-targets --locked
cargo check -p cad-app --all-targets --locked
cargo check -p cad-store-zip --all-targets --locked
cargo check -p cad-ui-core --all-targets --locked
cargo check -p cad-connector-acadrust --all-targets --locked
(cd apps/desktop-ui && node --test test/constraint-argument.test.ts test/ribbon-parametric-panels.test.ts test/ui-copy-clean-batch6.test.ts test/mechanical-help-center.test.ts)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## 边界与风险

- 求解是**局部投影**：tangent 只移动解空间中最接近当前几何的配置（线端点、圆心、半径都可能
  移动），不是全局最优；`UnderConstrained` 被接受，剩余自由度不报告为失败。
- `side` 不持久化，每次求解由**当前几何**重新推导：若用户先手动把圆移到直线另一侧再触发
  任何重解，tangent 会按新侧投影而不是保留创建时的侧（`.ymodel` 行只存实体 id）。
  圆心恰好落在直线上时取 `+1`；退化线由 solver `Degenerate` 拒绝（应用层映射为
  `constraint.solve_invalid`）。
- `GEOMCONSTRAINT TANGENT` 只接受整实体 LINE + CIRCLE/ARC；不处理 LINE 端点剪裁、不要求
  切点落在线段范围内（按无限直线计算有符号距离），也不是 AutoCAD 的端点-曲线相切或圆弧
  端点相切语义。
- 半径是求解变量：没有同时添加 RADIUS/DIMCONSTRAINT 时，tangent 会同时调整半径与线/圆心，
  不保证保留原半径；冲突测试正是先用驱动半径与坐标固定后才构造矛盾。
- 构造标记/隐藏不影响选择（与 CONCENTRIC 一致）；跨文档、块成员、子元素、非模型空间按既有
  码拒绝；Viewer 由 `requires_work_mode` 的既有 `PermissionDenied` 拒绝。
- 徽标在宿主走通用 LINE 回退（line 中点），未按切点定位；真实 UI 渲染/截图 NOT VERIFIED。
- DXF/DWG 连接器把 tangent 映射为 `ACTANGENTCONSTRAINT`（acadrust 0.6.9 读出为
  `Geometrical`）；真实 AutoCAD 文件互操作、第三方读写器一致性 NOT VERIFIED；本仓
  `export→import` 契约测试仅基于合成夹具。
- i18n 键集变更仅删除 `ribbon.parametric.tangent.pending` 一对（该行已改为真实按钮）；
  `draw.kind.*` 标签数（884）与提示数（752）不变，`draw.kind` 标签摘要不变
  （只改了 hint 值）。
- 未改 `apps/desktop-ui/src/domains/mechanical/ribbon.ts` 的 mechanical SKETCH_RELATIONS
  面板（该面板未包含 CONCENTRIC/TANGENT 行）；TANGENT 按钮位于 Parametric 选项卡。
