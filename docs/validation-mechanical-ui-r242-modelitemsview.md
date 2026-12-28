# 机械设计域能力复刻第 242 轮 lane 记录（`modelitemsview`，2026-12-28）

分支 `solidworks/r242-modelitemsview`（基于 main `938bd9417`）。本文件是子智能体 lane 的实现与
测试设计记录；**本轮 lane 未运行任何 cargo / npm / 门禁 / 截图命令，所有验证均为 NOT RUN**，由主控在
工作树运行后回填结果。

## 1. 目标与现状（读源码确认）

`DRAWMODELITEMS` 此前固定使用 `first_supported_view(layout_row)`：活动图纸第一个受支持 viewport。
`DRAWVIEW` / `DRAWVIEW STANDARD` 把投影副本写成 **`SpaceId::Model`** 行（`app_drawing_view.rs`
`copies.push(DbEntity { ... space: SpaceId::Model, ... })`），放在 `VIEW_TOP`/`VIEW_<dir>` 专用图层，
再由纸面 viewport 显示；`VIEW_*` 图层名在文档级全局唯一（每张图纸最多一组），跨图纸由
`freeze_layers_in_other_layouts` 在各 viewport 中冻结。

各 viewport 的 `layer_overrides`（`true` = 冻结）：

- `MAKEDRAWING` 默认 viewport：创建时冻结已存在的 `VIEW_*`/`SECTION_*`/`DETAIL_*`/`CUTMARK_*`/
  `DETAILMARK_*` 图层，模型层不冻结；没有 `VIEW_*` 副本时无未冻结 `VIEW_*` 层。
- `DRAWVIEW FRONT/RIGHT/...`：`viewports[0]`（顶视）冻结除 `VIEW_TOP` 外所有已存在图层，且显式冻结
  `front_layer`；`viewports[1]` 冻结除 `VIEW_<dir>` 外所有已存在图层，且显式冻结 `top_layer`。
  每个 viewport 恰好有一个未冻结的 `VIEW_*` 层。
- `DRAWVIEW STANDARD`：三个 viewport 分别只留下 `VIEW_TOP`/`VIEW_FRONT`/`VIEW_RIGHT` 未冻结。
- `SECTIONVIEW`/`DETAILVIEW` 额外 viewport：冻结所有候选层（`SECTION_*`/`DETAIL_*` 自身层因尚未装入
  candidate 而不在 map 中，未冻结），`VIEW_*` 层全冻结。

注意：实际副本实体 `space` 是 `SpaceId::Model`，不是 `SpaceId::Paper(layout)`。本 lane 的 helper 因此
接受 `SpaceId::Model` 或 `SpaceId::Paper(layout)`（后者仅作宽容处理，DRAWVIEW 当前不写纸面副本）。

## 2. 实现（逐行）

### `crates/cad-app/src/app_drawing_items_model.rs`（559 → 638 行）

- 模块文档（1–28 行）：把“first supported projected view”改为“first supported view 或所选投影视图副本层
  对应 viewport”，并说明选择映射与回退规则。
- import（28 行）：新增 `SupportedView`。
- 新增 `selected_view_viewport`（150–201 行）：
  1. 空选择 → `None`。
  2. 遍历 `session.selection.refs()`：每个 ref 必须
     `reference.document == command.document`、`instance.0.is_empty()`、`sub_element.is_none()`；
     实体存在；`entity.space` 为 `SpaceId::Model` 或 `SpaceId::Paper(layout)`；`drawing.layer(entity.layer)`
     存在且名称 `to_ascii_uppercase().starts_with("VIEW_")`。
  3. 所有 ref 必须指向同一个 `LayerId`；否则 `None`。
  4. 遍历 `layout_row.viewports`：只考虑 `viewport_transform(viewport)` 为
     `ViewportState::Supported(transform)` 的 viewport；要求所选层在该 viewport 的
     `layer_overrides` 中为未冻结（`get(&id).copied().unwrap_or(false) == false`）；再数
     `drawing.layers()` 中名称以 `VIEW_` 开头且未冻结的层，必须**恰好一个**且就是所选层；否则跳过。
  5. 返回 `(transform, &viewport.layer_overrides)`（与 `first_supported_view` 的 `SupportedView` 类型一致）。
