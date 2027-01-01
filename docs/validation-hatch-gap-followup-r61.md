# Round 61 — `HPGAPTOL` 间隙桥接扩展到边界编辑与关联重建：验证记录

本文件记录 lane `hatch-gap-followup`（分支 `r61/hatch-gap-followup`，基于 main `fa0df1913`）
的实现范围、规则/入口、改动文件、测试名单、已运行/未运行的门禁与主控合并注意点。
**不主张**真机、GPU、像素或性能结论。

## 1. 实现内容

### 1.1 规则（与 R60 创建路径同一套）

- 来源：会话 `HPGAPTOL`（`session.hpgap_tol()`，默认 `0.0`）；不新增任何命令参数/命令表/
  `ARGUMENT_COMMANDS`/命令 ID/`.ymodel` minor/i18n 键。
- 仅 **自由端点**（端点按绝对 `1e-6` 聚类后度为 1 的节点）参与；候选为距离
  `> 1e-6` 且 `<= HPGAPTOL` 的无序对；按 `(gap, 节点 a, 节点 b)` 升序贪心接受，每个端点
  最多用一次；每个接受的间隙插入一条两端点间直线段（bulge `0`）。
- 桥接段不移动/裁剪/修改源图元、不创建实体、**不进入 `assoc.paths` 来源**；圆弧仍保持
  精确 `tan(sweep/4)` bulge，两段含弧环按创建路径精确二分半弧（`tan(sweep/8)`）。
- `HPGAPTOL 0`（默认）不桥接；未闭合链在创建路径语义下拒绝 `hatch.boundary_open`
  （`>0` 时消息带 `HPGAPTOL is <值>` 与 “a gap larger than HPGAPTOL is never bridged”）。
- 桥接后自由端点对不足仍开放 → 拒绝/降级；自交、退化、无法填充走既有创建校验
  （`HatchGeometry::new` / 平面解析）具名拒绝，零写入（HATCHEDIT）或保留旧 hatch
  （关联重建降级）。
- 容差过大造成的意外配对按同一最近间隙规则，不修复、不裁剪。

### 1.2 `HATCHEDIT ADDBOUNDARIES` / `REMOVEBOUNDARIES`

- 入口：`Application::hatch_edit`（`crates/cad-app/src/app_drawing/refusal_invalid.rs`）把
  `session.hpgap_tol()` 作为 `gap_tolerance` 传给 `hatch_edit_boundaries`。
- 新共享 helper `boundary_edit_loops(hatch, sources, gap_tolerance)`（位于
  `app_drawing/hatch_edit_boundaries.rs`，`pub(super)`，`ASSOCIATE` 复用）：
  - 非 `LINE`/`ARC` 源保持原有 `annot_batch::boundary_loop`（`HATCHSETBOUNDARY` 投影，
    每条一个环；错误码 `hatchsetboundary.*` 不变）。
  - `LINE`/`ARC` 源收集后走创建路径同一分类/拼接入口：
    `hatch_boundary::boundary_shapes` → 每个 shape 的 `plane_points` 用
    `require_on_plane` 校验在目标 hatch 平面上、声明的法向用 `require_parallel_normal` 校验 →
    `stitch_boundary(&shapes, gap_tolerance)` → `boundary_loops_and_sources` 生成
    `HatchLoop` 与每环真实来源（桥接段由既有逻辑跳过，不入来源）。
  - 环顺序：拼接环块放在选择中**第一个** `LINE`/`ARC` 源的位置（与创建路径
    `boundary_loops_and_sources` 的稳定顺序一致）；其余闭合源逐条按选择顺序输出。
  - 逗号/混合源（闭合 shape + `LINE`/`ARC`）可共存；整体仍经 `HatchGeometry::new`
    创建校验，重复/相交环 → 既有 `hatchedit.add_boundaries_invalid`/
    `remove_boundaries_invalid` 零写入。
- `ADDBOUNDARIES` 的关联：对既有 `assoc.paths` 追加新环路径；每个新环记录该环真实来源
  实体列表（去重；拼接环多个源，桥接段无来源）；非关联 hatch 仍不自动开启关联。
- `REMOVEBOUNDARIES` 用同一 helper 将源转换为环后按点+bulge（`1e-9`）匹配移除，路径
  重排沿用 `remap_association`。
