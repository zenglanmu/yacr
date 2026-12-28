# 机械设计域能力复刻第 291 轮 lane 记录（`centerlineangle`，2026-12-29）

分支 `solidworks/r291-centerlineangle`（基于 main `765d9d907`）。
本文件是本轮并行 lane 的实现与测试设计记录；**子智能体未运行任何 cargo / npm / 门禁 / 截图命令，
所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与读取事实

`CENTERLINE` 原先只接受两条平行 LINE：`midway_parallel_line`（`app_extended_edit4/cdorder.rs`）
按 `|ua × ub| > PARALLEL_TOLERANCE`（1e-9）拒绝非平行（`centerline.not_parallel`），模型分支
（`insert_similarity_tolerance.rs::center_line`）、纸面分支与副本分支（`paper_center.rs::paper_center_line`）
都调用同一 helper 再 `extend_centerline`。本轮仅新增非平行角平分线分支：

- 平行（含反平行、共线）逐字保留旧 `midway_parallel_line` 路径/几何/错误/文案；
- 非平行、非共线：XY 2D 行列式求两无限直线交点 P；两条 LINE 的单位方向 `u1`/`u2` 按各自
  start→end，角平分方向固定 `bis = normalize(u1 + u2)`（确定性，不受选择顺序影响；某条 LINE
  起点终点反转即切换到另一条角平分线）；中心线覆盖四条 LINE 端点在 `bis` 上相对 P 的投影
  `[min, max]`（全部为负时保持负范围，不裁剪到 0），构造 `P + bis*min` → `P + bis*max`；
- `EXTENSION` / `GAP` 仍调用既有 `extend_centerline`：`net = extension - gap`，两端各外移 `net`
  （跨度 `span + 2*net <= 1e-9` 按 `centerline.degenerate` 拒绝零写入）；
- 叉积 <= `PARALLEL_TOLERANCE` 的近平行仍进入旧平行路径（不会误判成角平分线），保留旧
  `no_overlap` / 旧几何；略高于阈值但近共线时交点很远，仍有限且按投影跨度构造；
- 无唯一 2D 交点（一维 XY 投影方向为零、det 相对容差为零）或 P/投影非有限按
  `centerline.degenerate` 零写入；既有 zero-length、`centerline.selection`、
  `centerline.unsupported`（非 LINE）、`centerline.no_overlap`、选项非有限/负值等错误保持；
- 模型 / 纸面 / 复制视图副本三条路径都改为 `centerline_between`（同一 helper）；纸面与副本仍走
  `commit_paper_center_entities`：layer 0、`SpaceId::Paper(layout)`、`draw_order = 805`、z = 0、
  一个事务/一步撤销；模型仍走 `commit_new_entities`（active layer、模型空间、一步撤销）；
- `centerline.applied` 诊断码与消息保持旧函数逐字不变（即便非平行仍为旧
  “one midway LINE across the projection overlap...” 文案）；
- 无新命令 ID / i18n 键 / schema / `.ymodel` minor / 前端 / 依赖；`draw.kind.centerline.hint`
  的英/中值同步为“平行中位线 / 非平行角平分线”（键数保持 11127）。

## 2. 代码改动

- 新 `crates/cad-app/src/app_extended_edit4/centerline_angle.rs`：`centerline_between`（平行判定与
  旧路径分发）、`angle_bisector_line`（2D 交点、3D 单位方向 `u1+u2`、四端点投影范围、有限/退化
  拒绝）；交点高度取 A 线在该参数处的 z（纸面 z=0，共享水平平面保持）。
- `crates/cad-app/src/app_extended_edit4.rs`：注册 `mod centerline_angle` 并导出
  `centerline_between`；模块文档补两 LINE 非平行角平分线。
- `crates/cad-app/src/app_extended_edit4/insert_similarity_tolerance.rs`：`center_line` 改调
  `centerline_between`（`midway_parallel_line` 导入仍由 helper 使用）；函数文档更新。
- `crates/cad-app/src/app_extended_edit4/paper_center.rs`：`paper_center_line` 改调
  `centerline_between`；函数文档更新。
- 新 `crates/cad-app/src/tests/drawing/centerline_angle.rs`（≤1000 行）与
  `crates/cad-app/src/tests/drawing/mod.rs` 注册。
