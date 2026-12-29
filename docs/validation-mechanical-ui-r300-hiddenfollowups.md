# Round 300 — `DRAWVIEW ... HIDDEN` 收尾：`DASHED` 线型行与配对两层多选

状态：**NOT RUN**（本 lane 仅编辑文件；未运行 cargo test/check/build、npm test/build/tsc、截图）。

主控验证命令：

```bash
cargo test -p cad-app --lib view_hidden --locked
cargo test -p cad-app --lib hidden_view_selection --locked
cargo test -p cad-app --lib hidden_view_linetype --locked
cargo test -p cad-app --lib hidden_view_pair_model_items --locked
cargo test -p cad-app --lib model_items --locked
cargo test -p cad-app --lib drawview --locked
cargo check -p cad-app --all-targets --locked
# 10-crate clippy + fmt
cargo fmt --all -- --check
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
# 门禁
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 实现摘要

### (A) 隐藏层确保 `DASHED` 线型行

- `crates/cad-app/src/app_drawing_view_hlr.rs`：
  - `hidden_dashed_linetype(candidate)`：
    - 先按 `linetype.name.eq_ignore_ascii_case("DASHED")` 在候选图纸的线型表查找。
      命中即复用：隐藏层 `LayerAttributes::linetype` 存**现有行的实际名称**（如小写
      `dashed`），不覆盖其名称/pattern/cycle/complex，也不产生新行/linetype patch。
    - 未命中：`candidate.allocate_linetype_id()` + 构造确定性
      `LineType { name: "DASHED", pattern: LinetypePattern::from_elements([0.5, -0.25]),
      complex: false }`（标准 AutoCAD DASHED：dash 0.5、gap 0.25 drawing units，
      `cycle = 0.75`）。不依赖外部 acad 表/字体/资源。
  - 新行与 HIDDEN 视图的实体、图层、layout 在**同一次**
    `apply_drawing_changes_with_blocks_display_layers_layouts_styles_and_linetypes`
    调用中提交（同一 transaction、一个 revision）；随后
    `publish_candidate_with_linetypes` 把 `LinetypePatch { id, before: None, after:
    Some(row) }` 与实体/图层/layout patch 记入同一个 `DrawingUndoRecord`。
    - 失败路径：所有构造先在 `drawing.clone()` 的 candidate 上完成，apply/validate
      任一失败都返回错误且不发布 candidate，原图 revision/图层/线型表/历史不变；
      `HIDDEN` 不会回退 `Continuous` 或写不可解析的假线型。
    - 多个 HIDDEN 视图：第一个创建行（若无），后续查找命中即复用，不重复建行；
      追加视图的 undo 只回退自身，不删除更早步骤创建的线型行。
  - 隐藏层 `hidden_layer_attributes(&linetype)` 始终设置 `linetype` 为该行名称；
    普通 `DRAWVIEW` 路径未改，不创建/引用 `DASHED`，仍用默认 `Continuous`。
  - 同步撤销/重做：历史 linetype batch 由既有
    `replay_drawing_changes_with_blocks_display_layers_layouts_styles_and_linetypes`
    与实体/图层/layout 同 revision 重放；一步 undo 回退图层+实体+新建线型行，redo
    一并恢复。`validate_linetype_batch` 的删除保护按 post-batch 图层/实体视图判断，
    同一步删除隐藏层（及其实体）后可删除该行；复用已有行时无 linetype patch，undo
    不会删除/改动原行。
  - 保存/重开：`LineType` 行本就在 drawing snapshot 的线型表编码内，随 `.ymodel`
    保存；重开后隐藏层 `linetype` 引用仍在（测试断言）。
  - 诊断 `drawing.view_hidden_created` 文案保持不变（未新增层/线型字段）；无 HIDDEN
    的旧诊断不变。
- 无新命令 ID/i18n/schema/minor/后端其它/依赖；无新表。

### (B) `DRAWMODELITEMS` 选中同一 HIDDEN 配对两层

- `crates/cad-app/src/app_drawing_items_model.rs::selected_view_viewport`：
  - 遍历全部选中引用（仍要求同一文档、整实体、无实例路径/子元素、在模型空间或活动
    paper layout、落在 `is_dimension_copy_layer` 层），先收集**去重后的选中层集合**。
  - 对每个选中层调用 `app_drawing_view_owner::copy_layer_view(drawing, layout_row,
    layer)`；所有层必须解析到**同一个 `CopyLayers`**（单层视图的
    `{visible: layer, hidden: None}`，或同一 HIDDEN 配对的
    `{visible, hidden: Some}`），否则返回 `None`。
  - 成功时投影旋转取 `CopyLayers.visible` 层的 `view_layer_rotation`，返回该层 id
    作为 `drawing_view_rotations` lookup 键（与 r299 单层 HIDDEN 的可见层规则一致；
    普通单层视图的 visible 即选中层，旧行为逐字不变）。
  - 因此 `VIEW_FRONT` + `VIEW_HIDDEN_FRONT` 多实体多选使用配对 viewport 的
    transform/clip/projection；同一配对单层选择不变。
- 旧行为保持：跨配对（`VIEW_HIDDEN_FRONT` + `VIEW_HIDDEN_RIGHT`）、配对+普通视图、
  两个普通视图、配对+模型实体、`SECTION_*`/`DETAIL_*` 混选、配对命名不匹配、用户层
  等解析失败/不属于同一 `CopyLayers` 时返回 `None`，`draw_model_items` 按既有逻辑
  回退到 `first_supported_view`（首受支持视图 + identity rotation）。其它命令
  （`DRAWSMARTDIM`/`CENTERMARK`/`CENTERLINE`）的旧歧义/未映射拒绝路径未改。
- 无新命令 ID/i18n/schema/minor/依赖。

## 文件/行数（编辑后，单文件 rustfmt --edition 2021）

| 文件 | 行数 | 变更 |
|---|---:|---|
| `crates/cad-app/src/app_drawing_view_hlr.rs` | 897 | `DASHED` 行复用/创建、同事务提交与 linetype undo patch；文档注释更新 |
| `crates/cad-app/src/app_drawing_items_model.rs` | 868 | `selected_view_viewport` 接受同一 `CopyLayers` 的多层选择；模块/函数注释 |
| `crates/cad-app/src/tests/drawing/view_hidden.rs` | 722 | 旧 `Continuous` 断言按新事实更新；追加 DASHED/undo/redo/快照断言 |
| `crates/cad-app/src/tests/drawing/hidden_view_linetype.rs` | 298 | 新 A 组测试（4 个） |
| `crates/cad-app/src/tests/drawing/hidden_view_pair_model_items.rs` | 259 | 新 B 组测试（2 个，含 5 个 fallback 场景） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 805 | 注册两个新测试模块 |
| `AGENTS.md` | — | HIDDEN 句更新：DASHED 自动确保/复用；DRAWMODELITEMS 跨配对多选 |
| `docs/validation-mechanical-ui-r300-hiddenfollowups.md` | — | 本文件（NOT RUN） |

## 旧测试同步（逐个旧 → 新）

只修改了一个旧断言（原“无 DASHED 时 `Continuous`”）：

1. `view_hidden.rs::front_hidden_creates_visible_and_hidden_layers_with_paired_overrides`
   - 旧：`drawing(&app).layer_attributes(hidden_layer).linetype == "Continuous"`，
     message `"no DASHED linetype row is fabricated; the layer name marks hidden lines"`。
   - 新：断言图纸恰有 1 条大小写不敏感 `DASHED` 行，名称 `"DASHED"`，
     `pattern.elements == [0.5, -0.25]`、`cycle == 0.75`、`complex == false`；
     隐藏层 `linetype == "DASHED"`；可见 `VIEW_FRONT` 层仍为 `"Continuous"`；
     并在该测试既有 undo/redo 处追加：undo 同时移除新建 `DASHED` 行，redo 恢复该行
     （pattern 不变）与隐藏层引用。
   - 该测试其它断言（revision +1、层数 +3、4 visible + 4 hidden rows、draw_order、
     viewports/overrides、诊断文案、objects 数）未放宽/未改。

未改旧断言的追加覆盖（仅增加断言，原断言保持）：

2. `drawview_front_without_hidden_keeps_the_historical_copy_rows_and_diagnostic`：
   追加普通 `DRAWVIEW FRONT` 不创建 `DASHED` 行。
3. `appending_a_hidden_view_refits_the_old_viewports_and_freezes_the_new_layers`：
   追加 `RIGHT HIDDEN` 恰创建 1 条 `DASHED` 行、隐藏层引用 `DASHED`、先前普通
   `VIEW_RIGHT` 仍为 `Continuous`。
4. `hidden_views_survive_snapshot_and_reinstall`：追加重开后 `DASHED` 行（名称/pattern/
   cycle）与隐藏层 `linetype == "DASHED"` 仍在。

其余旧 `view_hidden` / `hidden_view_selection` / `model_items*` / `drawview*` 测试未
编辑；旧单复制层视图与旧多视图回退断言预期逐字通过。

## 新测试矩阵

### A. `hidden_view_linetype`（4 个）

1. `hidden_view_creates_the_deterministic_dashed_linetype_in_the_same_step`：无
   `DASHED` 行 → HIDDEN FRONT 后恰建 1 条 `DASHED`（name/pattern/cycle/complex 精确
   断言）、隐藏层引用、可见层 `Continuous`、revision +1；一步 undo 删除行与层，
   redo 恢复同 id/pattern 与层引用。
2. `hidden_view_reuses_an_existing_dashed_row_case_insensitively`：预先插入小写
   `dashed` + 自定义 pattern `[2.0, -1.0]`；HIDDEN 后线型表逐字段（id/name/pattern/
   cycle/complex）与执行前完全相同、无新行，隐藏层 `linetype == "dashed"`；undo 不
   删除/改动该既有行，行名仍 `dashed`、pattern 不变。
3. `a_second_hidden_view_reuses_the_created_dashed_row_and_undo_peels_once`：HIDDEN
   FRONT 建行；HIDDEN RIGHT 复用同一 id、表中仍 1 条；revision 每命令 +1；第一次
   undo 只移除 RIGHT 视图/层并保留行，第二次 undo 移除 FRONT 与行；两次 redo 恢复
   同 id/pattern。
4. `plain_drawview_never_creates_or_references_dashed`：普通 DRAWVIEW FRONT + RIGHT
   后无 `DASHED` 行，两层 `Continuous`。

保存/重开由更新的 `hidden_views_survive_snapshot_and_reinstall` 断言（行+隐藏层引用）。

### B. `hidden_view_pair_model_items`（2 个）

1. `model_items_with_both_hidden_pair_layers_selected_uses_the_pair_viewport`：真实
   HIDDEN FRONT fixture；同时选 2 个 `VIEW_FRONT` 不同线段副本 + 1 个
   `VIEW_HIDDEN_FRONT` 副本；DRAWMODELITEMS 输出 4 行（1 线性尺寸）、实体 +4、
   revision +1、尺寸线/文本 `14.14` 经配对 viewport（index 1）transform 映射、在
   配对 viewport clip 内、诊断 `drawing.model_items` 含
   `wrote 1 linear dimension(s)`；一步 undo 移除 4 行，redo 恢复。
2. `model_items_pair_multi_selection_keeps_the_old_cross_view_fallbacks`：5 个场景
   对比同一 fixture 的未选择基线（对象数、排序后的 written rows、诊断文案逐项相等，
   成功回退而非拒绝）：
   - 跨 HIDDEN 配对：`VIEW_HIDDEN_FRONT` + `VIEW_HIDDEN_RIGHT`；
   - 配对 + 普通视图：`VIEW_HIDDEN_FRONT` + 普通 `VIEW_RIGHT`；
   - 两个普通视图：`VIEW_FRONT` + `VIEW_RIGHT`；
   - 配对 + 模型实体：`VIEW_HIDDEN_FRONT` + model LINE id 30；
   - 合成配对命名不匹配：`VIEW_FRONT` + `VIEW_HIDDEN_RIGHT`（同一 viewport 未冻结
     两层）。

## 风险点

- 本 lane **NOT RUN**：未编译、未跑测试、未跑门的 clippy/fmt/门禁；测试预期
  （尤其 HIDDEN FRONT 的 5 visible/4 hidden 行、配对 viewport index 1 的纸面坐标与
  `14.14` 文本锚点、两次 undo/redo 的行顺序与 revision 增量）系按源码推导，需主控
  实跑确认。
- 创建 `DASHED` 行的原子性依赖 combined apply + `publish_candidate_with_linetypes`
  的既有一步撤销路径；若图纸在无 `DASHED` 行时已有实体 render attribute 显式引用
  `DASHED`（dangling explicit name），undo 删除新行会被
  `validate_linetype_batch` 的 `linetype.in_use` 保护拒绝；正常命令路径不产生该
  状态，本 lane 未新增对此边缘状态的处理。
- 复用已有行按 `eq_ignore_ascii_case("DASHED")` 匹配，不做 `trim`（与 r298 原检测
  一致）；带首尾空白的行名不会命中。
- 新 B 测试的跨配对场景依赖第二个 `DRAWVIEW ... HIDDEN` 的 `_more` 路径正确接受既有
  配对 viewport（`projected_view_layer_ids` 已支持）；若追加布局 refit 行为与预期
  有偏差需按实际输出调整。
- `DRAWMODELITEMS` 跨配对两层多选从旧“混合层→第一受支持视图”改为配对 viewport；
  这是本轮目标行为变化，旧测试 `model_items_view` 的两个普通 `VIEW_*` 层混选回退用例
  仍应保持（解析为不同 `CopyLayers` → `None` → 回退）。

## 主控验证（2026-12-29）

- 主控修复：`hidden_view_pair_model_items.rs` glob 导入歧义（显式导入 `revision`/`viewport_transform`）；`cargo fmt --all`。
- 主控验证：`cad-app --lib hidden_view_linetype` 4 passed、`--lib hidden_view_pair_model_items` 2、`--lib view_hidden` 8、`--lib hidden_view_selection` 9、`--lib model_items` 66、`--lib drawview` 84、`cad-app --lib` 5724 / 3 ignored、`cad-ui-core --lib` 1667 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11127、file-size 7607、architecture 42、file-naming、command-docs 0 mismatches）全部通过；本轮无截图。
