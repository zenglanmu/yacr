# Round 59 lane `splinedit-elevate`：`SPLINEDIT ELEVATE` 精确 NURBS 升阶（2027-01-01）

> 工作树 `r59-splinedit-elevate`（分支 `r59/splinedit-elevate`，基于 `main` `a5b7faa08`，R58 `4d0f1cb40` 已在基线上）。
> 本 lane 提交：分支 `r59/splinedit-elevate` 的 head（`feat(splinedit): elevate the spline order exactly`；合并时以主控看到的 commit 为准）。
> 证据等级：**合成/契约级**；本 lane **未运行** cargo / npm（见下 NOT RUN），所有 Rust/前端测试为**已编写未执行**。

## 交付

- `ELEVATE` 从 R58 的具名 `splinedit.unsupported` 拒绝变为真实精确升阶；`FIT …` 仍为 `splinedit.unsupported`（未改）。
- 不新增命令表项、不改 `ARGUMENT_COMMANDS` 计数（`SPLINEDIT` 单键不变）、不改 `.ymodel` 结构与 minor、不改 public NURBS 语义。
- 一条事务 / 一步撤销 / 对称 redo，保持实体 id / layer / space / draw_order / type_key（`app_splinedit` 既有写路径复用，无新增写路径 / 无 `ChangeScope` 变化）。

## 语法（有界 typed 形式）

- `SPLINEDIT ELEVATE`（裸）→ 当前阶数 + 1。
- `SPLINEDIT ELEVATE <new_degree>` → 目标**阶数**（不是 order；官方 `Enter new order` 的 order = degree + 1，裸 `ELEVATE` 即官方默认 `new order = current + 1`）。语法层目标阶数限定 `2..=8`。
- Rust parser（`cad-ui-core::session::splinedit`）与前端 grammar（`argument-splinedit-grammar.ts`）镜像同一常量：`SPLINE_ELEVATE_MIN_DEGREE = 2`、`SPLINE_ELEVATE_MAX_DEGREE = 8`、`SPLINE_ELEVATE_MAX_CONTROL_POINTS = 1024`（导出在 `cad-app`）。
- 语法外（`ELEVATE 0` / `1` / `9` / `-1` / `x` / `5 6` / `2.5`）解析为 `None` → `splinedit.argument`（零写入）；`ELEVATE 2` 语法上合法（是否超过所选样条当前阶数由宿主机判定：`splinedit.degree`）。

## 算法（`crates/cad-app/src/app_splinedit/elevate.rs`）

1. 前置校验：目标阶数 > 当前阶数（否则 `splinedit.degree`）、≤ 8（`splinedit.max_degree`）；clamped 两端（首/末 p+1 个节点各自相等）且 `knots[p] < knots[n]`（否则 `splinedit.not_clamped`）；内部节点重数 ≤ degree+1（否则 `splinedit.invalid_definition`）；目标控制点数 `n + t·(distinct_knots − 1)` ≤ 1024（否则 `splinedit.point_budget`）；坏的定义（knot 数/权重数/非有限/非正权重/非降节点）仍由既有 `materialize` 报 `splinedit.invalid_definition`。
2. Bézier 分段提取：每个内部节点在齐次坐标 `(w·x, w·y, w·z, w)` 上用 Boehm 插入到重数 `p`；满断裂（重数 `p+1`）的相邻段不共享控制点，其余结点共享一个端点。
3. 精确 Bézier 升阶：每段按 `c_j = Σ_{i=max(0,j−t)}^{min(j,p)} C(p,i)·C(t,j−i)/C(q,j)·b_i`（`t=q−p`，`c_0=b_0`、`c_q=b_p` 精确）在齐次坐标升阶。
4. 重组为 C0 的 `q` 阶框架（内部节点重数 `q`；满断裂 `q+1`），再对每个内部节点做精确逆 Boehm 插入（劈分递推求解单个插入的逆线性系统）把重数降到 `m + t`（满断裂保持 `q+1`，连续性 `p−m` 不变）。
5. 结果：端部重数 `q+1`、内部重数 `m+t`、控制点数 `n+t·(distinct_knots−1)`、权重同步升阶（旋转不变地保持有理曲线）、全 1 权重简写保持空（`weights: []`）、knots 必写显式、`closed` 标志与重合端点保持（升阶首/末控制点精确等于源首/末点）、z 不压平；2D z 保持为 0。

