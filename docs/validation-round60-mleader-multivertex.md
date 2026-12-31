# Round 60 lane `mleader-multivertex`：MLEADER 多顶点创建（2027-01-01）

> 证据边界：本轮按 lane 约定**未运行** `cargo test/build/check/clippy` 与 `npm`（仅 `rustfmt` 与本机静态门禁），全部能力结论为**源码/契约级**，未在 AutoCAD/ODA 对照，也未做真实 GPU/宿主截图。合入后由主控统一编译与测试。

## 语法 / 行为

- `MLEADER [options] PATH <count> <x1> <y1> … <xcount> <ycount> [text]` 为**多顶点创建**：`count` 为总点数（2..=64），首点 arrow、末点 landing、中间点为额外折点（`bends`）。`PATH` 终止选项前缀，坐标后的 remainder 是注释文本（`CONTENT TOLERANCE` 为框字符串，`CONTENT BLOCK` 不接受文本）。
- 旧 `MLEADER [options] <arrow_x> <arrow_y> <landing_x> <landing_y> [text]` 逐字不变：仍精确读 4 个坐标，数字开头的 remainder 是文本；载荷 `bends: None`；诊断集合/实体字段不变。
- 创建线 = `[arrow, bends…, dogleg_start]`，`dogleg_start` 仍按 landing/dogleg_length/dogleg_angle 派生，root landing 不变；顶点总数 = `bends.len() + 2`。
- `LINE`：`path_type = StraightLineSegments`，显示为一个通过全部顶点的 `Polyline`。
- `SPLINE`：`path_type = Spline`，显示为真实 B-spline（控制点=全部顶点，degree `min(3, n-1)`；4 顶点 = 三次）。显式 `PATHTYPE` 写逐线 `170` + 覆盖位 `1`；无显式选项时沿用解析样式（样式 spline + 折点 → 真实样条、覆盖位清 0）。
- 旧 2 顶点样条仍发 `mleader.spline_two_vertices`（旧 4 坐标形式文案逐字不变；`PATH 2` 形式文案注明可加 `PATH` 点数）。多顶点成功新增 `mleader.vertices`（实际顶点数 + 显示规则）；`mleader.options` 的 “N point(s)” 对多顶点报告真实顶点数；旧 2 点两种载荷的诊断码集合一致。
- 拒绝（全部零写入、无事务）：`mleader.point_budget`（`PATH count` <2 或 >64；也由域 `created_with_vertices` 校验程序化载荷）、`mleader.leader_degenerate`（连续重合顶点，含首→首折点、末折点→派生 dogleg start；旧 2 点保持旧文案/码）、`mleader.points_not_finite`、`mleader.plane`（所有点同一 `+Z` 平面）。**共线允许**（LINE 折线/SPLINE 直线样条）。
- `MLEADEREDIT`：`ADD` 语义仍是**追加一条引线**（从 typed arrow 到根现有 dogleg 顶点，不是加点）；`REMOVE` 按 0-based 线索引；`PATHTYPE` 对多顶点线按全部当前顶点重建（4 顶点 → 三次样条）。本轮**未新增** `ADDPOINT`/`REMOVEPOINT`，多顶点只能由创建 `PATH` 或导入获得（`MLEADEREDIT` 的逐顶点 setter 仍未实现）。
- 交互工具 `DrawToolKind::MLeader` 仍是 `Exact(2)` 捕获；`QLEADER`/`LEADER` 与 `MAXPOINTS` 仍按旧 2 点上限（`mleader.option_max_points`）；`QLEADER`/`LEADER`/`PATHTYPE INVISIBLE`/`CONTENT BLOCK|TOLERANCE`/`DOGLEG`/`ATTACH`/`TEXTANGLE` 行为沿用。
- 前端：`isMleaderArgument` 镜像接受 `PATH <count> …`（`/^[0-9]+$/`、2..=64、恰 `2*count` 个 signed decimal、余下自由文本）；`ARGUMENT_COMMANDS`/命令表/refusal 表/计数未改。`draw.kind.mleader.hint` 键在本树不存在（仅 `draw.kind.mleader` 标签），故未新增/修改 i18n 键；`ARGUMENT_COMMANDS` 计数不变。
- DXF/DWG：connector 既有 `LEADER_LINE` 顶点列表写入/读取不变，多顶点创建几何 DXF + DWG 往返（顶点、path type、覆盖位、样式快照）。

## 改动文件

