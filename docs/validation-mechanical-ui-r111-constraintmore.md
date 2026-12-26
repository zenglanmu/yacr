# 第 111 轮机械设计域：`GEOMCONSTRAINT MIDPOINT` / `GEOMCONSTRAINT SYMMETRIC`（点-线中点；两点关于直线对称，`.ymodel` minor 87）

分支：`solidworks/r111-constraintmore`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r111-constraintmore`，基于 main `8613d15bf`，
含第 110 轮全部工作）。本文件只记录事实与边界。

**本 lane 的测试/编译/构建/tsc/截图与门禁脚本均 NOT RUN**：只编辑了源码、测试与文档，所有
验证由主控统一运行。仅运行了静态的 `python3` JSON 键集校验（`en.json`/`zh-CN.json` 键集一致）
与对编辑过的 Rust 文件的 `rustfmt --edition 2021`（格式解析）。未运行任何 `cargo test`/
`cargo build`/`cargo check`/`npm test`/`npm run build`/`npx tsc`/截图命令，也未运行
`cargo fmt --all -- --check` 或 clippy。

## 求解器原语

- `cad_constraint::Constraint::Midpoint { point, a, b }`
  （`crates/cad-constraint/src/solve/constraint.rs`）：
  - 残差两行：`point.x - (a.x + b.x) / 2`、`point.y - (a.y + b.y) / 2`。
  - 不依赖方向，线段退化为一点（`a == b`）时仍可满足（point 落到该点）；无额外
    `SolveError`。
  - 注意：求解器是有限差分 Gauss-Newton/LM（默认 60 步、容差 1e-9），未固定的 LINE
    两端点也是变量，所以"只有 MIDPOINT"时点与线端点会一起按最小范数步长移动，最终满足
    `point = (a + b) / 2`。若线段被既有坐标约束钉住，则只有 POINT 移动并落到线的中点
    （测试 `midpoint_moves_only_the_point_when_the_line_is_pinned`：线 (0,0)-(10,0)、
    点 (5,5) → 点 (5,0)）。
- `cad_constraint::Constraint::SymmetricAboutLine { p1, p2, a, b }`：
  - 令 `u = (b - a) / |b - a|`（与 Parallel/Perpendicular/Angle/Tangent 相同的单位方向）、
    `m = (p1 + p2) / 2`，残差两行：
    1. `cross(u, m - a) = u.x * (m.y - a.y) - u.y * (m.x - a.x)`（中点到轴的有符号距离，
       `a -> b` 左侧为正）；
    2. `dot(u, p2 - p1) = u.x * (p2.x - p1.x) + u.y * (p2.y - p1.y)`（点对连线沿轴方向的分量）。
  - 两式为零 ⇔ 中点落在轴上且 `p2 - p1` 垂直于轴 ⇔ `p2` 是 `p1` 关于该直线的镜像
    （等价于 `p1` 关于该直线的镜像）。残差量纲均为长度，尺度一致。
  - 退化轴（`|b - a| <= 1e-12`）沿用 `direction()` 的 `SolveError::Degenerate { a, b }`
    （同 Parallel/Tangent）。
  - Jacobian 是有限差分，无需解析导数行。
  - 求解是**局部投影**，不保证全局收敛；rank < variables 时成功状态为 `UnderConstrained`，
    应用层接受。
- 求解器测试（`crates/cad-constraint/src/tests.rs`）：
  - `midpoint_puts_the_point_at_the_line_midpoint`（点等于线段端点平均值，残差 < 1e-6）；
  - `midpoint_moves_only_the_point_when_the_line_is_pinned`（四坐标钉住线，点落到 (5,0)）；
  - `symmetric_about_a_horizontal_line_pairs_two_points`（点对 (2,3)/(8,1) 关于 x 轴：
    中点 y ≈ 0，且 `reflect(p1) ≈ p2`）；
  - `symmetric_about_a_tilted_axis_pairs_two_points`（轴 y = x：镜像 + 等距反向）；
  - `midpoint_and_symmetry_mix_with_existing_constraints`（Horizontal + Midpoint +
    SymmetricAboutLine 混合收敛）；
  - `symmetric_needs_a_live_axis`（零长度轴 → `SolveError::Degenerate { a: 0, b: 1 }`）。

## 域行 / 应用层

- `cad_domain::constraint::ConstraintKind::Midpoint` / `Symmetric`
  （`crates/cad-domain/src/constraint.rs`）：
  - token `"midpoint"` / `"symmetric"`。
  - arity：Midpoint **2**（`[point, line]`），Symmetric **3**（`[point1, point2, line]`）。
  - 值必须为 `None`：带值走既有 `constraint.value: row N (<token>) is not dimensional`。
  - 重复实体校验扩展为对所有实体对两两比较（原实现只比较前两个）；3 实体的 symmetric 行
    任意两个槽位相同 → `constraint.duplicate_entity: row N names the same entity twice`。
  - JSON 行形如 `{"kind":"midpoint","entities":[point,line]}`
    / `{"kind":"symmetric","entities":[p1,p2,line]}`（不存 value）。
- `SketchConstraint::Midpoint` / `Symmetric`
  （`crates/cad-app/src/constraint/sketch_constraint.rs`）：token `MIDPOINT` / `SYMMETRIC`；
  两者在 `apply_sketch_constraint` 中先于通用 line 路径分派（`needs_two()` 不涉及它们）。
- 命令路径（`crates/cad-app/src/constraint/midpoint_symmetric.rs`）：
  - `GEOMCONSTRAINT MIDPOINT` 需要**恰好两个**选中实体：一个 `SemanticGeometry::Point` 与
    一个 `Line`，顺序任意；关系行归一化为 `entities = [point_id, line_id]`（point-first）。
  - `GEOMCONSTRAINT SYMMETRIC` 需要**恰好三个**选中实体：两个 `Point` 与一个 `Line`（对称轴），
    顺序任意；关系行归一化为 `entities = [point1_id, point2_id, line_id]`：轴恒在最后，两个
    POINT 保持它们在选择中的先后顺序（选择顺序在行里显式保留）。
  - 选择边界（与 TANGENT 一致）：同文档（外文档 `constraint.foreign_document`）、无
    instance/子元素（`constraint.not_addressable`）、模型空间（`constraint.not_model_space`）、
    实体仍存在（`constraint.selection_changed`）；构造标记/隐藏状态不阻止关系。
  - 空选择 → `constraint.selection_required`（消息写明该 kind 需要的实体）。
  - 数量/几何组合不符：
    - MIDPOINT：`constraint.midpoint_entities`（消息如
      `MIDPOINT needs one POINT and one LINE` 或数量形式）；
    - SYMMETRIC：`constraint.symmetric_entities`（消息如
      `SYMMETRIC needs two POINTs and one LINE of symmetry` 或数量形式）。
  - 幂等：MIDPOINT 同一 `[point, line]` 只保留一行；SYMMETRIC 同一轴 + 同一对 POINT
    （与两点先后无关）只保留一行，已存行的点顺序不变。
  - `relation_constraints` 新增 Midpoint/Symmetric 分支（按实体类型从关系行解析槽位，
    不依赖行内顺序的假设）：Midpoint → `Constraint::Midpoint`；Symmetric → 取前两个
    POINT 槽位与唯一 LINE 槽位 → `Constraint::SymmetricAboutLine`。
  - `solve_relations` 重解整个会话关系集；写回覆盖 `model.points` 的全部线段端点、POINT 实体
    与圆/弧圆心/半径（SYMMETRIC 可移动两点和轴，MIDPOINT 可移动点与线）。诊断消息新增
    `point(s)` 计数（`solved P point(s), L line(s) and R radial(s) ...`）。
  - 冲突（`SolveStatus::Conflict | NotConverged`）返回 `constraint.conflict`，零几何/零关系
    写入（单事务、单撤销步）。
  - `DELCONSTRAINT` 删除引用选中实体的关系行（session state，几何不变）。
  - `relations_to_table`/`relations_from_table` 映射新 kind；`solve_imported_relations`
    （DXF/DWG 约束导入后重解写回）补上 POINT 实体写回（此前只写回 LINE/CIRCLE/ARC）；重开
    路径 `loaded_constraint_residual` 经同一 `relation_constraints` 重解并验收残差
    （快照 round-trip 测试覆盖）。
  - 约束图形锚点：`constraint_glyphs` 的通用 LINE 分支对 Midpoint/Symmetric 取关系中唯一
    LINE 的中点作为徽标锚点（kind token 为 `MIDPOINT`/`SYMMETRIC`，无尺寸文字）。

## `.ymodel` minor 87

- 提档依据：constraint 行的 `kind` 是 serde 闭合枚举 token；旧读者遇到未知 `"midpoint"`/
  `"symmetric"` 会拒绝整行（不会静默丢弃），因此含任一 kind 的文档必须写 minor **87**，而
  tangent 行仍写 86、仅普通约束 → 33、无约束 → 4。
- `cad_domain::ymodel::FORMAT_MINOR` 86 → **87**。
- `cad-store-zip/src/minor/format_minor_plain.rs`：
  - 新增单名常量 `FORMAT_MINOR_MIDPOINT_SYMMETRIC_CONSTRAINT = 87`（midpoint/symmetric 共用
    一个档位）与链断言
    `FORMAT_MINOR_TANGENT_CONSTRAINT + 1 == FORMAT_MINOR_MIDPOINT_SYMMETRIC_CONSTRAINT`。
  - `document_minor` 最先判断
    `snapshot.has_midpoint_constraint() || snapshot.has_symmetric_constraint()` → 87；
    其后依次为 tangent → 86、feature symmetric → 85、…（原顺序不变）。
- `cad-db` 快照谓词（`crates/cad-db/src/snapshot/bytes_equal.rs`）：
  `DocumentSnapshot::has_midpoint_constraint()` 与 `has_symmetric_constraint()`，各自检查
  `tables/constraints.json` 行的 `kind` 字符串。
- `cad-store-zip/src/read/max_entry_bytes.rs`：读入门禁在 tangent 门禁之前新增
  `manifest.format.minor < 87 && (has_midpoint || has_symmetric)` →
  `StoreError::new(markers::UNSUPPORTED_MINOR, ...)`（消息点名 `midpoint`/`symmetric` 与 87）。
- `cad-store-zip/src/minor.rs`：文档档位表新增 87 行；`the_top_tier_is_the_format_minor` 改为
  断言新常量 == `FORMAT_MINOR`、tangent == 新常量 - 1；重新导出新常量。
- 现有测试同步（按新事实，不放宽断言）：`tangent_constraint_minor.rs` 的
  `FORMAT_MINOR == 86` → 87（其"tangent 行写 86 / minor 85 含 tangent 拒绝"断言不变）；
  `tests/archive/archive_two_writes_of_one_snapshot_are_byte_identical.rs` 的
  `FORMAT_MINOR` 断言 86 → 87 并在说明串末尾追加
  "the 2D constraint `midpoint`/`symmetric` kinds to 87"。
- 新测试 `crates/cad-store-zip/tests/constraint_more_minor.rs`：
  - `FORMAT_MINOR == 87`；midpoint + symmetric + 普通行 → manifest 87，读回行保真、
    `has_midpoint_constraint()`/`has_symmetric_constraint()` 为真，重写仍 87；
  - 仅 tangent → 86（且新谓词为假）；
  - 普通约束行 → 33；空文档 → 4；
  - minor 86 归档含 midpoint 行 → `unsupported_minor`；含 symmetric 行 → `unsupported_minor`；
  - minor 86 归档含 tangent 行仍打开；minor 86 归档只含普通行仍打开。

## connector（`cad-connector-acadrust`）

- acadrust 0.6.9 的 DXF/DWG 约束读取把 `ACMIDPOINTCONSTRAINT`、`ACSYMMETRICCONSTRAINT`
  与 tangent/concentric 等一起按 plain geometrical constraint 解析
  （`is_dxf_plain_geometrical_constraint`），写入侧用 `AssocConstraintNodeData::Geometrical`
  通用形状，因此做真实映射（不是具名丢弃）：
  - 导入 `src/constraints.rs`（`Geometrical` 分支）：新增
    `"ACMIDPOINTCONSTRAINT" => ConstraintKind::Midpoint`、
    `"ACSYMMETRICCONSTRAINT" => ConstraintKind::Symmetric`。
    - 期望连接数：Midpoint 2、Symmetric 3；
    - 形状校验：Midpoint 恰 1 POINT + 1 LINE；Symmetric 恰 2 POINT + 1 LINE（轴）；形状
      不符计 `unresolved`（`import.constraint.node_unresolved`），不猜成别的关系；
    - 行实体归一化：Midpoint `[point, line]`；Symmetric `[p1, p2, line]`，两个 POINT
      保持源连接顺序。
  - 导出 `src/export/constraints/write_constraints.rs`：
    - class 映射 `Midpoint => "ACMIDPOINTCONSTRAINT"`、`Symmetric => "ACSYMMETRICCONSTRAINT"`；
    - `geometry_ok`：Midpoint 1 POINT + 1 LINE；Symmetric 2 POINT + 1 LINE；否则既有
      `export.constraint.geometry_mismatch` 丢弃报告；
    - 节点类型：Midpoint/Symmetric 的 POINT 实体走 `point_node`（`ACCONSTRAINEDPOINT`，
      `AssocConstraintNodeData::Point`），LINE 走 `geometry_node`（`ACCONSTRAINEDLINE`）；
      连接按行实体顺序（`row_connections` 统一按顺序累积，Point-anchored kind 行为等价）；
    - `AssocConstraintNodeData::Geometrical` 分支覆盖新 kind。
  - `src/tests_export_constraints.rs` 的 `rows()` 新增 Midpoint `[6, 1]` 与 Symmetric
    `[6, 7, 1]`（POINT 6/7、LINE 1 在既有测试数据库中），DXF/DWG 导出→导入相等契约同时覆盖
    新 kind。
- `crates/cad-connector-acadrust/src/export/constraints.rs` 模块注释同步列出新几何关系。

## 命令语法 / UI-core

- `crates/cad-ui-core/src/session/constraint_arguments.rs` `parse_geomconstraint_kind`：
  新增 `"MIDPOINT" | "MID" => SketchConstraint::Midpoint`、
  `"SYMMETRIC" | "SYM" => SketchConstraint::Symmetric`（大小写不敏感）；
  `constraint.unknown_kind` 错误列表追加 `MIDPOINT` / `SYMMETRIC`。
- `crates/cad-ui-core/src/session/tests/tests_constraint_arguments.rs`：新增
  midpoint/symmetric 别名接受测试；拒绝列表加入 `MIDPOINT 2` / `SYMMETRIC 2`。

## 前端

- `apps/desktop-ui/src/commands/argument-constraint-grammar.ts`：`GEOMCONSTRAINT` 本地语法
  接受 `MIDPOINT`/`MID`/`SYMMETRIC`/`SYM`。
- `apps/desktop-ui/src/components/ConstraintGlyphs.tsx`：字形 `MIDPOINT: 'M'`、
  `SYMMETRIC: 'S'`；labelKey `constraint.kind.midpoint` / `constraint.kind.symmetric`。
- `apps/desktop-ui/src/ribbon/parametric-panels.ts`：
  - `SYMMETRIC` 从 pending 改为真实按钮 `GEOMCONSTRAINT SYMMETRIC`（label
    `constraint.kind.symmetric`、icon `mirror`）；
  - 新增真实按钮 `MIDPOINT` → `GEOMCONSTRAINT MIDPOINT`（label `constraint.kind.midpoint`、
    icon `dot`）；
  - 其余 pending/命令不变。
- i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json`，键集对称）：
  - 新增 `constraint.kind.midpoint`（`中点` / `Midpoint`）；
  - 删除不再使用的 `ribbon.parametric.symmetric.pending`；
  - 更新 `draw.kind.geomconstraint.hint` 与 `ribbon.parametric.geometric.hint` 列举
    MIDPOINT（一个 POINT + 一条 LINE）与 SYMMETRIC（两个 POINT + 一条 LINE 对称轴）。
