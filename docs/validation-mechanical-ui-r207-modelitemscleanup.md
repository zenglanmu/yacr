# 验证记录：机械设计域第 207 轮 — `DRAWMODELITEMS` 顶层模型源过滤与曲线尺寸纸面越界裁剪（lane `modelitemscleanup`）

分支：`solidworks/r207-modelitemscleanup`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r207-modelitemscleanup`，基于 main `5d9efc427`，
含第 206 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了源码、测试与文档，所有验证由主控
统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未改依赖/patch、schema/minor、命令 ID/i18n/前端/
插件；无新增诊断码（复用 `drawitem.cap`/`drawitem.nothing`/`drawing.model_items`）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_items_model.rs`（513 → 559 行） | ① 源过滤：`drawing.entities()` 遍历条件加 `crate::app_drawing_detail_curves::is_model_source_layer(&drawing, entity.layer)`；② 新增私有 `generated_on_sheet(&entities, &on_sheet)`，CIRCLE/ARC/ELLIPSE 生成纸面尺寸实体后检查全部纸面点是否在图纸内，越界则整项跳过（`continue`，不 `push_rebased`、不增 `written`）；③ 模块文档更新 |
| `crates/cad-app/src/tests/drawing/model_items_filter.rs`（新增，473 行） | 8 个契约测试（§3）；fixture 为无 frame 手工图纸（默认 A4 `297 x 210`）、0..300 × 0..300 视图、identity 变换、空 `layer_overrides` |
| `crates/cad-app/src/tests/drawing/mod.rs`（+3 行） | 注册 `mod model_items_filter;` |
| `crates/cad-app/src/tests/drawing/model_items.rs`（137 行，**未改**） | 旧纯 LINE 回归测试不需要同步（§4） |
| `crates/cad-app/src/tests/drawing/model_items_curves.rs`（858 行，**未改**） | r206 曲线测试不需要同步（§4） |
| `crates/cad-app/src/tests/drawing/sheet_view_region.rs`（**未改**） | A3 纯 LINE 用例保持（§4） |
| `crates/cad-cli-tools/tests/drawing_model_items.rs`（**未改**） | 公共 host controller 纯 LINE 用例保持（§4） |
| `AGENTS.md` | `DRAWMODELITEMS` 句补：仅顶层模型源（排除 `VIEW_`/`SECTION_`/`DETAIL_`/`DETAILMARK_`/`CUTMARK_` 复制层）；曲线尺寸纸面实体越出图纸则跳过该项，全部跳过按 `drawitem.nothing` 拒绝零写入 |
| `docs/validation-mechanical-ui-r207-modelitemscleanup.md`（新增） | 本记录 |

## 2. 实现

### 2.1 源过滤（`app_drawing_items_model.rs`）

- 复用 r200 抽出的 `crate::app_drawing_detail_curves::is_model_source_layer(&drawing, entity.layer)`
  （与 `app_drawing_view_body::view_source_entities`、`DETAILVIEW` 同一条规则）：图层存在且名字不以
  `VIEW_`/`SECTION_`/`DETAIL_`/`DETAILMARK_`/`CUTMARK_` 开头（ASCII 不区分大小写）才算顶层模型源；
  未知层 id 视为普通用户层。
- 遍历条件（在几何 match 与 `saw_curve = true` 之前）：

  ```rust
  if entity.space != SpaceId::Model
      || !visible_layers.contains(&entity.layer)
      || !crate::app_drawing_detail_curves::is_model_source_layer(&drawing, entity.layer)
  {
      continue;
  }
  ```

  其后原有 model-space、可见层、viewport 冻结检查与顺序（`drawing.entities()` EntityId 升序）保持；
  去重键、`MODEL_ITEM_CAP`、cap 拒绝位置不变。
- **`saw_curve` 位置**：仍在几何 match 的 CIRCLE/ARC/ELLIPSE 分支入口置 `true`。由于复制层过滤在
  match 之前，被排除的复制层曲线**不会**触发曲线文案（`saw_curve` 保持纯 LINE 的 false）；被排除的
  复制层模型项也不计入 cap。
- 语义说明：用户层名以这些前缀开头（如 `VIEW_CUSTOM`）同样被视为复制层，与 `is_view_copy_layer`
  既有语义一致（`DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW` 的复制层规则）。
- 注意：`MAKEDRAWING` 新建视图的 `layer_overrides` 本就把这些前缀层冻结（`true`），所以复制层在
  `MAKEDRAWING` 视图上原本就因冻结被跳过；本过滤在**不冻结**复制层的视图（手工布局/外部导入视图等）
  上同样排除复制层几何。

### 2.2 曲线尺寸纸面越界检查

