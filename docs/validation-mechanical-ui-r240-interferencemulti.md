# 机械设计域能力复刻第 240 轮 lane 记录（`interferencemulti`，2026-12-28）

分支 `solidworks/r240-interferencemulti`（基于 main `af21596c7`）。本文件是子智能体 lane 的实现与测试
设计记录；**本轮 lane 未运行任何 cargo / npm / 门禁 / 截图命令，所有验证均为 NOT RUN**，由主控在工作树
运行后回填结果。

## 1. 文件

| 文件 | 行数（改后） | 改动 |
|---|---|---|
| `crates/cad-app/src/app_interference.rs` | 551 → **619** | 模块文档与 carve-out 同步多体；新增 `INTERFERENCE_MAX_ENTITIES = 8`、`INTERFERENCE_MAX_EXACT_PAIRS = 4`、`REASON_PAIR_BUDGET`；`PairContext` 与 `check_interference_pair` 抽出单对评估；主函数校验 2..=8、逐行 AABB、按选择顺序两两成对评估。 |
| `crates/cad-app/src/tests/drawing/interference.rs` | 797 → **798** | 仅模块注释与测试 helper 的 `pub(super)` 可见性（供新 sibling 模块复用）；**既有两体断言逐字未改**。 |
| `crates/cad-app/src/tests/drawing/interference_multi.rs` | 新增 **391** | 多体 fake modeler 契约 5 项。 |
| `crates/cad-app/src/tests/drawing/mod.rs` | +2 | 注册 `mod interference_multi;`。 |
| `crates/cad-cli-tools/tests/interference_check.rs` | 216 → **333** | `check` 签名由 `[u128; 2]` 改为 `&[u128]`（两体既有用例只改调用点）；新增真实 solidcore 三体测试。 |
| `crates/cad-ui-core/i18n/en.json`、`zh-CN.json` | 各 1 行（键 5681） | 仅改写 `mechanical.item.interference.hint` 文案为多体/预算描述，**键数与键集不变**。 |
| `AGENTS.md` | 1 段 | `INTERFERENCECHECK` 句更新为 2–8 两两检查、最多 4 精确对、`interference.pair_budget`。 |

未改：命令 ID/schema/`FORMAT_MINOR`/插件/依赖/前端代码；`docs/compatibility.md`、
`docs/mechanical-command-target.md` 按 lane 分工由主控写；`app_drawing_detail.rs`（998 行）、
`argument-commands.ts`（999 行）、`mechanical-help-center.test.ts`（989 行）未动。

## 2. 多体规则

- 选择校验：`references.len() < 2 || > 8` → `interference.selection`，消息
  `INTERFERENCECHECK needs between 2 and 8 selected bodies or meshes, got N`。
- 逐 selected ref 校验顺序与旧完全相同：`foreign_document` → `not_addressable` → `missing` →
  `not_solid`；任一失败即返回 Err，零写入、无诊断、无 modeler 调用。
- 重复实体：任意 `i < j` 行 `EntityId` 相同 → `interference.same_entity`；两体选择（`rows.len() == 2`）
  保持旧文案 `select two different bodies/meshes`，3 个及以上用 `select each body or mesh once`。
  （`SelectionSet` 会按 ref 去重，实际选同一实体通常已被 arity 规则先拒绝。）
- 诊断顺序：先按选择顺序对每个选中行发 1 条 `interference.bounds`（`object` 为该实体），再按选择顺序
  字典序枚举 `i < j` 的对并逐对追加该对结果（`none` / `volume` / `candidate`，内核忙时先
  `interference.kernel_busy` 再 `candidate`）。两体时即 bounds(A), bounds(B), pair(A,B)，与旧一致。
- 每对：AABB 分离（容差 1e-9）→ `interference.none`（`entities A and B are AABB-disjoint ...`），不调内核；
  否则 `overlap_min/max`，依次：`exact_solid(a)`/`exact_solid(b)` 任一 Err → 对应具名 `candidate`
  （不消耗预算）；`solid_boolean_running()` → `kernel_busy` 诊断 + `candidate(REASON_KERNEL_BUSY)`
  （不消耗预算）；无 modeler → `candidate(REASON_NO_MODELER)`（不消耗预算）；`exact_pairs_used >= 4` →
  `candidate(REASON_PAIR_BUDGET)`；否则 `exact_pairs_used += 1` 并走既有 boolean + `MassProperties` 精确路径
  （空交集/零体积/`volume`/各 kernel/mass 失败候选文案逐字保留，仅 `id_a/id_b` 参数化）。