- 前端测试同步：
  - `test/constraint-argument.test.ts`：接受列表加入 midpoint/symmetric 与别名，拒绝列表
    移除 `SYMMETRIC`、加入 `MIDPOINT 2`；
  - `test/ribbon-parametric-panels.test.ts`：Geometric 命令序列加入
    `GEOMCONSTRAINT MIDPOINT` / `GEOMCONSTRAINT SYMMETRIC`，共享准入测试加入 `MID`/`SYM`；
  - `test/ui-copy-clean-batch6.test.ts`：`RIBBON_KEYS` 移除 `symmetric.pending`（长度
    23 → 22），pending 文案断言列表移除该项。

## 新增/修改的测试（cad-app）

新文件 `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_more.rs`，注册进
`crates/cad-app/tests/constraint_roundtrip.rs`：
- `midpoint_drives_the_point_to_the_line_midpoint_and_persists`：线先选 → 行归一化
  `[point, line]`、kind midpoint、value None；点=线中点；一步撤销；快照行 kind
  `midpoint`/2 实体/无 value；`install_snapshot` 重开重解；Undo 恢复原几何。
- `midpoint_lands_on_a_pinned_line_at_the_line_midpoint`：坐标尺寸钉住线
  (0,0)-(10,0)，点 (5,5) → (5,0)。
