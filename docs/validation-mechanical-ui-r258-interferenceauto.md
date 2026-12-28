# 机械设计域能力复刻第 258 轮：`INTERFERENCECHECK` 未选择时自动检查模型空间全部顶层体/网格（lane `interferenceauto`，2026-12-28）

**验证状态：NOT RUN。** 本 lane 只编辑文件，未运行任何 `cargo test` / `cargo build` / `cargo check`、
`npm test` / `npm run build` / `tsc` 或截图；下列测试与门禁结果由主控在合并后运行并记录。

分支：`solidworks/r258-interferenceauto`；基线：`main` `28dde063f`（含前 257 轮）。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `crates/cad-app/src/app_interference.rs` | 619→**654 行**：模块注释与 `interference_check` 文档补充未选择自动收集；`interference_check` 在 `session.selection.refs()` 为空时先取 `drawing`，收集 `space == SpaceId::Model` 且 `SemanticGeometry::Body3d(_) | Mesh(_)` 的实体，按 `entity.id.0` 升序构造 `SelectionRef { document: command.document, entity: entity.id, instance: InstancePath::default(), sub_element: None }`；随后统一走既有 2..=8 校验与逐实体/逐对评估。显式选择（非空）路径保持原顺序：payload → 数量校验 → `drawing()` |
| `crates/cad-app/src/tests/drawing/interference.rs` | 798→**803 行**：`the_check_refuses_bad_selections_and_a_payload` 的空选择段旧断言（`interference.selection`）改为自动收集 10/20 两网格成功、`objects=[10,20]`（LINE 30 不收集）；其余显式 1/去重 1/payload 拒绝断言未改 |
| `crates/cad-app/src/tests/drawing/interference_multi.rs` | 391→**604 行**：模块注释补自动收集；新增 `in_space`/`on_layer` 辅助；arity 循环旧→新 `(0,"got 0")`→`(0,"got 9")`（空选择自动收集 9 体）；新增 2 个测试（见 §3） |
| `crates/cad-cli-tools/tests/interference_check.rs` | 333→**477 行**：模块注释补空选自动检查；新增 `check_empty_selection` 辅助；新增 1 个真实 solidcore 三盒空选测试（见 §3） |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | 仅更新既有 `mechanical.item.interference.hint` 文案（补未选择时自动检查当前文档模型空间所有顶层体/网格，按实体 id 升序，2–8 上限与显式选择相同）；键数不变 **11105** |
| `AGENTS.md` | `INTERFERENCECHECK` 句补“未选择时自动收集当前文档模型空间所有顶层 `Body3d`/`Mesh`，按 entity id 升序，不做图层可见性过滤，2–8 上限与显式选择相同；显式选择顺序与规则不变” |
| `docs/validation-mechanical-ui-r258-interferenceauto.md` | 本文件（NOT RUN） |

无新命令 ID、参数、payload、schema/minor、插件/依赖；无新 i18n 键，仅更新既有 hint。

## 2. 自动收集规则

- 触发条件：`session.selection.refs().is_empty()`（显式选择非空时逐字沿用旧路径，含原错误顺序/消息/选择顺序）。
- 过滤：`entity.space == SpaceId::Model` 且 geometry 为 `SemanticGeometry::Body3d(_)` 或 `SemanticGeometry::Mesh(_)`；不收集 LINE/CIRCLE/ARC/ELLIPSE/SPLINE/POINT/TEXT/INSERT 等非体、不收集 `SpaceId::Paper(_)`/`SpaceId::Block(_)` 成员；不做图层可见性过滤（隐藏层上的体/网格仍收集，与显式选择一致）。
- 排序：自动收集结果按 `entity.id.0` 升序；显式选择保持选择（pick）顺序不排序。
- 组装：每个自动行构造 `SelectionRef { document: command.document, entity: entity.id, instance: InstancePath::default(), sub_element: None }`。
- 数量校验：自动收集数量 `<2` 或 `>8` → 与显式选择同一错误 `interference.selection: INTERFERENCECHECK needs between 2 and 8 selected bodies or meshes, got N`（N = 自动收集数量，自动为空 → `got 0`，自动 1 → `got 1`，自动 9 → `got 9`）。
- 后续：逐 reference 校验（foreign_document → not_addressable → missing → not_solid）、重复实体检测、逐行 `interference.bounds`（按自动 id 升序 / 显式选择顺序）、逐对 AABB→exact/kernel_busy/no modeler/pair_budget 评估、`selected_outcome` 的 `objects=rows 的 id` 全部复用，无额外诊断/消息变化。
- 只读：不建临时实体、不写图、不增撤销、revision 不变；自动空选在收集前先 `self.drawing(command.document)?`（空选 + 无效文档时文档错误先于 `interference.selection`；显式选择错误顺序不变）。

## 3. 测试矩阵

- `cad-app` `tests/drawing/interference_multi.rs::empty_selection_checks_all_top_level_model_bodies`：
  fixture 层 0 可见/层 1 隐藏；体 30 在隐藏层、体 10/20 在层 0（插入顺序 30→10→20 验证按 id 升序）；Paper 空间 `Mesh` 40；模型空间 LINE 50、CIRCLE 60。空选 `select(&mut session,&[])` → `objects=[10,20,30]`、码序列 `bounds×3 + volume(10,20) + none(10,30 AABB-disjoint) + volume(20,30)`、内核调用 `[Boolean Intersect, Mass, Boolean Intersect, Mass]`、`changes.is_none()`、无 undo、revision/实体数不变；随后显式 `[10,20,30]` 的 objects/诊断逐条（code/message/object）与自动结果相等。