## 拒绝清单（均在任何事务前，零写入、不升 revision、不记历史）

`splinedit.degree`（非增目标：`Some(<=当前)` 或已最大阶裸命令的检查顺序见实现：先 degree 后 max_degree）、`splinedit.max_degree`（目标 > 8；当前阶数 8 时裸 ELEVATE）、`splinedit.not_clamped`（非 clamped / 退化参数域）、`splinedit.invalid_definition`（内部节点重数 > degree+1、坏 knot/权重定义）、`splinedit.point_budget`（升阶后控制点 > 1024，不截断）。选择/空间规则沿用 R58（`splinedit.selection` / `not_spline` / `selection_space` / `not_addressable` / `foreign_document` / `missing`）；`splinedit.argument`（裸 `SPLINEDIT` 与语法外参数）。`FIT` 仍 `splinedit.unsupported`。

## 测试（已编写，未执行）

Rust（`cad-app`，`crates/cad-app/src/tests/splinedit/elevate.rs`，`mod elevate;` 由 `tests/splinedit.rs` 声明）：

- `splinedit_elevate_raises_the_order_exactly_with_one_transaction_undo_and_redo` — 裸 ELEVATE 3→4：degree=4、knots `[0×5, 0.5×2, 1×5]`、7 点、权重简写保持、closed 保持、首末控制点精确等于源、101 参数采样误差 < 1e-9（并断言该夹具 < 1e-12）、id/layer/space/draw_order/type_key/entity_count 保持、其他实体不动、revision +1、undo 恢复原帧、redo 对称。
- `splinedit_elevate_writes_the_typed_degree_and_keeps_rational_weights_paired` — fixture 54（显式权重 `[1,2,1,1,1]`、节点 `0.25`）`Some(5)`：degree=5、knots `[0×6, 0.25×3, 1×6]`、9 点、权重显式 9 个正有限、曲线误差 < 1e-9；再 `Some(8)`：degree=8、`0.25` 重数 6、knot 数 = 点数+9、曲线仍 < 1e-9。
- `splinedit_elevate_materialises_the_clamped_uniform_shorthand_and_keeps_weights_empty` — fixture 56（`knots: []`/`weights: []`）：显式 knots `[0×4, 0.5×2, 1×4]`、6 点、weight 简写保持空、曲线误差 < 1e-9。
- `splinedit_elevate_keeps_a_closed_loop_closed_and_coincident` — 先 `CLOSE` 再 ELEVATE：closed 保持、首末控制点相等且等于源首点、曲线误差 < 1e-9；随后 `OPEN` 在升阶后闭合帧上仍可裁剪闭合跨（6 点、域 `[0,0.5]`、帧合法）。
- `splinedit_elevate_preserves_full_breaks_mixed_multiplicities_and_z` — fixture 70（满断裂 0.5×3、显式权重、z≠0）2→3：满断裂重数 4、8 点、曲线 < 1e-9、z 保留；fixture 71（内部重数 1/3/2、显式权重、z≠0）2→4：17 点、重数 3/5/4、端部 5、knot 数 = 点数+5、曲线 < 1e-9。
- `splinedit_elevate_refuses_bad_degrees_unclamped_frames_and_budgets_without_writing` — `Some(0/1/2)` → `splinedit.degree`；`Some(9/64)` → `splinedit.max_degree`；degree-8 夹具裸 ELEVATE → `max_degree`、`Some(8)` → `degree`；非 clamped 夹具 → `not_clamped`；1024 点 degree-1 夹具（升阶需 2047 点）→ `point_budget`；内部重数 4 > degree+1 夹具 → `invalid_definition`；权重数错误夹具 → `invalid_definition`；空选择 → `selection`、LINE → `not_spline`、纸面 SPLINE → `selection_space`；`FIT` → `splinedit.unsupported`。每个拒绝都断言 revision/undo/drawing Arc 不变（`assert_refused`）。