- `draw_model_items` 选择 viewport（229–238 行）：
  `let selected = selected_view_viewport(...); let (viewport, _) = selected.or_else(|| first_supported_view(layout_row)).ok_or_else(...)?;`
  其余 `visible_layers`、`inside`、`MODEL_ITEM_CAP`、模型源遍历（`entity.space == Model`、层可见、
  `is_model_source_layer`）、投影、去重、纸面写入、事务/撤销、诊断消息均**未改**。

### `crates/cad-app/src/tests/drawing/mod.rs`（687 → 691 行）

新增 4 行注释 + `mod model_items_view;`（注册新测试）。

### `crates/cad-ui-core/i18n/{zh-CN,en}.json`（key 数 11097 不变）

更新既有 `drawing.item.model_items.hint`（zh/en）：说明选中投影视图副本层（`VIEW_*`）实体时按该视图视口
出尺寸；未选、多个视图图层或不可映射图层回退第一个受支持视图。无新增 key/占位符；未改任何键集。
仓库内没有对 `drawing.item.model_items.hint` 文案做精确断言的 TS 测试（`grep` 仅命中
`apps/desktop-ui/src/domains/mechanical/ribbon.ts` 的 hintKey 引用与 i18n 目录自身），因此无需旧→新同步测试。
`ui-copy-clean` 系列扫描未命中新文案的禁用词。

### 文档

- `AGENTS.md`（353–356 行）：`DRAWMODELITEMS` 句补选中 `VIEW_*` 副本层使用该视图 viewport、
  默认/多选/不可映射/无效选择回退第一受支持视图。
- 本文件（新增）。`docs/compatibility.md`、`docs/mechanical-command-target.md` 由主控更新。

不变项：无新命令 ID/参数/语法/UI 按钮/payload/i18n 键/插件/依赖；`DRAWSMARTDIM` 仍用第一视图；
`DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW` 的 `layer_overrides` 行为不变；r241 的模型源可见性规则不变
（`DRAWMODELITEMS` 仍不查 `layer_overrides` 决定模型源可见性，只把 `layer_overrides` 用于**选择哪个
viewport**）。

## 3. 回归测试矩阵

新增 `crates/cad-app/src/tests/drawing/model_items_view.rs`（655 行）。

夹具 helpers：`rectangle(id, x0, x1, y0, y1)` 写 4 条模型 LINE（layer 0、Model 空间）；
`app_with(layers, entities)`；`MAKEDRAWING` + `DRAWVIEW FRONT`/`STANDARD`；`copy_id`/`copy_ids` 从
`VIEW_*` 层找 Model 空间副本实体；`active_transform` 取 viewport 的 `ViewportTransform`；
`written_entities` 经 `outcome.objects` 取新写纸面实体；`paper_rows` 排序快照纸面全部实体几何 Debug 串；
`assert_dimension_line` 校验期望尺寸线端点（1e-6 容差）。

1. `model_items_with_a_selected_front_view_copy_use_the_right_band_viewport`（286 行）
   - 模型：`rectangle(10, -50, 50, -30, 30)`；前置断言 `viewports.len()==2` 且两 viewport 都冻结 layer 0。
   - 选中 `VIEW_FRONT` 层任一副本 LINE 后 `DRAWMODELITEMS`：`objects.len()==16`、entity count +16、
     revision +1；所有新写实体点（LINE 端点/TEXT 位置）落在 `viewports[1].paper_bounds()` 内
     且 x 大于第一 viewport clip 右边界（右带非左带）；首条模型 LINE 的尺寸线与
     `viewports[1].model_to_paper` 结果 +6 mm offset 一致；诊断 `drawing.model_items`、消息含
     `wrote 4 dimension(s)`/`visible model geometry`；与无选择 baseline 的 objects 数、排序文本、诊断消息
     逐字一致（证明对象数与文本值同默认）。