- `cad-app` `tests/drawing/interference_multi.rs::empty_selection_with_fewer_than_two_bodies_is_refused`：
  1 个精确体 + LINE 20 + Paper Mesh 30 → 空选 `interference.selection` 含 `got 1`、内核零调用、revision 不变；仅 LINE 10 + CIRCLE 20 + Paper Mesh 30 → 空选 `got 0`、内核零调用。
- `cad-app` `tests/drawing/interference_multi.rs::the_check_accepts_two_to_eight_and_refuses_other_arities`（旧测试同步）：
  9 个精确体 fixture；空选择自动收集 9 → `got 9`（旧 `got 0`）；显式 1 → `got 1`；显式 9 → `got 9`；内核零调用。
- `cad-cli-tools` `tests/interference_check.rs::empty_selection_checks_all_three_real_boxes_read_only`：
  `HostController` + 真实 `SolidCoreModeler` 三 10×10×10 盒 A x[0,10]/B x[5,15]/C x[12,22]；`session.selection.clear()` 后执行 → `objects=[A,B,C]`、码序列 `bounds×3 + volume(A,B) + none(A,C AABB-disjoint) + volume(B,C)`、`volume=500.000000`/`volume=300.000000`、`no temporary entity`/`not a proved bound`、`changes.is_none()`、revision/实体数不变、无 candidate。
- 既有 `interference.rs` 其余两体测试、`interference_multi.rs` 其它测试（三体/五体 pair_budget/精确+网格混合/foreign/missing 拒绝）保持，显式选择行为不变。
- `apps/desktop-ui/test/domain-pending-copy.test.ts` 的 interference hint 关键词断言（精确闭合实体/精确布尔求交/相交体积、表面积与形心/内核请求精度估计，非证明界/不创建临时实体/具名候选并附原因/受限同步读/不提供批处理进度 + 对应英文）全部保留，文案仅前缀补自动收集说明。

## 4. 旧测试同步（逐个旧 → 新）

1. `crates/cad-app/src/tests/drawing/interference.rs::the_check_refuses_bad_selections_and_a_payload`：
   旧：无选择 → `expect_err("no selection")` 且错误含 `interference.selection`；
   新：无选择 → `expect("an empty selection auto-checks the model-space meshes")`，`outcome.objects == [ObjectId(10), ObjectId(20)]`（3 个 fixture 实体为 mesh 10、mesh 20、LINE 30，LINE 不收集；两 mesh AABB 不相交，无 modeler 也成功）。显式 1/去重 1/payload 拒绝未改。
2. `crates/cad-app/src/tests/drawing/interference_multi.rs::the_check_accepts_two_to_eight_and_refuses_other_arities`：
   旧循环 `[(0usize, "got 0"), (1, "got 1"), (9, "got 9")]`；
   新循环 `[(0usize, "got 9"), (1, "got 1"), (9, "got 9")]`（空选自动收集 9 体 → 拒绝 `got 9`；显式 1/9 原样）。

## 5. 主控验证命令

```bash
cargo test -p cad-app --lib interference
cargo test -p cad-cli-tools --test interference_check
cargo check -p cad-app -p cad-cli-tools --all-targets --locked
# 10-crate clippy（按主控既定 crate 列表）
# cargo fmt --all -- --check
# 门禁：check-file-size / check-i18n / check-architecture 等
```

以上均 **NOT RUN**（本 lane 未运行任何构建/测试命令）。

## 6. 风险点

- 图纸复制层（`VIEW_*`/`SECTION_*`/`DETAIL_*`）上的投影副本实际存于 `SpaceId::Model`，但当前 `DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW` 只复制 LINE/CIRCLE/ARC/ELLIPSE/SPLINE（视图体边展开成线），不写 `Body3d`/`Mesh`，所以 `space == Model` + 体/网格过滤不会误收复制层；若将来某路径把 `Body3d`/`Mesh` 写到复制层，会按“模型空间所有顶层体/网格”被自动收集（未做层名过滤，与显式选择对同一实体的校验一致）。
- 未做图层可见性过滤是有意选择（与显式选择校验一致）：隐藏层上的体/网格也会进入自动检查，数量超过 8 时会按 `interference.selection` 拒绝整条命令。
- 空选择时先读文档再校验数量：若空选择且 `command.document` 无效，返回文档查找错误而不是 `interference.selection`；显式选择（1/9 等）保持原“数量先于文档”的错误顺序。
- 自动收集复用显式路径的逐实体/逐对评估与 4 对精确预算；体/网格超过 8 个时不做分批或截断，直接按名拒绝。

## 主控验证修正（2026-12-29）

- 两个新 fake 测试插入 `SpaceId::Paper(LayoutId(1))` Mesh 但 fixture 缺 layout 1（数据库校验 `entity EntityId(40) references missing layout LayoutId(1)`）：`interference.rs::app_with` 与 `interference_multi.rs::empty_selection_checks_all_top_level_model_bodies` 的 builder 增加 `LayoutId(1)` 空 viewports Sheet1（`cad_db::Layout`）。
- 前端 gating `INTERFERENCECHECK` 由 `count: 2` 改为 `count: 0`（注释更新为 2..=8 或空选自动收集；host 负责数量上限）；`mechanical-domain.test.ts` 增加断言 `SELECTION_REQUIREMENTS.INTERFERENCECHECK.count === 0`（并 import）。
- 主控验证：`cad-app --lib interference` 20 passed、`cad-app --lib` 5479 / 3 ignored、`cad-ui-core --lib` 1614 / 1 ignored、`cad-cli-tools --test interference_check` 4 passed、10-crate clippy、fmt、`npm test` 6763 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11105、file-size 7500、architecture 42）通过。
