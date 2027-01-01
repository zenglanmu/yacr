# Round 63 lane `flatshot-options` — FLATSHOT options + exact projected curves

日期：2027-01-01。工作树 `/home/zenglanmu/sources/rust/yacr-worktrees/r63-flatshot-options`，分支
`r63/flatshot-options`（基线 main `ed4ba29e4`）。

## 本轮范围（已实现）

**语法（`CommandId::FlatShot` 不变；`CommandPayload::None` 仍是裸命令）**

- `FLATSHOT`：Round 62 行为逐字不变。块 `FLATSHOT`（重名 `_2.._10000`）、活动图层
  `INSERT`、两层 `FLATSHOT_VISIBLE`/`FLATSHOT_HIDDEN`、`DASHED` 复用/创建、一事务/一步撤销、
  源不动、`flatshot.created`、选中新 `INSERT`、投影基/插入点 = 投影包围盒中心。
- `FLATSHOT REPLACE`：同样的投影/块/INSERT/层/线型，在**同一事务**删除所选 3D 源实体；
  诊断 `flatshot.replaced`；undo 恢复源行并撤销块/INSERT/层/线型，redo 再删；一条撤销步。
- `FLATSHOT EXPORT <path.dxf>`：只读。不建块/层/线型/实体/撤销记录，不改选择与修订；
  命令把有界 ASCII DXF 字节放进 `Application::flatshot_output`，session
  （`cad-ui-core::session::drawing_arguments::flatshot_argument`）经
  `HostResources::write_named_file` 写文件；无文件系统 → `unsupported-runtime: flatshot`；
  写失败 → `flatshot.write_failed`；成功状态行报告字节数与成员/精确曲线计数。