- `AGENTS.md` CENTERLINE 句补非平行规则、平行旧行为、投影范围、EXTENSION/GAP、近共线/退化拒绝、
  三路径共用 helper。
- `crates/cad-ui-core/i18n/en.json` / `zh-CN.json`：仅更新 `draw.kind.centerline.hint` 值（原
  “parallel only” 文案），无新增键、无前端逻辑改动。

## 3. 旧测试同步（逐个旧→新）

1. `crates/cad-app/src/tests/extended_edit4/p3.rs`
   `centerline_refuses_non_parallel_lines_by_name`（断言 `centerline.not_parallel`、revision 不变、
   undo 0）→ `centerline_creates_the_angle_bisector_for_non_parallel_lines`：同 fixture
   （x 轴 (0,0)-(10,0) 与 45° 线 (0,4)-(5,9)）成功写 1 LINE、`centerline.applied`、undo 1，
   几何 (-4,0) 交点 22.5° 平分线两端 `(-0.5857864376269049, 1.4142135623730951)` →
   `(7.949747468305833, 4.949747468305833)`（1e-9）；`tests/extended_edit4.rs` 导出名同步。
2. `crates/cad-app/src/tests/drawing/paper_center_mark_line.rs`
   拒绝循环移除 `(vec![1,3], "centerline.not_parallel")`（纸面水平 y=90 与 45° y=x 现在按角平分线
   成功），其余 selection/unsupported/paper_space/no_overlap/degenerate 断言逐字不变。
3. `crates/cad-app/src/tests/drawing/paper_center_copy.rs`
   `centerline_copy_refusals_keep_the_existing_codes_and_write_nothing`：同层两条垂直副本
   （`VIEW_FRONT` 的 x 线 (0,0,10)-(100,0,10) 与 z 线 (0,0,0)-(0,0,50)）从断言
   `centerline.not_parallel` 拒绝改为成功写一张纸面 LINE：副本平面交点 (0,10)、45° 平分线覆盖
   四端点投影得 (-5,5)→(50,60)（副本坐标），经 FRONT viewport `model_to_paper` 落到纸面；
   `centerline.applied`、layer 0/Paper(1)/order 805/z=0、revision+1、count+1、一步 undo 后恢复；
   非 LINE 副本混选仍 `centerline.unsupported`，其它 paper_space 拒绝/零写入断言不变。
4. 其余旧测试（平行模型/纸面/副本几何与消息、选项、零长/gap 耗尽/selection/unsupported）未改。

## 4. 新测试矩阵（`centerline_angle.rs`）

1. `non_parallel_model_centerline_is_the_angle_bisector`：水平轴与过 (0,4) 的 45° 线 → 交点 (-4,0)、
   `bis=(cos22.5°,sin22.5°)`、四端点投影 min/max（t_min=4cos22.5°，t_max=14cos22.5°）精确端点、
   `centerline.applied` 旧文案、layer 0/Model、revision+1、undo 1、undo 恢复。
2. `non_parallel_model_centerline_uses_the_same_extension_gap_semantics`：垂直 90° 两线共享原点 →
   基准 (0,0)→(5,5)；EXTENSION 1 GAP 0.5（净 0.5）两端沿 bis 外移 0.5，跨度 10/√2+1；
   GAP 4 耗尽跨度 → `centerline.degenerate` 零写入。
3. `selection_order_and_direction_reversal_pick_the_ordered_bisector`：选择顺序交换 [2,1] 几何不变；
   第二条 LINE 起点终点反转 → `bis=normalize((1,0)+(0,-1))` → (-5,5)→(5,-5)（另一条角平分线）。
4. `parallel_pairs_keep_the_old_midway_geometry_and_near_parallel_threshold`：平行重叠 (2,8) → y=2
   中位线、反平行同结果、共线 (2,0)→(8,0)、叉积 1e-11 的近平行仍走旧中位线 (=线 A)、无重叠 →
   `centerline.no_overlap` 零写入。
5. `just_above_the_parallel_threshold_takes_a_finite_far_bisector`：叉积 2e-9 略超阈值，交点
   x=-5e9 仍有限，端点 ≈(0,5)→(10,5)（容差 1e-4，抵消误差），跨度 ≈10。