2. `top_view_model_and_mixed_view_layer_selections_fall_back_to_the_first_view`（385 行）
   - 选中 `VIEW_TOP` 副本 → 纸面快照、objects 数、诊断消息与 baseline 相同（第一 viewport）。
   - 选中模型 LINE 10（layer 0）→ 同上回退。
   - 同时选中 `VIEW_TOP` + `VIEW_FRONT` 副本 → 回退第一视图，不报错。
   - 选中 `VIEW_FRONT` 副本但 `instance` 非空（块成员路径）→ 回退第一视图。
3. `two_copies_on_the_same_view_layer_still_use_that_view_viewport`（440 行）
   - 同层两个 `VIEW_FRONT` 副本 → 使用 `viewports[1]`，16 objects 全部在右带 clip 内。
4. `view_layers_without_a_matching_viewport_fall_back_to_the_first_view`（470 行）
   - 手工 `VIEW_CUSTOM` 层（1 个 Model 实体，MAKEDRAWING 默认 viewport 冻结该层）→ 选中它回退第一
     viewport（16 objects 只来自 layer 0 矩形），纸张快照与无选择 baseline 一致。
   - 跨图纸：sheet1 `DRAWVIEW FRONT` 后 `NEWSHEET` 切到 sheet2，选中 sheet1 `VIEW_TOP` 副本 → sheet2 默认
     viewport 冻结 `VIEW_TOP`，回退 sheet2 第一 viewport（16 objects 全部在 sheet2 viewport 内，诊断含
     `on layout 2`）。
5. `standard_front_selection_uses_the_second_viewport`（573 行）
   - 模型 `rectangle(10, -50, 50, -10, 10)`；`DRAWVIEW STANDARD` 3 viewports；选中 `VIEW_FRONT` 副本 →
     16 objects 落在左下带（x 不达右带 `viewports[2]`、y 不达左上 `viewports[0]`）；首条模型 LINE
     尺寸线与 `viewports[1].model_to_paper` 一致。
6. `standard_right_selection_uses_the_third_viewport`（624 行）
   - 模型 `rectangle(10, -10, 10, -30, 30)`；`DRAWVIEW STANDARD`；选中 `VIEW_RIGHT` 副本 → 16 objects
     全部在 `viewports[2].paper_bounds()` 内；首条模型 LINE 尺寸线与 `viewports[2].model_to_paper` 一致。

既有测试未改：`model_items.rs`、`model_items_curves.rs`、`model_items_filter.rs`、
`model_items_after_view.rs`、`smart_dim*.rs` 全部保持；未选择 `VIEW_*` 副本（或无选择）时仍走
`first_supported_view`，行为逐字不变。

## 4. 行数

| 文件 | 改后行数 |
|---|---|
| `crates/cad-app/src/app_drawing_items_model.rs` | **638**（原 559） |
| `crates/cad-app/src/tests/drawing/model_items_view.rs` | 新增 **655** |
| `crates/cad-app/src/tests/drawing/mod.rs` | **691**（原 687） |
| `crates/cad-ui-core/i18n/zh-CN.json` / `en.json` | key 数均 **11097**，仅 hint 值变化 |
| `AGENTS.md` | 353–356 行补句 |
| `docs/validation-mechanical-ui-r242-modelitemsview.md` | 新增（本文件） |

未触碰：`app_drawing_detail.rs`（998）、`argument-commands.ts`（999）、
`mechanical-help-center.test.ts`（989）、`mechanical-hole.test.ts`（992）、`app_drawing_symbols.rs`（954）、
`model_items_curves.rs`（859）。全部代码/测试文件 ≤1000 行。