- 新增私有 helper：

  ```rust
  fn generated_on_sheet(entities: &[DbEntity], on_sheet: &impl Fn(f64, f64) -> bool) -> bool
  ```

  覆盖的几何种类（按实际 helper 生成 `LINE` + `TEXT`，并对其余纸面几何做保守完备检查）：
  - `Line`：`start`/`end` 两点的 `x`/`y`；
  - `Text`：插入点 `position.x`/`position.y`（不取文本高度/宽度，与任务要求一致）；
  - `Circle`/`Arc`：`center ± radius` 在 x/y 两轴的两个角点在图纸内（包围盒保守）；
  - `Ellipse`：`center ± (|major_axis.x| 或 |major_axis.y| + |major_axis|_xy * |ratio|)` 两角点
    （保守包围盒）；
  - 其它几何种类：`false`（保守拒绝；当前曲线尺寸 helper 只产生 LINE/TEXT）。
- `on_sheet` 沿用原闭包 `(0.0..=sheet_w).contains(&x) && (0.0..=sheet_h).contains(&y)`，其中
  `(sheet_w, sheet_h) = crate::app_drawing_sheet::sheet_size(&candidate, layout)`（frame 推导，无 frame
  回退 A4 `(297, 210)`）。
- CIRCLE/ARC/ELLIPSE 三个分支在调用
  `diameter_dimension_entities`/`radius_dimension_entities`/`ellipse_major_dimension_entities` 之后：

  ```rust
  if !generated_on_sheet(&generated, &on_sheet) {
      continue;
  }
  push_rebased(&mut entities, generated);
  written += 1;
  ```

  越界项整项丢弃（不写任何实体、不增 `written`、不影响后续项的 draw_order 序列）。
- 纯 LINE 分支的既有 `on_sheet` 双端点检查 + 翻转法向 + 仍不行则 `continue` 逐字未改。

### 2.3 空结果处理（旧行为核对）

- **旧纯 LINE 全部被 `on_sheet` 跳过时的行为**：r206 代码在生成循环后已有
  `if entities.is_empty() { return Err(invalid("drawitem.nothing", ...)) }`，纯 LINE 文案为
  `no visible model line could be placed on the sheet`，且在任何写入/发布之前返回。所以旧行为已是
  `drawitem.nothing` 零写入，**本轮未改变**。
- 本轮曲线被 `generated_on_sheet` 全部跳过时走同一 `entities.is_empty()` 分支；因 `saw_curve` 为 true，
  文案为 `no visible model geometry could be placed on the sheet`（`drawitem.nothing`，零写入、无
  revision/undo）。plans 为空时的早退分支（`the active view has no visible model lines/geometry to
  dimension`）未改。
- 混合模型：越界曲线被跳过，其余正常项仍一次事务写出，`written`/诊断计数只数实际写入项。

## 3. 新测试（`model_items_filter.rs`，8 项）

fixture：无 frame 手工布局（`sheet_size` 回退 A4 `(297, 210)`）、0..300 × 0..300 视图 clip、identity
model→paper、`layer_overrides` 为空（复制层实体既不被隐藏也不被冻结，旧实现会标注它们）。

| # | 测试 | 断言 |
|---|---|---|
| ① | `model_items_dimensions_only_top_level_model_sources_and_skips_copy_layers` | 顶层层 `0` 一条 LINE(10,10)-(30,10) + `VIEW_TOP`/`SECTION_1`/`DETAIL_1`/`DETAILMARK_1`/`CUTMARK_1`/`view_lower` 各一条不同位置 LINE → 只写 4 实体、revision +1、entity_count 仅 +4、paper 文本仅 `20.00`；复制层 6 条模型行仍在模型中（存在且非层 0） |
| ② | `model_items_refuses_when_only_copy_layer_geometry_is_visible` | 仅 `VIEW_TOP` LINE + `SECTION_1` CIRCLE（可见且未冻结）→ `drawitem.nothing` 且文案含 `no visible model lines to dimension`（复制层曲线不触发曲线文案）；revision/entity_count 不变 |
| ③ | `model_items_ignores_copy_layer_curves_in_the_pure_line_message` | 顶层 LINE + `VIEW_TOP` CIRCLE → 4 实体、文本仅 `100.00`，诊断整句逐字等于纯 LINE 成功文案（layout 1） |
| ④ | `model_items_keeps_ordinary_user_layer_circles` | 普通用户层 `MY_NOTES` 上 CIRCLE(50,40) r5 → 2 实体、revision +1、entity_count +2、文本 `Ø10.00`、诊断 `wrote 1 dimension(s)` + `visible model geometry` |
| ⑤ | `model_items_treats_user_layers_with_copy_prefixes_as_copy_layers` | 用户层 `VIEW_CUSTOM` 上 CIRCLE → `drawitem.nothing` 零写入（与 `is_view_copy_layer` 语义一致） |
| ⑥ | `model_items_skips_a_circle_whose_dimension_paper_entities_fall_off_the_sheet` | 视图 0..300 但图纸 A4 高 210：CIRCLE 中心 (100,205) r5（中心与 rim y=208.54 在图纸内，文本锚点 y=212.54 越界）→ `drawitem.nothing` 且含 `no visible model geometry could be placed on the sheet`；revision/entity_count 不变 |
| ⑦ | `model_items_skips_arc_and_ellipse_curve_dimensions_that_fall_off_the_sheet` | ARC（mid=(100,207) 在纸内、锚点 (104,211) 越界）+ ELLIPSE（major 端点 (100,207) 在纸内、锚点 (100,211) 越界）→ `drawitem.nothing` 零写入，同上曲线文案 |
| ⑧ | `model_items_writes_only_in_sheet_curve_items_when_another_curve_falls_off_the_sheet` | CIRCLE(50,40) 正常 + CIRCLE(100,205) 越界 → 只写 2 实体、文本仅 `Ø10.00`、诊断 `wrote 1 dimension(s)`、entity_count +2 |