- 成功诊断：既有 `hatchedit.applied` 之后，若本次转换桥接了至少一个间隙，追加与创建路径
  同码的 `hatch.gap_bridged`（`HATCHEDIT gap tolerance: N open endpoint gap(s) ...`；
  对象为目标 hatch）。`HPGAPTOL 0` 或无桥接不产生该行。
- 失败诊断/错误码：`LINE`/`ARC` 退化走 `hatch.boundary_degenerate`（经 `boundary_shapes`，
  创建路径同一文案），分支走 `hatch.boundary_branch`，开放链走 `hatch.boundary_open`；
  离面/法向不平行走 `hatchsetboundary.non_planar`；全部在 `commit_hatch_edits` 之前返回，
  零 revision/undo/事务。
- 行为变化（文档化）：此前 `LINE`/`ARC` 作为边界源在 `HATCHEDIT` 被
  `hatchsetboundary.unsupported_boundary` 拒绝；现在按创建路径语义拼接（`HPGAPTOL 0` 时
  开放链为 `hatch.boundary_open`，完整闭合的 `LINE`/`ARC` 链或整圈 `ARC` 可直接成环）。

### 1.3 `HATCHEDIT ASSOCIATE`

- 入口同样接收 `gap_tolerance`（`session.hpgap_tol()`）。
- 源经 `boundary_edit_loops` 转换（含 `LINE`/`ARC` 桥接拼接）；每个转换后的环按点+bulge
  （`1e-9`）匹配所有已存环；匹配成功时把该环的真实来源实体（去重，保持选择顺序）记入
  对应 `HatchAssocPath`。桥接段不产生来源。
- 不匹配仍 `hatchedit.associate_no_match`（命名该环第一个源实体；单源文案逐字不变）；
  不重写几何；重建记录与已存记录相同仍是 `hatchedit.unchanged` 无事务。
- 因此：对 R60/本 lane 创建时用桥接段成环的 hatch，`DISASSOCIATE` 后可用同一批
  `LINE`/`ARC` 实体 + 足够 `HPGAPTOL` 重新 `ASSOCIATE`；若当前 `HPGAPTOL` 小于缺口，
  拼接阶段即 `hatch.boundary_open` 零写入（不会伪造来源或回退匹配）。

### 1.4 关联 HATCH 重建（`hatch_rebind`）

- 会话 → cad-db 传递（cad-db 仍不依赖 session）：
  - `DrawingDatabase` 新增**瞬态**字段 `hatch_gap_tolerance: f64`（默认 `0.0`，随 `Clone`
    复制，不序列化、不参与 identity/revision）；构造器唯一字面量处初始化；
    公开 `set_hatch_gap_tolerance(f64)`（非有限/非正归 `0.0`）与 `hatch_gap_tolerance()`。
  - `append_hatch_updates(database, changes, gap_tolerance)` 新增显式参数；cad-db 的
    3 个调用点均传 `self.hatch_gap_tolerance()`：
    `apply_drawing_changes_combined`（`NewWrite` 钩子）、`apply_parametric_update`、
    `set_active_configuration`。
  - `cad-app` 在 `Application::execute` 开头调用 `sync_hatch_gap_tolerance(command.document,
    session.hpgap_tol())`（仅当值变化才 `Arc::make_mut`，默认 0 无操作）；`execute_api`
    的 `Commit` 路径在 `commit_edits` 前同样同步。这样 MOVE/STRETCH/GRIPSTRETCH/TRIM/
    参数/约束重放等所有走共享写路径的边界编辑在命令期间带上当前会话 `HPGAPTOL`。
  - 直接调用 cad-db 写入口（未经过 app 同步）时字段保持默认 `0.0` → 旧无桥接行为。
- cad-db 内实现：
  - `stitch_edges(edges, gap_tolerance)` 新增局部 `bridge_free_endpoints`（与
    `cad-app/app_drawing/hatch_stitch/gap_bridge.rs` 同规则：度 1 自由端点、距离
    `>1e-6 && <= tolerance`、按 `(gap, from, to)` 升序、每端点一次）；桥接边追加在源边之后
    （索引 `>= 源边数`），`used`/扫描覆盖全部边；仍要求每个连通分量闭合，否则 `None`。
  - `loop_from_path`：`edge_shape.get(segment.edge)` 为 `None` 的段即桥接段，输出 bulge `0`
    并跳过源形状索引；其余逻辑（精确弧 bulge、两段环精确二分、平面校验）不变。
  - `try_rebuild`/`rebuild` 把 `gap_tolerance` 传到拼接；关联路径仍要求拼接出恰好一个环。