## 5. 主控验证命令（NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r242-modelitemsview
$HOME/.cargo/bin/cargo test -p cad-app --lib model_items --locked
$HOME/.cargo/bin/cargo test -p cad-app --lib model_items_view --locked
$HOME/.cargo/bin/cargo test -p cad-app --lib draw_smart --locked
$HOME/.cargo/bin/cargo test -p cad-app --lib smart_dim --locked
$HOME/.cargo/bin/cargo check -p cad-app --all-targets --locked
$HOME/.cargo/bin/cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
$HOME/.cargo/bin/cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-architecture.py
python3 scripts/check-file-size.py
python3 scripts/check-i18n.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-fixture-manifest.py
```

以上全部 **NOT RUN**：本 lane 只编辑文件，未运行 cargo test/build/check、npm test/build/tsc、截图或门禁。

## 6. 风险点

1. **投影方向**：`DRAWMODELITEMS` 的模型循环按 lane 契约保持原样，只把所选 viewport 的
   `model_to_paper`（纯均匀缩放+平移，`ViewportTransform` 不含视图旋转）用于模型源点。对
   `VIEW_FRONT`/`VIEW_RIGHT`/`VIEW_ISO` 等旋转投影，模型源点没有先做 `DRAWVIEW` 的同向投影旋转；
   只有正好落在该 viewport fit 包络内的源点才会写入，旋转视图的真实 3D 投影语义并未新增。
   这与 `DRAWSMARTDIM` 现有的“第一视图直接 `model_to_paper`”规则一致，但后续若需要按视图方向精确
   投影，应另开轮次改模型源投影路径（不在本轮范围）。
2. **手工/后建 `VIEW_*` 层**：若在 `DRAWVIEW` 之后新建一个 `VIEW_*` 层，它不在任何 viewport 的
   `layer_overrides` map 中，会按“未冻结”计入未冻结 `VIEW_*` 层数，可能使某 viewport 出现两个未冻结
   `VIEW_*` 层而不再匹配，从而选择任何 `VIEW_*` 层都回退第一视图（保守、无错误写入）。测试 4 覆盖了
   MAKEDRAWING 前已有的手工 `VIEW_CUSTOM`（map 中显式冻结）回退；未覆盖“DRAWVIEW 后新建”的保守回退。
3. **同一层多个实体**：允许选中同一 `VIEW_*` 层的多个整实体（测试 3）；若未来产品要求“只能单选”，
   需改为限定 refs 数量，当前按 lane 契约“所有选中实体都在同一可映射 `VIEW_*` 层”执行。
4. **诊断消息**：保持原消息逐字不变（不区分所选视图）；若外部文档/测试依赖消息区分 viewport，需要
   另行追加诊断，本轮按最小变更未加。
5. **测试几何**：front/standard 测试的几何中心与尺寸刻意选在能通过所选 viewport fit 包络的范围内，
   使测试成立；这依赖 r242 前的 `fit_transform_scaled` / band 布局不变。若后续改 band 布局，测试 1/5/6
   的坐标断言可能需要同步。

## 主控验证修正（2026-12-28）

- `model_items_view.rs` 纸面边界访问由 tuple 索引 `left[1][0]` 改为字段索引 `left.1[0]`（`front.1[0]`/`right.0[0]`/`front.1[1]`/`top.0[1]`/`front.0[1]` 同）；`wrote 4 dimension(s)`/`visible model geometry` 断言按实际仅线几何消息改为 `wrote 4 linear dimension(s)`/`visible model lines`。`cargo fmt --all`。
- 主控验证：`cad-app --lib model_items` 29 passed、`--lib drawing` 2750、`--lib view` 615、`cad-app --lib` 5416 / 3 ignored、`cad-ui-core --lib` 1612 / 1 ignored、10-crate clippy、fmt、`npm test` 6761、门禁（i18n 11097、file-size 7490、architecture 42）通过。