- 组合/拒绝：`REPLACE` 与 `EXPORT` 互斥；未知/重复/混合 token → `flatshot.argument`；
  空路径、控制字符、目录（尾 `/`/`\`）、无扩展名、非 `.dxf` 扩展名 → `flatshot.path`；
  全部在写前拒绝、零写入。路径解析/校验在 `cad_app::{parse_flatshot_argument,
  flatshot_path_reason, flatshot_argument_reason}`，session 与前端 grammar 共用同一规则。
- Viewer：裸/`REPLACE` 仍 `PermissionDenied`（`flat_shot` 处理器内 gate；
  `CommandId::FlatShot` 从 `requires_work_mode` 移出，让 `EXPORT` 复用同一命令漏斗而不改
  命令 id/计数），`EXPORT` 与 `EXPORTPDF`/`ATTOUT` 一致 Viewer-legal。

**精确曲线（R62"仅 LINE 段"边界）**

- 所选 `BodyExact::Exact` 体的 B-rep `Circle`/`Arc` 边经
  `app_drawing_view_body::expand_source_with_stats` 去重后，用
  `app_drawing_view_curves::project_geometry`（与 DRAWVIEW/VIEWBASE 相同精确投影）投影到
  当前相机纸面：圆/弧保持圆/圆弧（平面平行纸面）或精确椭圆/椭圆弧（倾斜），边视退化为
  直径 `LINE`（仍走采样路径）。
- 可见性判定复用 HLR 同一显示三角化：`max_hidden` 新增
  `hidden_lines_with_axes_and_classifier`，在一次 `collect_filtered` + `hlr::classify`
  之外返回 `hlr::CurveOccluders`（同一 `Occluders`、同一深度 epsilon）与该 pass 的
  世界空间显示段 `scene.edges`。精确边（源 `Circle`/`Arc`）的可见性取"落在该精确 3D 边上
  的显示段"的 HLR 状态：两端点都在精确源曲线上（`extent*1e-5`）的显示段，按 HLR 自己的
  采样规则（纸面步长 `extent/1024`、区间中点、每段最多 1024 点）在同一遮挡网格上逐点判定，
  聚合：
  - 全部采样可见 → 精确曲线进 `FLATSHOT_VISIBLE`；
  - 全部隐藏 → 进 `FLATSHOT_HIDDEN`；
  - 混合 → 不输出精确曲线，保留 HLR 采样 `LINE`，计入 `flatshot.exact_edges_skipped`
    诊断（逐条边计数）。
  没有显示段落在该精确边上时，回退为对精确边自身采样（同一网格，最多 1024 点）。
  （顶视圆柱：顶圆边匹配顶缘弦段→全可见；底圆边匹配底缘弦段→被顶盖三角化遮挡→全隐藏。）
- 输出精确曲线时，从**可见与隐藏**两个 HLR `LINE` 列表剔除"两端点都在该投影曲线
  `extent*1e-5` 内"的采样段（显示三角化弦归属规则）；其余采样段保留。`BodyExact::Unavailable`
  体与 `Mesh` 仍只有显示 HLR（R62 语义）；`BodyExact::Exact` 体的直线边仍由 HLR 输出精确
  `LINE`（不参与精确曲线替换）。
- 块成员层规则不变；成员 z=0 视图平面坐标；基/插入点 = 含精确圆锥曲线的投影包围盒中心；
  成员顺序 = 隐藏在前、可见在后（各自 LINE 后接精确曲线）。`EXPORT` 文件使用相同成员与
  精确几何（隐藏在前），规范导出层名 `FLATSHOT_VISIBLE`/`FLATSHOT_HIDDEN`。

**DXF（`EXPORT`）**

- 有界 ASCII DXF，CRLF，组码三位右对齐，数值最多 9 位小数并去尾零：
  `HEADER`（仅 `$ACADVER = AC1015`）→ `TABLES`（4 行 `LTYPE`：BYBLOCK/BYLAYER/CONTINUOUS +
  有效 `DASHED`；3 行 `LAYER`：0、`FLATSHOT_VISIBLE`、`FLATSHOT_HIDDEN` 引用虚线名）→
  `ENTITIES`（每成员一条 `LINE`/`CIRCLE`/`ARC`/`ELLIPSE`；隐藏记录带组 6 虚线名；满圈 ARC
  写 CIRCLE；ELLIPSE 写 11/21/31 主轴、40 ratio、41/42 起止参数）→ `ENDSEC`/`EOF`。
- 有效虚线：绘图已有大小写不敏感 `DASHED` 行时复用其拼写/pattern；否则用确定性
  `DASHED`（0.5/-0.25，cycle 0.75），**不修改绘图**。
- **不是** AutoCAD 完整 DXF/块定义：无 `BLOCKS` 段、无句柄/owner/`100` 子类标记/扩展数据；
  未使用 acadrust 写出器；未做真实 CAD 读回（仅字节结构断言 + session 写文件契约）。

## 改动文件

- `crates/cad-app/src/app_flatshot.rs`（语法/模式/事务/DXF 交接/精确曲线整合）
- `crates/cad-app/src/app_flatshot_curves.rs`（新：精确曲线采样、点-投影曲线归属、圆锥包围盒、有效虚线）
- `crates/cad-app/src/app_flatshot_dxf.rs`（新：有界 ASCII DXF 写出器）
- `crates/cad-app/src/app_make2d/hlr.rs`（新：`EdgeCurveVisibility`/`CurveOccluders`）
- `crates/cad-app/src/max_hidden.rs`（新：`hidden_lines_with_axes_and_classifier`；原函数委托）
- `crates/cad-app/src/command_payload/command_payload_types.rs`（新 `FlatShot(FlatShotInput)`）
- `crates/cad-app/src/command_id/capabilities.rs`（`FlatShot` 移出 Work-only，处理器内 gate）
- `crates/cad-app/src/application.rs`、`crates/cad-app/src/lib/lib_document.rs`（`flatshot_output` 瞬时交接槽）
- `crates/cad-app/src/lib.rs`、`crates/cad-app/src/lib_reexports.rs`（模块与导出）
- `crates/cad-app/src/tests/drawing/flatshot_options.rs`、`flatshot_options_helpers.rs`、`mod.rs`
- `crates/cad-ui-core/src/session/commands/argument_table.rs`（`FLATSHOT_SELECTOR` 插在 `HATCHEDIT` 后）
- `crates/cad-ui-core/src/session/commands.rs`（re-export）
- `crates/cad-ui-core/src/session/point_style/argument_command.rs`（arm）
- `crates/cad-ui-core/src/session/drawing_arguments.rs`、`drawing_arguments/flatshot_argument.rs`（新）
- `crates/cad-ui-core/src/session/tests/tests_commands.rs`、`tests_commands/flatshot_arguments.rs`（新）
- `crates/cad-ui-core/src/session/tests/tests_commands/snap_grid/the_snapunit_grammar_is_the_documented_one_and_r.rs`（黄金列表）
- `crates/cad-ui-core/i18n/en.json`、`zh-CN.json`（仅 `draw.kind.flatshot.hint` 值）
- `apps/desktop-ui/src/commands/argument-flatshot.ts`（新 grammar）、`argument-commands-core.ts`
  （`...FLATSHOT_ARGUMENT_COMMANDS` 插在 `HATCHEDIT` 后）、`command-text.ts`
  （`CASE_PRESERVING_ARGUMENTS.FLATSHOT`）
- `apps/desktop-ui/test/flatshot-argument.test.ts`（新）+ 22 个计数测试 444→445 + 3 个完整 key
  快照（`zoom-argument`、`point-display-sysvar`、`zoom-window-previous`）插 `FLATSHOT`
- `docs/compatibility.md`、`docs/autocad-2026-command-coverage.md`、本文件

## 测试（源码契约；**未运行**）

cad-app（`crates/cad-app/src/tests/drawing/flatshot_options.rs`）：

- `flatshot_option_parser_accepts_replace_and_export_only`
- `flatshot_replace_deletes_sources_inserts_reference_and_undo_restores_them`
- `flatshot_export_writes_bounded_dxf_without_modifying_the_drawing`
- `flatshot_export_refuses_bad_paths_with_zero_write_and_no_output`
- `flatshot_viewer_refuses_insert_and_replace_but_allows_export`
- `flatshot_top_view_exact_cylinder_writes_exact_circles_not_sampled_lines`
- `flatshot_top_view_exact_half_arc_writes_an_exact_arc`
- `flatshot_tilted_exact_circle_writes_an_exact_ellipse`
- `flatshot_partially_occluded_exact_circle_keeps_sampled_lines_and_reports_the_skip`
- `flatshot_mixes_exact_curves_with_sampled_box_lines`
- `flatshot_export_carries_the_same_exact_circle_geometry`
- `flatshot_replace_refuses_over_budget_without_deleting_the_source`

既有 R62 `crates/cad-app/src/tests/drawing/flatshot.rs` 9 个测试不改断言（fixture 全为
`BodyExact::Unavailable`/mesh，无精确曲线，输出逐字节不变）；`flatshot_is_work_only`
通过处理器内的 Viewer gate 继续通过（错误变体仍 `PermissionDenied`）。

cad-ui-core（`crates/cad-ui-core/src/session/tests/tests_commands/flatshot_arguments.rs`）：

- `flatshot_export_writes_dxf_through_the_host_file_channel_and_is_read_only`
- `flatshot_export_without_a_filesystem_refuses_with_the_stable_runtime_marker`
- `flatshot_arguments_refuse_bad_lines_before_any_command_or_file`
- `flatshot_replace_is_work_only_and_viewer_export_is_legal`
- `flatshot_is_a_typed_argument_selector_and_splits_its_tail`

前端（`apps/desktop-ui/test/flatshot-argument.test.ts`）：表长 445、`FLATSHOT` 紧跟
`HATCHEDIT`、`DETAILVIEW`→`VIEWBASE`/`VIEWPROJ`→`DRAWNOTE` 区块与末尾 `ASSEMBLYVIEW` 顺序
不变、grammar 正反例、admission 保留路径大小写。

## 计数/快照/合并注意点

- `CommandId` 仍 **475**、`RefusalId::ALL` 仍 **294**、`COMMAND_TABLE`/`REFUSAL_TABLE` 不变。
- Rust `ARGUMENT_SELECTORS` **326 → 327**：`FLATSHOT_SELECTOR` 插在 `HATCHEDIT_SELECTOR`
  之后（表的中部），尾部 `... ASSEMBLYVIEW, VIEWBASE, VIEWPROJ` 相对偏移不变。
- 前端 `ARGUMENT_COMMANDS` **444 → 445**：`FLATSHOT` 插在 `ARGUMENT_COMMANDS_CORE` 的
  `HATCHEDIT` 之后；22 个测试文件的 `Object.keys(ARGUMENT_COMMANDS).length` 断言已由
  444 改 445；3 个完整 key 快照（`zoom-argument`、`point-display-sysvar`、
  `zoom-window-previous`）在 `"HATCHEDIT", "MEASUREGEOM"` 之间插入 `"FLATSHOT"`。若
  `bedit-bsave` lane 也加 `BSAVEAS` 等行，合并后以 **445 + N** 为准，并让
  BSAVE 行与 FLATSHOT 行错开（本 lane 占 `HATCHEDIT` 后；BSAVE/BSAVEAS 在 `BEDIT`/`BEDIT`
  段附近，不冲突）。
- Rust 黄金列表 `snap_grid/the_snapunit_grammar_is_the_documented_one_and_r.rs` 在
  `"HATCHEDIT"` 后加入 `"FLATSHOT"`；其它 `len() - N` 尾部相对偏移测试不需改。
- i18n：**不新增键**（11554 保持），仅更新 `draw.kind.flatshot.hint` 中英值；3 个完整
  key 快照无需变化。已有 hint 文案测试若有精确文案断言需同步（本 lane 未发现 flatshot
  hint 的精确断言）。
- `.ymodel` minor 不变；`DrawToolKind`/`ToolParameter` 未改。
- `CommandId::FlatShot` 不再在 `requires_work_mode` 列表中：任何以命令 id 级 Work-only
  断言 `CommandId::FlatShot.requires_work_mode() == true` 的未来测试需改为验证处理器 gate
  （现有测试无此断言；R62 `flatshot_is_work_only` 仍通过）。

## 未验证 / 边界

- **`cargo test` / `cargo check` / `cargo build` / `cargo clippy` / `npm test` /
  `npm run build` 全部 NOT RUN**（本 lane 受并行轨道约束禁止运行）；本轮只做了
  `rustfmt --edition 2021 --config skip_children=true` 与 python 静态检查。
- 精确曲线可见性是**显示三角化采样判定**（与 HLR 同网格/epsilon，逐显示段最多 1024 点；
  无匹配显示段时对精确边最多 1024 点）：极小遮挡或遮挡边界落在采样点之间可能漏判；部分可见
  边一律回退 HLR 采样 LINE，不做解析 HLR。精确曲线自身采样（无匹配显示段时）落在显示多边形
  之外可能把被小面片覆盖的边误判为可见，这是显示三角化近似边界。
- HLR 弦归属按两端点距离阈值 `extent*1e-5`：与精确曲线共享两端点的非该曲线直线边在理论上
  可能被误删（当前夹具/直边几何不触发）。
- 精确输出只覆盖 B-rep `Circle`/`Arc`（投影为 CIRCLE/ARC/ELLIPSE）；B-rep `Line` 依赖 HLR
  的显示边（`BodyExact::Exact` 体的直线边若不在显示网格/边缓存中，不会由精确路径补出）。
- 边视圆投影为直径 `LINE` 时仍走采样路径（不输出精确 LINE）；`BodyExact::Exact` 体若显示
  几何为空，HLR 仍按 `drawing.view_empty` 拒绝（精确路径不绕过 HLR 预算/空拒绝）。
- `EXPORT` 的 DXF 仅本仓结构断言 + session 写文件契约；未用真实 DXF 读取器/AutoCAD 验证，
  无 BLOCKS/句柄；规范导出层名与插入模式重名后缀层名不同。
- 真实宿主（Linux Wayland/X11、Windows/macOS/Android/Web）文件写入与 Viewer 运行未验证；
  无 GPU/截图/性能证据。长耗时路径仍是 R62 的同步固定预算（无进度通道）。