- 预算语义：**只统计真正进入精确布尔尝试的对**（精确闭合体双方、内核未忙、有 modeler，且预算未耗尽）；
  mesh/非闭合/无精确 B-Rep/无 modeler/内核忙/预算耗尽候选不消耗预算。预算上限 4 对，每对至多 1 次
  boolean + 1 次 mass 积分（内核调用最多 8 次）；第 5 个及以后符合条件的重叠对不再调用内核，发
  `interference.candidate`，reason `interference.pair_budget`，detail
  `the exact intersection budget of 4 pairs is exhausted; rerun with a smaller selection`。
- 仍只读：`changes: None`，不创建实体，drawing revision / undo 不变；`objects` 返回全部选中实体 id。

## 3. 消息变更（旧 → 新）

| 位置 | 旧 | 新 |
|---|---|---|
| `interference.selection`（N<2 或 N>8） | `INTERFERENCECHECK needs exactly two selected bodies or meshes, got N` | `INTERFERENCECHECK needs between 2 and 8 selected bodies or meshes, got N` |
| `interference.invalid_payload` 的 detail | `INTERFERENCECHECK takes no payload; select two bodies/meshes` | `INTERFERENCECHECK takes no payload; select 2 to 8 bodies/meshes`（code 不变） |
| `interference.same_entity`（仅 >2 选中重复） | 无 | `select each body or mesh once`（两体保持 `select two different bodies/meshes`） |
| `interference.candidate`（新增原因） | 无 | reason `interference.pair_budget`，detail 见上 |
| i18n `mechanical.item.interference.hint` | 只描述两个体 | 描述 2–8 两两、最多 4 精确对与 pair_budget；保留既有测试断言的全部关键词与 "not implemented" 否定断言 |
| `AGENTS.md` `INTERFERENCECHECK` 句 | 两个体 AABB 筛查、精确布尔未实现 | 2–8 两两检查、精确布尔体积、4 对预算 |

旧测试同步：`crates/cad-app/src/tests/drawing/interference.rs` 的
`the_check_refuses_bad_selections_and_a_payload` 只断言错误含 `interference.selection`/`not_solid`/
`invalid_payload`，**不断言 selection 文案**，无需改断言；`crates/cad-cli-tools/tests/interference_check.rs`
两体测试只把 `check(..., [a, b])` 改为 `check(..., &[a, b])`。未发现其它 `INTERFERENCECHECK` 文案断言
（grep 全仓 `needs exactly two selected bodies` / `select two different bodies` 无测试命中）。

## 4. 两体兼容证明

两个选中实体时：arity 接受；逐行校验顺序一致；重复检查循环只比较 `(0,1)` 且消息为旧文案；diagnostics
顺序 bounds(A)、bounds(B)、然后唯一一对 (A,B)；`exact_pairs_used` 起始 0 < 4，永不进入 `pair_budget` 分支；
单对内部顺序 `exact_solid → solid_boolean_running → modeler → stamp → Boolean Intersect → MassProperties`
与旧函数逐操作一致；`git diff` 中除上表列出的 selection/payload/same_entity 行与新增 budget 行外，所有
pair 分支的格式字符串、`candidate` helper、bounds/none/volume/kernel_busy 文本均逐字未改；`selected_outcome`
`objects` 对两体仍为两个 id。既有 15 个两体断言（`cad-app` 13 项 fake + `cad-cli-tools` 2 项真实）保持原样。

## 5. 新测试矩阵

`crates/cad-app/src/tests/drawing/interference_multi.rs`（fake modeler，均不写图）：

1. `three_overlapping_bodies_report_bounds_then_each_pair_in_selection_order`：A(0..10)、B(5..15)、
   C(12..22)（x 轴，y/z 0..10）；3 条 bounds 对象顺序 [10,20,30]；诊断码序列
   `bounds×3, volume(10,20), none(10,30 AABB-disjoint), volume(20,30)`；`objects=[10,20,30]`；
   revision/undo/实体数不变；内核调用恰好 `[Boolean, Mass, Boolean, Mass]`。
2. `five_overlapping_bodies_use_four_exact_pairs_and_report_the_rest_as_pair_budget`：5 个全重叠精确体；
   5 bounds + 4 volume + 6 个 `pair_budget` candidate（共 15 条诊断）；budget 文案含
   `exact intersection budget of 4 pairs is exhausted` / `rerun with a smaller selection` /
   `no penetration volume`；首个 budget 对为 `entities 2 and 3`；Boolean 调用 4 次、Mass 调用 4 次。
3. `non_exact_pairs_do_not_consume_the_exact_pair_budget`：精确体 10、mesh 20、精确体 30/40/50；
   4 个 mesh 对（`interference.mesh_not_supported`）不消耗预算 → 仍有 4 个 volume 精确对；(30,50) 与
   (40,50) 为 `pair_budget`；Boolean/Mass 各 4 次。