- 语义保持：
  - 缺口 `<= HPGAPTOL`：重建成功，新环含桥接直线段，`assoc.paths` 仍只列源实体
    （桥接段不入来源），`hatch.rebuilt` 诊断不变；
  - 缺口 `> HPGAPTOL` 或 `HPGAPTOL 0`：拼接失败 → 既有降级（仅清关联、保留旧 hatch
    几何逐字不变、`hatch.association_lost`），不写部分环；
  - 自交/退化重建环由 `HatchGeometry::new` 拒绝 → 同样降级；
  - 锁定/冻结 hatch 层跳过、off/frozen 边界层仍重建、非关联 hatch 不动、自身在批次中的
    hatch 跳过等既有规则不变；预算/一次性事务/撤销重放（`RestoreStored` 不跑钩子）不变。

## 2. 改动文件

`cad-app`：

- `crates/cad-app/src/application.rs` — `execute` 同步会话 `HPGAPTOL`；新
  `sync_hatch_gap_tolerance`。
- `crates/cad-app/src/api/execute_api.rs` — `Commit` 路径同步。
- `crates/cad-app/src/app_drawing/refusal_invalid.rs` — 向 `hatch_edit_boundaries`/
  `hatch_edit_associate` 传 `session.hpgap_tol()`。
- `crates/cad-app/src/app_drawing/hatch_edit_boundaries.rs` — `gap_tolerance` 参数；
  `boundary_edit_loops` helper；拼接环/来源/诊断；关联路径按环写源。
- `crates/cad-app/src/app_drawing/hatch_edit_association.rs` — `gap_tolerance` 参数；
  复用 `boundary_edit_loops` 并按环匹配/记录来源。
- `crates/cad-app/src/app_drawing/annot_batch/mod.rs` — 重导出
  `require_on_plane`/`require_parallel_normal`（供 HATCHEDIT 复用同一投影校验）。
- `crates/cad-app/src/app_drawing/hatch_edit.rs` — 模块文档更新（ADDBOUNDARIES/ASSOCIATE
  的 `HPGAPTOL` 语义）。
- `crates/cad-app/src/tests/drawing/mod.rs` — 注册 `mod hatch_gap_followup;`。
- `crates/cad-app/src/tests/drawing/hatch_gap_followup.rs` — 新增测试（见 §3）。

`cad-db`：

- `crates/cad-db/src/drawing/entity_geometry.rs` — `DrawingDatabase.hatch_gap_tolerance`
  瞬态字段。
- `crates/cad-db/src/builder/next_construction_nonce.rs` — 构造器初始化 `0.0`。
- `crates/cad-db/src/drawing/hatch_rebind.rs` — 文档 + 字段 setter/getter。
- `crates/cad-db/src/drawing/stitch_tolerance.rs` — `append_hatch_updates(..., gap_tolerance)`、
  `rebuild`/`try_rebuild`/`stitch_shapes` 传参。
- `crates/cad-db/src/drawing/stitch_edges.rs` — `stitch_edges(edges, gap_tolerance)`、
  `bridge_free_endpoints`、`loop_from_path` 桥接段处理。
- `crates/cad-db/src/drawing/block_edit/apply_drawing_changes_combined.rs`、
  `crates/cad-db/src/drawing/param/apply_parametric_update.rs`、
  `crates/cad-db/src/drawing/param/set_active_configuration.rs` — 3 个调用点传
  `self.hatch_gap_tolerance()`。

`docs`：

- `docs/compatibility.md` — HATCH 行、HATCHEDIT 行、HPGAPTOL 行追加 R61 说明。
- `docs/validation-hatch-gap-followup-r61.md` — 本文件。

## 3. 测试名单（新增）

`crates/cad-app/src/tests/drawing/hatch_gap_followup.rs`：

- `hatchedit_add_boundaries_bridges_a_line_chain_gap_within_hpgaptol`：缺口 0.2 ≤ 0.5 的
  `LINE` 链经 `ADDBOUNDARIES` 成为第二个环；5 点几何、全 bulge 0；关联路径 `[2,3,4,5]`；
  `hatchedit.applied` + `hatch.gap_bridged`（HPGAPTOL 0.5、HATCHEDIT）；一 revision/一
  undo；UNDO 恢复 1 环与 1 路径、REDO 恢复 2 环。