Rust parser（`crates/cad-ui-core/src/session/tests/tests_commands/splinedit.rs`，已更新）：

- `splinedit_parse_closure_direction_weight_and_named_unsupported_options` — `ELEVATE` → `Elevate { degree: None }`、`ELEVATE 5` → `Some(5)`、`elevate 8` → `Some(8)`、`ELEVATE 2` → `Some(2)`；`FIT`/`fit join 1 2` 仍 `Unsupported { option: "FIT" }`。
- `splinedit_rejects_arguments_outside_the_grammar` — 反例加入 `ELEVATE 0/1/9/-1/x/5 6/2.5`（原 `ELEVATE 2` 移出反例）；reason 文本含 `ELEVATE [<new_degree>]`。

前端（`apps/desktop-ui/test/splinedit-argument.test.ts`，已更新）：

- ACCEPTED 加入 `SPLINEDIT ELEVATE 5`、`splinedit elevate 8`、`SPLINEDIT ELEVATE 2`；REFUSED 把 `ELEVATE 2` 换成 `ELEVATE 0/1/9/5 6/-1/x`；hint 断言改为 `ELEVATE \[<new_degree>\] raises the spline degree exactly` + `FIT DATA edits are not available`（en）/`ELEVATE \[<新阶数>\] 精确提升样条阶数` + `FIT DATA 编辑暂不可用`（zh）。

原有 R58 SPLINEDIT 测试仅两处语义更新：`tests/splinedit/refusals.rs` 删去 `Unsupported { option: "ELEVATE" }` 的旧断言（保留 `FIT`）；`tests/splinedit.rs` 文档首段与 `mod elevate;`。其余 `MOVE/ADD/DELETE/CLOSE/OPEN/REVERSE/WEIGHT` 测试未改。

## 实际执行（本 lane，静态门禁 + 格式化）

| 命令 | 结果 |
|---|---|
| `rustfmt --edition 2021 --config skip_children=true`（本 lane 改动的全部 `.rs`） | 通过（rustfmt 1.10.0-stable），`--check` 复核通过 |
| `python3 scripts/check-file-size.py` | `file-size OK: 9326 code file(s), limit 1000 lines`（新文件 `elevate.rs` 400 行、测试 `tests/splinedit/elevate.rs` 785 行、`app_splinedit.rs` 874 行、`tests/splinedit.rs` 858 行、parser 文件 155/200 行） |
| `python3 scripts/check-file-naming.py` | OK |
| `python3 scripts/check-command-docs.py` | OK：0 mismatches |
| `python3 scripts/check-i18n.py` | OK：11535 keys，2 catalogs，keys/placeholders consistent（hint 文本更新后键数不变） |
| `python3 scripts/check-architecture.py` | OK：42 packages |

## 离线 Python 原型（**非仓库测试证据**）

算法在写入 Rust 前用 `/tmp` 下的独立 Python 原型（不复用仓库代码、不提交）对照 de Boor 求值器验证：

- 夹具 3→4（`[0,0,0,0,0.5,1,1,1,1]`、5 点、全 1 权重）401 采样最大分量误差 `1.78e-15`；3→8 `3.55e-15`。
- clamped-uniform 二次 2→3 `8.88e-16`，2→8 `1.78e-15`；有理四分之一圆 2→3 `3.33e-16`，2→8 `4.44e-16`。
- 内部节点重数混合/满断裂/显式权重 fixture：`1.8e-15..5.3e-15`。
- 随机 300 例（p 1..4 → q p+1..8，内部节点重数 1..p，权重 0.5..2）：最差 `5.6e-10`（唯一病态例：内部节点在 0.01 处、p=4→6，逆插入除法放大舍入）；随机 400 例（含重数可达 p+1 的满断裂）：最差 `5.4e-12`。
- 结论用于设定测试容差 1e-9（夹具 50 另加 1e-12 严格断言）与模块注释里的数值边界；这些数字**不是** Rust 测试已运行的结果。