- `symmetric_pairs_two_points_about_the_line_axis_and_persists`：轴先选 → 行归一化
  `[p1, p2, line]`、kind symmetric、value None；镜像关系（反射点、等距反向）；一步撤销；
  快照 3 实体无 value；重开重解；Undo 恢复原几何。
- `symmetric_keeps_the_point_order_and_is_idempotent_for_the_same_pair`：两点选择顺序
  保留在行中；反向点序的同一对 + 同一轴不新增行（仍 1 条）。
- `midpoint_and_symmetric_refuse_wrong_selections_by_name`：空选择 →
  `constraint.selection_required`；MIDPOINT（1 线、两线、两点、线+圆、3 实体）→
  `constraint.midpoint_entities`；SYMMETRIC（两点、点+两线、两线+点、两点+圆、4 实体）→
  `constraint.symmetric_entities`；拒绝零关系、零撤销步。
- `midpoint_and_symmetric_are_refused_in_viewer_mode_without_writing`：Viewer →
  `PermissionDenied`，关系/几何不变。
- `delconstraint_drops_midpoint_and_symmetric_relations_without_moving_geometry`：删线删
  midpoint、删点删 symmetric；几何不变、无撤销步、快照无约束表。
- `midpoint_conflict_leaves_geometry_and_relations_untouched`：pin 点 y=0 与第二条线
  y=3 → 第二个 midpoint 关系 `constraint.conflict`，关系/几何/撤销深度不变。