- `crates/cad-domain/src/multileader_create.rs`：`MAX_CREATED_LEADER_VERTICES = 64`；`MultiLeaderGeometry::created_with_vertices(style, style_name, left_attachment, vertices, content, options)`；`created_with_content` 委托为 `&[arrow, landing]`；预算/非有限/共面/连续重合校验。
- `crates/cad-domain/src/lib.rs`：导出 `MAX_CREATED_LEADER_VERTICES`。
- `crates/cad-app/src/command_payload/command_payload_types.rs`：`CommandPayload::MLeader` 新字段 `bends: Option<Vec<Point3>>`。
- `crates/cad-app/src/app_drawing/mleader/create_mleader.rs`：PATHTYPE/选项/内容解析后组装顶点、调用 `created_with_vertices`、多顶点诊断、spline two-vertex 分支。
- `crates/cad-app/src/app_drawing/mleader.rs`：模块文档更新（无逻辑）。
- `crates/cad-app/src/app_drawing/annot_batch/leader.rs`：`options_report(options, content, vertices)`；旧的 `MAX_CREATED_LEADER_POINTS=2` 仅用于 QLEADER/legacy 计划（未改 `check_leader_points` 文案）。
- `crates/cad-app/src/host/create_intent.rs`、`crates/cad-app/src/tests/.../mleader_*.rs` 等：载荷 `bends: None` 机械补齐。
- `crates/cad-ui-core/src/session/commands/mleader.rs` + `mledit_selector.rs`：`PATH` 文法、`MLeaderCreateInput.bends`、`MLeaderParseError::PointBudget`。
- `crates/cad-ui-core/src/session/mleader_arguments.rs`：`bends` 透传、`mleader.point_budget` 拒绝、`mleader.argument` 文案提及 PATH。
- `crates/cad-ui-core/src/session/tests/.../mleader_arguments/*`：parser/typed 测试。
- `apps/desktop-ui/src/commands/u32-max.ts`：`isMleaderArgument` 的 PATH 分支。
- `apps/desktop-ui/test/argument-shared.test.ts`：MLEADER 接受/拒绝矩阵。
- `crates/cad-app/src/tests/drawing/mleader_create/multi_vertex_creation.rs`（新）：6 项 cad-app 测试。
- `crates/cad-connector-acadrust/src/tests_multileader_line_edit_roundtrip.rs`：新增 1 项 connector 多顶点创建 DXF+DWG 往返测试。
- `docs/compatibility.md`、`docs/autocad-2026-command-coverage.md`：MLEADER/MLEADEREDIT 行。

## 测试名（新增）

- cad-domain 无新增独立测试（经 cad-app 覆盖）。
- cad-ui-core：`mleader_argument_path_takes_a_bounded_multi_vertex_point_list`（`fresh_session.rs`）、`typed_mleader_path_creates_multi_vertex_line_and_spline_leaders`（`typed_tolerance_dispatches_a_real_frame.rs`）。
- cad-app：`multi_vertex_line_creation_stores_every_vertex_and_undoes_in_one_step`、`multi_vertex_spline_creation_builds_a_real_cubic_bspline`、`two_point_path_creation_matches_the_legacy_form_and_keeps_the_two_vertex_spline_note`、`multi_vertex_creation_refuses_budget_degenerate_non_finite_and_off_plane_without_writing`、`mleaderedit_add_pathtype_and_remove_work_on_a_multi_vertex_leader`、`multi_vertex_creation_exports_and_reimports_vertices_and_path_type_in_dxf`（全部在 `mleader_create/multi_vertex_creation.rs`）。
- connector：`a_created_multi_vertex_leader_round_trips_its_vertices_and_path_in_dxf_and_dwg`。
- 前端：`argument-shared.test.ts` 的 MLEADER 矩阵新增 4 接受 / 8 拒绝（无新增测试文件）。

## 实际执行（本 lane）

| 命令 | 结果 |
|---|---|
| `rustfmt --edition 2021 --config skip_children=true`（改动的 .rs） | 通过（语法解析通过，未编译） |
| `python3 scripts/check-file-size.py` | 见主控合并时结果（本 lane 文件均 <1000 行；`u32-max.ts` 约 520 行） |
| `python3 scripts/check-i18n.py` | 未改 i18n（键数不变），NOT RUN 本 lane |
| `cargo test` / `cargo check` / `cargo clippy` | **NOT RUN**（lane 契约禁止） |
| `npm test` / `npm run build` | **NOT RUN**（lane 契约禁止） |
| git commit | 见 lane 最终回复 |

## 边界 / 合并注意

- **NOT RUN**：所有 cargo/npm 测试；真实宿主交互；AutoCAD/ODA 对照；DWG 真实兼容性（仅上游实验性 DwgWriter 自回读）。
- 创建上限 64 点是**输入预算**（导入/模型不受限；`MLEADEREDIT PATHTYPE SPLINE` 仍用 1024 上限）；`MLEADEREDIT ADD` 不是加点；无逐顶点编辑；无交互 `PATH` 捕获（工具仍 2 点）；无新命令表/refusal 表/I18N 键/ARGUMENT 计数/minor；`CommandPayload::MLeader` 新增 `bends` 字段使所有字面量构造点必须带 `bends: None`（已在本工作树全部补齐，合并其它 lane 若新增 MLeader 载荷构造需同步加字段）。
- `options_report` 签名改为 3 参数（仅 cad-app 内部调用）；合并其它 lane 若改动 `annot_batch/leader.rs` 需保留。
- 旧 4 坐标形式的几何/字段/诊断文案逐字保留（`mleader.spline_two_vertices` 旧文案在 `bends == None` 时不变；`PATH 2` 文案注明 PATH）。