## NOT RUN（诚实边界）

- **NOT RUN**：`cargo test -p cad-app splinedit`、`cargo test -p cad-ui-core splinedit`、`cargo check/clippy/fmt --check`（任何 cargo 命令，按 lane 指令禁止）；`node --test apps/desktop-ui/test/splinedit-argument.test.ts`（未运行，测试为已编写未执行）；完整 `npm test`/`tsc --noEmit`（按 lane 指令禁止）；全量门禁 / 其它 crate 测试 / 真实宿主。
- 本 lane 的 Rust 测试与前端测试均**未经运行验证**；合并后须由主控运行 `cargo test -p cad-app splinedit`、`cargo test -p cad-ui-core splinedit`、前端 `splinedit-argument.test.ts` 再确认。
- 病态聚簇内部节点（如 0.01 处）升阶后曲线重测误差可达 ~1e-10（见上）；存储帧本身仍是合法且连续的 NURBS。
- 官方交互提示（`Enter new order` 分步提示/选取样条）未实现（typed 命令行为）；`-SPLINEDIT`、fit 点编辑仍是边界。
- 升阶后 `closed` 仅按存储标志保留；闭合样条按「重合端点 + closed 标志」建模（与 R58 一致），不引入周期节点重数。

## 主控合并注意点

- **计数**：`ARGUMENT_COMMANDS` 键数不变（仍 433，`SPLINEDIT` 单键）；command table / `ExtendedCommandId` / `RefusalId` 不变；`.ymodel` minor 不变；i18n 键数不变（11535，仅 `draw.kind.splinedit.hint` 文本）；`extended_refusals4` 的 9 项不变（`SPLINEDIT` 不在该表）。
- **语法**：`ELEVATE` 现在在 Rust parser 与前端 grammar 都接受 `ELEVATE 2..=8`（裸保持）；前端测试里 `SPLINEDIT ELEVATE 2` 从 REFUSED 移到 ACCEPTED —— 合并其他 lane 改 `argument-splinedit-grammar.ts` 或该测试时勿回退；`SPLINE_ELEVATE_*` 三个常量由 `cad-app` 根导出，若合并冲突注意 `lib.rs` 重导出列表。
- **断言**：`tests/splinedit/refusals.rs` 删 ELEVATE unsupported 断言；`app_splinedit::unsupported_option` 删 ELEVATE 分支（默认分支仍返回 `splinedit.unsupported`）；`splinedit.rs` 模块文档/`invalid_splinedit_argument_reason` 文案含 `ELEVATE [<new_degree>]`（前端 hint 断言按新文案）；`tests/splinedit.rs` 增加 `mod elevate;`。
- **文档冲突**：`docs/compatibility.md` 在「## Linux 宿主（2026-10-03 新增，主验收入口）」前插入 `### Round 59：SPLINEDIT ELEVATE（精确 NURBS 升阶）` 小节，并更新原「已明确的不支持项」表 `SPLINEDIT` 行（第 2230 行附近）；`docs/autocad-2026-command-coverage.md` 两处 SPLINEDIT 行更新。多 lane 改同一文件时按 anchor 合并。
- **未触及**：`docs/command-conformance/specs/splinedit.json` 与 `status*.json` 仍带 R58 之前的 `splinedit.unsupported: this build has no NURBS edit surface` 期望（R58 已未更新，属 conformance 生成物，本 lane 不动）；如要刷新需另跑 conformance 生成器。