- `hatchedit_add_boundaries_bridges_at_the_gap_tolerance_and_refuses_beyond_or_zero`：
  默认 0 → `hatch.boundary_open` 零写入（revision/undo/环/实体数不变）；0.1 < 0.2 →
  `hatch.boundary_open` + `HPGAPTOL is 0.1` + “a gap larger than HPGAPTOL is never
  bridged”；0.2 == 缺口（含边界 `<=`）成功为 2 环。
- `hatchedit_remove_boundaries_matches_a_bridged_line_loop_on_the_hatch_plane`：
  移除桥接环后剩 1 环，关联只剩实体 1。
- `hatchedit_associate_rebuilds_a_bridged_line_chain_with_hpgaptol`：创建桥接环的关联只
  列 `[1,2,3,4]`；DISASSOCIATE；0.1 下 ASSOCIATE 为 `hatch.boundary_open` 零写入；0.5 下
  成功重建相同记录且几何不变；重复为 `hatchedit.unchanged`；UNDO/REDO 序列。
- `hatch_rebind_bridges_a_moved_line_boundary_within_hpgaptol`：闭合四 `LINE` 环创建
  hatch（4 点），MOVE 左边线 −0.3 使两角缺口各 0.3（== HPGAPTOL 0.3）；`hatch.rebuilt`
  出现、`association_lost` 不出现；关联仍 `[1,2,3,4]`；环 6 点（+2 桥接端点）全 bulge 0；
  fill 改变；变化 2 行（边界 + hatch）一事务；一 undo 步；UNDO 恢复边界与 hatch、REDO 重放。
- `hatch_rebind_degrades_when_the_gap_exceeds_hpgaptol_or_the_default_zero`：默认 0 下
  MOVE −0.3 → `hatch.association_lost`（无 `hatch.rebuilt`）、关联清空、旧环逐字保留、
  2 行一事务、UNDO/REDO；HPGAPTOL 0.29 < 0.3 同样降级。
- `hatch_rebind_bridges_a_grip_stretched_line_endpoint_within_hpgaptol`：GRIPSTRETCH 拖
  `LINE` 起点端点使一角缺口 0.3（另一角仍闭合）；`hatch.rebuilt`、关联不变、环 5 点
  （+1 桥接端点）；一事务/一 undo；UNDO/REDO。

既有测试回归相关（未改断言，预期不变）：`hatch_gap_tolerance.rs`（R60 创建桥接）、
`hatch_edit_boundaries.rs`、`hatch_edit_association.rs`、`hatch_rebind.rs`（含
`move_closed`/`move_closed_kinds`/`grip_assoc`/`stretch_assoc`/`hatch_locked`）、
`hatch_rebind_parametric.rs`、`hatch_stitch.rs`。

说明：`cad-db` 的 `append_hatch_updates` 签名改变，但 cad-db 内没有直接调用它的单元测试；
现有 `cad-db` crate 测试只经 `apply_drawing_changes*`/参数更新等公共入口间接覆盖（默认
`0.0` 保持旧行为），3 个内部调用点已全部同步。

## 4. 已运行的门禁（实跑，仅静态）

| 门禁 | 结果 |
|---|---|
| `rustfmt --edition 2021 --config skip_children=true` 全部改动 `.rs`（含新测试与 include 片段） | 通过（全部解析/格式化成功） |
| `python3 scripts/check-file-size.py` | 通过（9385 文件，上限 1000 行） |
| `python3 scripts/check-file-naming.py` | 通过 |
| `python3 scripts/check-architecture.py` | 通过（42 packages，无环） |
| `python3 scripts/check-command-docs.py` | 通过（0 mismatch；未改命令表/选择子/别名） |

**NOT RUN**：`cargo test`/`cargo check`/`cargo build`/`cargo clippy`/`cargo fmt --check`
全仓、`npm test`/`npm run build`、任何 GUI/GPU/真机运行；按 lane 指令禁止执行。
因此本分支的编译/测试状态只能由主控合并后统一验证。**未运行的门禁不得写成通过**。

## 5. 边界（诚实声明）

- 不新增 `HATCHEDIT` 参数；`HPGAPTOL` 仍是唯一来源（会话 `session.hpgap_tol()`）。
- 不改命令表/`ARGUMENT_COMMANDS`/命令 ID/命令文案选择子/`.ymodel` minor/i18n。
- `HATCHEDIT` 的 `LINE`/`ARC` 支持是行为扩展（此前按 unsupported 拒绝）；`HPGAPTOL 0`
  下旧闭合 shape 路径逐字不变，开放 `LINE`/`ARC` 链按创建路径 `hatch.boundary_open` 拒绝。