4. `the_check_accepts_two_to_eight_and_refuses_other_arities`：0/1/9 选中 → `interference.selection`，
   消息含 `needs between 2 and 8 selected bodies or meshes` 与 `got 0/1/9`；内核零调用。
5. `multi_selections_still_refuse_non_solid_foreign_and_missing_refs_without_writing`：3 选中含 LINE →
   `interference.not_solid`；doc2 的第 3 ref → `interference.foreign_document`；缺实体 999 →
   `interference.missing`；revision 不变、内核零调用。

`crates/cad-cli-tools/tests/interference_check.rs`（真实 solidcore）：

- 新增 `three_real_boxes_report_each_pair_exactly_and_read_only`：三个 10×10×10 盒
  A x[0,10]、B x[5,15]、C x[12,22]（y/z 0..10），`BOX` 建体；诊断码序列
  `bounds×3, volume(A,B), none(A,C), volume(B,C)`；A∩B 体积 `5×10×10=500`、B∩C `3×10×10=300`
  （消息断言 `volume=500.000000` / `volume=300.000000` 且含对应实体 id、`no temporary entity`、
  `not a proved bound`）；A-C 消息 `entities A and C are AABB-disjoint`；`objects` 三个 id；
  changes/measurement 为 None；revision 与实体数不变；无 candidate。
- 既有两体真实测试不变（仅 `check` 调用改切片）。

前端既有 `apps/desktop-ui/test/domain-pending-copy.test.ts` 对 `mechanical.item.interference.hint` 的
关键词断言逐条核对仍匹配（精确闭合实体 / 精确布尔求交 / 相交体积、表面积与形心 / 内核请求精度估计，
非证明界 / 不创建临时实体 / 具名候选并附原因 / 受限同步读 / 不提供批处理进度；英文对应短语；且不含
`exact boolean interference is not implemented`），但**未运行**。

## 6. 主控验证（NOT RUN）

以下命令本 lane 均未运行，主控在工作树中执行并回填结果：

```text
cargo test -p cad-app --lib interference --locked
cargo test -p cad-cli-tools --test interference_check --locked
cargo check -p cad-app -p cad-cli-tools --all-targets --locked
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
(cd apps/desktop-ui && npm test)
```

本轮 lane 未运行 cargo test/build/check、clippy、fmt、npm test/build/tsc、Python 门禁与任何截图；
以上全部 **NOT RUN**。真实 GPU / 真机 / 其它平台结论不适用。

## 7. 风险点

- 未编译：`PairContext` 的借用拆分（`drawing` 复制出 `&DrawingDatabase` 后再借 `context.diagnostics`）、
  `context` 借用结束后移动 `diagnostics`、`pub(super)` 测试 helper 可见性、`/`行宽与 clippy 规则均未由
  编译器验证；`too_many_arguments` 已用 `PairContext` 规避。
- 真实 solidcore 三体断言假定 `solidcore` 质量积分以 `{:.6}` 打印出 `volume=500.000000` 与
  `volume=300.000000`（解析值 5×10×10、3×10×10）；若内核返回的浮点误差在第六位产生
  `499.999999`/`500.000001`，需按主控实际输出放宽为 `volume=500`（fake 测试不受影响）。
- i18n hint 文案变长但不改键数与 JSON 结构；`check-i18n.py` 与前端 `domain-pending-copy.test.ts`
  只在主控运行时最终确认。
- 预算“只计真正进入精确布尔尝试的对”语义已写入模块文档与测试；若主控希望 mesh/无 modeler 对在预算
  耗尽后改报 `pair_budget` 而非原具名原因，需要调整 `check_interference_pair` 中预算检查的位置与测试 3。
- `docs/compatibility.md` 的 `INTERFERENCECHECK` 行仍描述旧两体/“精确布尔未实现”语义
  （按 lane 分工由主控更新）；`docs/mechanical-command-target.md` 未动。
- 两体 `interference.same_entity` 经 `SelectionSet` 去重实际上不可达（`[10,10]` 变成 1 ref 走 arity）；
  多体重复检查同样主要作为防御性分支，测试未直接覆盖重复（需绕过 selection 去重才能触发）。

## 主控验证修正（2026-12-28）

- `cargo fmt --all` 格式化 `interference_multi.rs` / `interference_check.rs`。
- 主控验证：`cargo check -p cad-app -p cad-cli-tools --all-targets --locked` 通过；`cad-app --lib interference` 18 passed；`cad-cli-tools --test interference_check` 3 passed（含真实 solidcore 三体测试：volume=500.000000/300.000000、A-C AABB-disjoint）；`cad-cli-tools --locked` 全部测试二进制均 ok（41 个 test result: ok）；`cad-app --lib` 5408 / 3 ignored；10-crate clippy、fmt、`npm test` 6761、门禁（i18n 11097、file-size 7488、architecture 42）通过。
