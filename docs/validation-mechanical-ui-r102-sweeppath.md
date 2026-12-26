# 第 102 轮机械设计域：构造几何线作 SWEEP 路径/引导线

全部验证 **NOT RUN**（本 lane 只编辑源码、测试与文档，由主控统一运行）。

分支：`solidworks/r102-sweeppath`（基于 `main` `ac2c79de5`）。无 schema / `.ymodel` minor 变更。

## 改动边界

- 第 100 轮 `crates/cad-app/src/app_sweep_guide.rs::plan` 在读取实体后直接跳过
  `render_attributes.construction == true` 的行，导致构造 LINE/开放链不能进入 SWEEP 的
  profile/path/guide 任何角色。本轮改为**按角色区分**：
  - **profile 仍排除构造实体**：闭合直线 LWPOLYLINE、CIRCLE、闭合带弧 LWPOLYLINE、
    B-rep face 子元素等轮廓候选在 `construction == true` 时跳过（不进入 `profiles`）。
    闭合轮廓候选被排除后若剩余轮廓不足/不闭合，沿用既有拒绝：
    - 仅构造轮廓（无普通轮廓）→ `sweep.profile_missing`；
    - 普通 LINE 环中一条边为构造 → 剩余 LINE 行不闭合 → `close_line_ring` 既有
      `followme.profile_degenerate`，经 `reframe` 为 `sweep.profile_degenerate`。
    - 注：SWEEP 当前没有 `sweep.profile_not_closed` 码；LINE 环不闭合的既有码就是
      `sweep.profile_degenerate`，实现与测试均按现有码，不新造码。
  - **path / guide 接受构造实体**：开放的 LINE、开放 POLYLINE、ARC、SPLINE（以及带 bulge
    的开放 LWPOLYLINE）不再因 `construction` 被跳过。开放链（`chains`）按现状进入路径/引导线
    分类（第一条为 path，第二条为 guide）。
  - **构造 LINE 行延迟定角**：`plan` 的 `lines` 收集现在携带 construction 标记
    （`Vec<(Point3, Point3, bool)>`），在确定是否已有闭合轮廓后再分角色：
    - 已有闭合轮廓（闭合 LWPOLYLINE/CIRCLE/face 等）时，所有选中 LINE 行（构造 + 普通）
      经 `open_line_chain` 组成路径；构造与非构造混合的 LINE 链照常工作。原
      “LINE 行 + 开放链同时选中”按 `sweep.ambiguous` 拒绝的规则保持不变。
    - 没有显式闭合轮廓时，**仅非构造 LINE 行**经 `close_line_ring` 组成轮廓；构造 LINE 行
      不会进入轮廓环。若没有选择开放链，构造 LINE 行经 `open_line_chain` 作为路径
      （普通 LINE 环 + 构造 LINE 路径因此可用）；若无构造 LINE 路径则沿用
      `sweep.path_missing`。
  - 非构造实体的既有分支、错误码与校验顺序不变；既有 `sweep` 测试不改。
  - 非路径能力的构造实体（如 TEXT/INSERT/POINT 等其它几何）继续按第 100 轮的“跳过”处理，
    不新增可接受几何种类。
- LOFT 不变：`crates/cad-app/src/app_loft.rs::loops_from_refs` 仍跳过 construction section
  （第 100 轮 `loft.profile_count` 语义保持）。
- EXTRUDE/EXTRUDECUT/REVOLVE 经 `profile_from_refs`（`crates/cad-app/src/app_extrude/edge.rs`）
  仍跳过 construction 边；本轮未改。
- `crates/cad-app/src/app_sweep.rs` 的路径采样、单段 kernel 拉伸、多段 B-rep 构造与诊断逻辑
  未改；仅在 `app_sweep_guide.rs` 的 `plan` 改动角色过滤，模块文档补一句 construction 语义。