6. `angle_bisector_keeps_selection_and_degenerate_refusals`：1/3 条 LINE → `centerline.selection`；
   LINE+CIRCLE → `centerline.unsupported`；零长 LINE → `centerline.degenerate`；3D 竖直（XY 投影
   无方向）LINE + 水平 LINE → `centerline.degenerate`；全部零写入。
7. `paper_non_parallel_centerline_matches_the_model_geometry_and_paper_rules`：纸面同模型几何；
   layer 0/Paper(1)/order 805/z=0、旧诊断文案、revision+1、undo 1；纸面 mm 的 EXTENSION/GAP
   (1,0.5) 沿同一 22.5° 方向两端外移 0.5；两次 undo 恢复。
8. `front_copy_non_parallel_lines_write_the_paper_angle_bisector`：MAKEDRAWING + DRAWVIEW FRONT，
   选中 `VIEW_FRONT` 的水平/竖直整实体副本（(0,10)→(100,10) 与 (0,0)→(0,50)）→ 副本角平分线
   (-5,5)→(50,60) 经 viewport 映射写纸面 LINE；layer 0/Paper/order 805/z=0、旧诊断、源副本几何
   不变、revision+1、undo 1 恢复。

## 5. 主控验证命令（本 lane NOT RUN）

```bash
cargo test -p cad-app --lib centerline --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 6. 证据边界与风险点

- 本轮无新 i18n 键/前端逻辑/命令 ID/schema/minor 变更（仅 centerline hint 值更新）；`cargo test`、`cargo check`、clippy、fmt、门禁、
  前端与截图均 **NOT RUN**（子智能体硬性禁止运行），由主控执行后回填结果。
- 角平分线方向固定 `normalize(u1+u2)`，依赖每条 LINE 存储的 start→end 方向；反转某条 LINE 的
  起点终点得到另一条（垂直）角平分线，属已写明的确定性规则（不提供第二条/外角选项）。
- 平行判定复用旧 `|u1×u2| <= 1e-9` 阈值：恰好阈值内仍走旧中位线/旧错误；刚过阈值但近共线的
  两线交点非常远，投影时会因大数相减损失精度（本 lane 测试用 1e-4 容差断言有限结果）。
- 角平分分支按 XY 2D 行列式求交（3D 竖直/XY 投影退化为零方向按 `centerline.degenerate` 拒绝）；
  交点 z 取 A 线在交点参数处的高度，纸面/常规 z=0 模型不受影响；不处理非 XY 平面内的 3D 角。
- `centerline.applied` 诊断消息仍是旧 “one midway LINE across the projection overlap...” 文案，
  未新增 “angle bisector” 措辞（按需求保持旧函数不变）。
- 无新命令文档/兼容性表改动（主控负责 `docs/compatibility.md`/`docs/mechanical-command-target.md`）。
- 新文件行数：`centerline_angle.rs`（实现）115 行、`tests/drawing/centerline_angle.rs` 685 行；
  `paper_center_copy.rs` 957→978 行，均 ≤1000。

## 主控验证（2026-12-29）

- 主控修复：`centerline_angle.rs` 与 `p3.rs` 中的 sqrt2 近似字面量改为 `std::f64::consts::SQRT_2` 表达式（clippy approx_constant）；`cargo fmt --all`。
- 主控验证：`cad-app --lib centerline` 29 passed、`--lib extended_edit4` 38、`cad-app --lib` 5671 / 3 ignored、`cad-ui-core --lib` 1662 / 1 ignored、10-crate clippy、fmt、`npm test` 6849 / 0 failed、门禁（i18n 11127、file-size 7592、architecture 42、file-naming、command-docs 0 mismatches）全部通过。
- 主控真实宿主证据：重建 debug host 嵌入 r289 dist 后，用 `scripts/capture-full.sh --no-build` + Weston headless 打开 `drawing-mechanical.ymodel`，probe 点 Drawing → 局部视图按钮；读回 `detailButton=true`、error=no error；产出 `docs/evidence/mechanical-ui-r291-2026-12-29/r291-detail-panel.png`（1600×931，179652 bytes）与日志。截图显示局部视图面板（比例、CX/CY/R、创建局部视图、矩形局部视图、多边形局部视图）；仅布局/DOM 证据。