- `symmetric_conflict_leaves_geometry_and_relations_untouched`：两点 pin 在
  (2,3)/(2,-3)（关于 y=0 对称），第二条线 pin 在 y=3 → 关于第二条线的 symmetric
  `constraint.conflict`，关系/几何/撤销深度不变。

## 主控验证命令（NOT RUN）

```bash
# 格式/静态
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py

# 求解器
cargo test -p cad-constraint --locked

# 域 / 存储
cargo test -p cad-domain constraint --locked
cargo test -p cad-store-zip --test constraint_more_minor --locked
cargo test -p cad-store-zip --test tangent_constraint_minor --locked
cargo test -p cad-store-zip --test archive --locked

# 应用层
cargo test -p cad-app --test constraint_roundtrip --locked
cargo test -p cad-app host::tests::constraint_import --locked

# connector
cargo test -p cad-connector-acadrust --locked

# UI-core 语法
cargo test -p cad-ui-core constraint_arguments --locked

# 前端
(cd apps/desktop-ui && node --test test/constraint-argument.test.ts test/ribbon-parametric-panels.test.ts test/ui-copy-clean-batch6.test.ts)
(cd apps/desktop-ui && npm test)
```

以上命令全部 **NOT RUN**（由主控运行）。

## 风险点

- 求解器是局部投影：只给 MIDPOINT 时线端点也参与移动，断言按"点=线中点"而非固定坐标；
  测试用钉住线的方式断言 (5,0)。
- SYMMETRIC 的残差使用单位方向，轴长度影响梯度尺度；已用水平轴/倾斜轴/混合约束三组
  用例覆盖，极端初值（轴接近退化）可能 `Degenerate` 或收敛慢。
- connector 映射依赖 acadrust 0.6.9 把 `ACMIDPOINTCONSTRAINT`/`ACSYMMETRICCONSTRAINT`
  作为 plain geometrical constraint 读写（已核对上游源码），DXF/DWG 往返测试尚未运行。
- 解除/删除约束与两条对称关系点序去重逻辑属于应用层语义；未做几何 UI 手动验证。
- `FORMAT_MINOR` 已是 87，任何仍硬编码 86 的测试（本 lane 已同步 tangent 与 archive 两处）
  可能在其他未运行测试中暴露。