- `ASSOCIATE` 只重建关联记录、不重写 hatch 几何；对桥接环形的是当前会话 `HPGAPTOL`：
  小于缺口即 `hatch.boundary_open`，不会回退去匹配“未桥接”几何。
- 关联重建的桥接计数**不**追加 `hatch.gap_bridged`（仅创建与 HATCHEDIT 边界转换产生该
  诊断；重建仍以 `hatch.rebuilt`/`hatch.association_lost` 为稳定语义）。
- cad-db 只通过 `DrawingDatabase` 瞬态字段/显式参数获得容差，不依赖 session crate；未经
  app `execute`/`execute_api` 同步的直接 DB 写入默认 `0.0`（无桥接旧行为）。
- 桥接段不是实体、不进 `assoc`、不进 `source_edges`；序列化/保存后重开不保留容差字段
  （它本来就不是文档状态），下一次命令按会话重新镜像。
- 未实现：反应器/实时联动、创建面板或 HATCHEDIT 对话框的 gap 开关、内部点式
  `ASSOCIATE`、图案选择对话框（均既有范围外）。

## 6. 主控合并注意点

1. **签名变化**：
   - `cad-db`：`append_hatch_updates(database, changes, gap_tolerance)`（3 个调用点已同步：
     apply_drawing_changes_combined / apply_parametric_update / set_active_configuration）；
     内部 `rebuild`/`try_rebuild`/`stitch_shapes`/`stitch_edges` 增参。
   - `cad-app`：`hatch_edit_boundaries(..., gap_tolerance)`、
     `hatch_edit_associate(..., gap_tolerance)`（仅 `refusal_invalid.rs` 调用，已同步）。
   - 新 `pub(super) fn boundary_edit_loops`、`Application::sync_hatch_gap_tolerance`。
2. **`DrawingDatabase` 新字段**：`hatch_gap_tolerance: f64`。唯一字面量构造点是
   `builder/next_construction_nonce.rs`（已初始化 `0.0`）；若其他 lane 新增
   `DrawingDatabase { ... }` 字面量或做全字段解构/比较，需要补该字段。字段不序列化；
   `Debug` 输出会多一行。
3. **`Application::execute` 同步**：任何绕过 `Application::execute` 直接写 DB 的新的
   app 编辑入口（有 session 的场景）需要自行调用
   `sync_hatch_gap_tolerance(doc, session.hpgap_tol())` 才会让 `hatch_rebind` 桥接；
   现有 `execute` 与 `execute_api Commit` 已接。
4. **冲突热点**：`crates/cad-app/src/application.rs`（execute 开头 + 新方法）、
   `app_drawing/refusal_invalid.rs`（HATCHEDIT 调度）、
   `app_drawing/hatch_edit_boundaries.rs`/`hatch_edit_association.rs`、
   `docs/compatibility.md` 的 HATCH/HATCHEDIT/HPGAPTOL 三行。若并行 lane 改
   `hatch_stitch`/`hatch_boundary`/`stitch_edges`，请先合本分支或手工合并桥接分支。
5. **断言注意**：
   - 新测试断言桥接环的点序与点数（MOVE 2 桥 6 点、GRIPSTRETCH 1 桥 5 点、
     ADDBOUNDARIES 1 桥 5 点）、全 bulge 0、`assoc.paths()[..].boundaries` 只含源实体、
     `hatch.gap_bridged` 文案含 `HATCHEDIT`/`HPGAPTOL 0.5`、错误文案含
     `HPGAPTOL is 0.1`。
   - 现有 `hatch_edit_boundaries` 测试只使用闭合 `Polyline`/`Circle`，不受 `LINE`/`ARC`
     新分支影响；若合并后这些测试失败，优先检查 `boundary_edit_loops` 的源顺序与关联
     路径生成是否被改动。
6. **合并后建议验证命令**：
   `cargo test -p cad-app hatch_gap_followup`（或
   `cargo test -p cad-app hpgaptol` / `hatch_edit_boundaries` / `hatch_edit_association` /
   `hatch_rebind` 过滤）、`cargo test -p cad-db`（如有相关 hatch/param 测试）、
   `cargo check -p cad-app -p cad-db --all-targets --locked`、`cargo clippy` 与
   `cargo fmt --check`。**本次未运行，结果以主控实际运行为准。**