## 4. 旧测试核对（未改动）

- `model_items.rs`：两条旧用例只用层 `0` 的纯 LINE，`MAKEDRAWING` 视图下所有线投影在 A4 内，未触及
  复制层过滤/曲线 on-sheet；`no_sheet` 前置错误不变。
- `model_items_curves.rs`：fixture 图层名为 `0`/`HIDDEN`/`1`（非复制前缀）；曲线都在 `MAKEDRAWING`
  拟合视图或固定 0..100 手工视图内，尺寸锚点（rim/mid/major + 4 mm）全部落在 A4 默认 `(297, 210)`
  内；纯 LINE 成功文案逐字断言不变；`model_items_skips_a_curve_whose_centre_is_outside_the_view_and_writes_nothing`
  仍走空 plans 早退（中心/view 外，与纸面越界不同分支，文案仍为 `no visible model geometry to dimension`）。
  > 说明：该文件的 10 项按静态代码核对无需改动；本 lane 未运行测试（NOT RUN）。
- `sheet_view_region.rs`：A3 用例只投影纯 LINE，`sheet_size` 从 A3 frame 推导（宽度 420），`on_sheet`
  与 layer 过滤不影响；层名仅 `0`。
- CLI `crates/cad-cli-tools/tests/drawing_model_items.rs`：纯 LINE 层 `0`，`MAKEDRAWING` 视图，
  16 对象/4 数值文本/undo 不变。
- 本次未改变任何错误码/错误文案：`drawitem.nothing` 现有 6 种内联文案逐字保留；新增路径只复用
  `entities.is_empty()` 分支已有的曲线文案。

## 5. 风险点

1. **被跳过的曲线项消耗实体 id**：`diameter_dimension_entities` 等 helper 在生成阶段通过
   `candidate.allocate_entity_id()` 取 id；越界跳过后这些 id 不写入但候选计数已推进。零写入失败路径
   候选被丢弃无影响；混合成功路径实体 id 会有空洞（单调不回退，`draw_order` 仍由 `push_rebased` 按
   `entities.len()` 连续编号）。现有测试不依赖连续实体 id。
2. **文本只按插入点判定**：与任务要求一致；文本外框超出右边界但插入点在纸内时不视为越界。
3. **`generated_on_sheet` 对 Circle/Arc/Ellipse 使用保守包围盒**：若未来曲线尺寸 helper 生成这些
   几何，可能比精确几何更早跳过（仅偏保守，不会写入越界实体）；当前 helper 只生成 LINE/TEXT。
4. **MAKEDRAWING 视图原本冻结复制层**：新过滤在 `MAKEDRAWING` 路径上是冗余保护；真正的行为变化在
   不冻结复制层的视图/手工布局上（新测试 fixture 即此场景）。
5. **复制层前缀命中用户层名**：`VIEW_CUSTOM` 等用户层被视为复制层（沿用 `DETAILVIEW` 现有语义，
   已写进 AGENTS.md 与模块文档）。

## 6. 主控验证命令（本 lane 全部 NOT RUN）

```bash
cargo test -p cad-app --lib model_items
cargo test -p cad-app --lib draw_model_items
cargo test -p cad-app --lib sheet_view_region
cargo test -p cad-cli-tools --test drawing_model_items
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

（clippy 全量 10 crate 门禁由主控按仓库 CI 命令统一运行；上述为覆盖本改动所需的最小集。）