- `docs/compatibility.md` 只把第 100 轮段落中的
  “`profile_from_refs`/LOFT section/SWEEP profile·path·guide 均跳过构造实体（构造实体不能参与轮廓/路径）”
  改为：“`profile_from_refs`/LOFT section/SWEEP profile 跳过构造实体；第 102 轮起 SWEEP
  路径/引导线可接受构造实体（轮廓仍排除构造实体）”。未改其它轮次/其它句子。
  `docs/validation-mechanical-ui-r100-construction.md` 未改（第 100 轮边界记录保留为历史事实）。

## 测试新增（`crates/cad-app/src/tests/construction.rs`，未运行）

新增辅助：`open_path`（开放直线 POLYLINE）、`arc_entity`（ARC）、`choose`（直接写 selection，
不走 SELECT 命令）、`run_sweep`、`undo_depth`、`has_solid`。新增 7 个用例：

- `a_construction_line_path_sweeps_an_ordinary_line_ring_into_one_solid`：
  普通 LINE 环（`rectangle`）+ 两条构造 LINE 组成的开放路径 → SWEEP 成功生成 `AcDb3dSolid`，
  revision +1 一事务、undo depth 1 一步撤销；撤销后无实体；源构造 LINE 标记保持。
- `a_construction_line_path_is_accepted_with_a_closed_polyline_profile`：
  普通闭合 POLYLINE 轮廓 + 两条构造 LINE 路径 → SWEEP 成功、一事务/一步撤销。
- `a_mixed_construction_and_ordinary_line_chain_is_a_sweep_path`：
  普通闭合 POLYLINE 轮廓 + 一条普通 LINE + 一条构造 LINE 的混合开放链 → SWEEP 成功；
  构造 LINE 保持构造标记、普通 LINE 保持非构造。
- `a_construction_guide_is_accepted`：普通轮廓 + 普通开放 POLYLINE 路径 + 构造开放
  POLYLINE 引导线 → SWEEP 成功并输出 `sweep.guide_mapped`；引导线标记保持。
- `a_construction_arc_path_is_still_sampled_as_a_path`：普通 LINE 环 + 构造 ARC 路径 →
  SWEEP 成功并输出 `sweep.approx_path`。
- `a_construction_profile_line_is_still_excluded_from_sweep`：LINE 环一条边为构造 +
  普通路径 → 拒绝 `sweep.profile_degenerate`，不写 revision/undo，无实体。
- `a_construction_only_profile_is_still_excluded_from_sweep`：闭合 POLYLINE 轮廓整体为构造 +
  普通路径 → 拒绝 `sweep.profile_missing`，不写 revision/undo，无实体。

既有 `crates/cad-app/src/tests/drawing/sweep.rs` 未改，作为“非构造路径行为不变”的回归覆盖。
既有 `loft_skips_a_construction_section` 未改，确认 LOFT 仍跳过构造 section。

## 主控验证命令（全部 NOT RUN）

```bash
cargo test -p cad-app construction --locked
cargo test -p cad-app sweep --locked
cargo test -p cad-app --lib --locked
cargo fmt --all -- --check
cargo clippy -p cad-app --all-targets --locked -- -D warnings
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
git diff --check
```

## 风险点 / 未验证边界

- 本 lane 未编译、未运行测试；上述行为由主控验证前只能视为源码级改动。
- 新测试使用多段路径 / 引导线 / 采样路径，走 `commit_multi_segment_sweep` 的手工 B-rep
  构造，不依赖注入的 solid modeler；单段直路径仍沿用原 kernel 拉伸路径（未改）。
- 构造 LINE 与显式闭合轮廓 + 独立开放链同时选中时，现有 `sweep.ambiguous` 规则会把构造
  LINE 也视为路径候选并拒绝（第 100 轮该行会被直接跳过）。这是仅针对构造选择的既有歧义
  语义延伸，未放宽非构造行为。
- 没有显式闭合轮廓且已有开放链路径时，同选的构造 LINE 行不会替代该链，而是仍使用链为路径
  （与第 100 轮“跳过构造行”的观察一致）；不做新的歧义拒绝。
- 无 schema/minor 变更，不涉及 `.ymodel` 读写、快照或 UI；未验证任何 agent UI / SolidWorks
  真机等价性。
