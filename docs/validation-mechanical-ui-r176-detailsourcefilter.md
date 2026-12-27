# 验证记录：机械设计域第 176 轮 — `DETAILVIEW` 模型来源排除图纸视图复制图层（lane `detailsourcefilter`）

分支：`solidworks/r176-detailsourcefilter`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r176-detailsourcefilter`，基于 main `0d07cd225`，
含第 175 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：所有编译/测试/门禁结论 **NOT VERIFIED**，
由主控统一运行。仅对改动过的 Rust 文件单独执行过 `rustfmt --edition 2021`（纯格式化，非验证）。
无 schema/minor、无新命令 ID、无新诊断码、无 i18n/前端/插件改动。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_detail_curves.rs`（312 → 341 行） | 新增 `VIEW_COPY_LAYER_PREFIXES`（`VIEW_`、`SECTION_`、`DETAIL_`、`DETAILMARK_`、`CUTMARK_`）、`is_view_copy_layer(name: &str) -> bool`（`to_ascii_uppercase()` 后前缀匹配）与 `is_model_source_layer(drawing, layer) -> bool`（`drawing.layer(id)` 查名；未知图层 id 视为普通用户图层） |
| `crates/cad-app/src/app_drawing_detail.rs`（983 → 991 行，≤1000） | 模块文档补一段“来源仅取非复制图层的 Model 空间实体”；`detail_view` 的源实体过滤在 `entity.space == SpaceId::Model` 后追加 `.filter(\|entity\| is_model_source_layer(&drawing, entity.layer))`；其余收集/边界/POINT/CIRCLE/ARC/LINE/POLYLINE 处理、诊断与写入逻辑不变 |
| `crates/cad-app/src/tests/drawing/detail_source_filter.rs`（新增，621 行） | 7 个 `#[test]`（见 §4） |
| `crates/cad-app/src/tests/drawing/mod.rs`（608 → 609 行） | 注册 `mod detail_source_filter;` |
| `crates/cad-app/tests/drawing_detail_view.rs`（631 → 711 行） | 新增保存/重开用例（§4 第 8 项） |
| `docs/validation-mechanical-ui-r176-detailsourcefilter.md`（新增） | 本记录 |

## 2. 过滤规则（`detail_view` 模型来源）

`DETAILVIEW` 的源实体扫描（`app_drawing_detail.rs` `detail_view` 内 `drawing.entities()`）原为：

```text
entity.space == SpaceId::Model
```

现为：

```text
entity.space == SpaceId::Model
&& drawing.layer(entity.layer).is_none_or(|layer| !is_view_copy_layer(&layer.name))
```

`is_view_copy_layer`：图层名 `to_ascii_uppercase()` 后以 `VIEW_`、`SECTION_`、`DETAIL_`、
`DETAILMARK_` 或 `CUTMARK_` 开头即排除（ASCII 大小写不敏感）。这些前缀保留给应用自有复制图层：

- `DRAWVIEW`：`VIEW_TOP` / `VIEW_<direction>` / `STANDARD` 的 `VIEW_TOP`、`VIEW_FRONT`、`VIEW_RIGHT`；
- `SECTIONVIEW`：`SECTION_<n>`（剖面轮廓 + 剖面线）与 `CUTMARK_<n>`（剖切线/箭头/标签）；
- `DETAILVIEW`：`DETAIL_<n>`（细节副本 + 边界）与 `DETAILMARK_<n>`（父视图局部边界/标记）。

普通用户图层（`0`、自定义名如 `SKETCH`）与参考几何图层（如 `DATUM_*`）仍是顶层模型来源；
`DATUM_` 不在排除前缀表中。图层 id 在数据库里找不到时沿历史行为视为普通图层（不排除）。
过滤不影响 `model_bounds` / `drawing.detail_empty` 诊断语义：若边界内只有复制图层实体，
`Copies` 为空 → 按既有 `drawing.detail_empty` 拒绝且不写入（测试 ⑦ 锁定）。

## 3. 现有测试同步点

逐个读过 `detail_curves.rs`、`detail_exact_curves.rs`、`detail_ellipse.rs`、
`detail_ellipse_rotated.rs`、`detail_rect.rs`、`detail_poly.rs`、`detail.rs`、`multisheet.rs`、
`sheet_view_region.rs`、`tests/drawing_detail_view.rs`：

- 在 `DRAWVIEW` 之后执行 `DETAILVIEW` 的既有用例（`detail.rs` 的
  `detailview_after_a_side_view_shrinks_it_and_adds_a_third_viewport` /
  `detailview_hides_the_marker_in_other_views_and_keeps_the_requested_circle`、
  `detail_rect.rs` / `detail_poly.rs` / `detail_ellipse.rs` 的 `*_after_a_side_view_*`、
  `sheet_view_region.rs` 的 A3 用例）只断言 viewport 数/clip/layer_overrides/标签位置，
  不统计 DETAIL 层行数或几何；原模型几何仍在边界内，DETAIL 层内容不再含 `VIEW_*` 副本但
  这些断言不受影响 → **无需修改**。
- `detail.rs` 的 `detailview_refuses_bad_circles_empty_areas_and_a_fourth_view` 在同一文档连续两次
  `DETAILVIEW`（第二次在第一次的 DETAIL 层坐标范围内）；原模型内矩形几何仍在新半径内，第二次仍成功，
  仅不再复制第一次的 `DETAIL_*`/`DETAILMARK_*` 行 → 断言（成功 + 第四次 `drawing.detail_limit`）不变。
- `multisheet.rs` 的“sheet 2 detail 冻结在 sheet 1”只断言 layer_overrides；detail 中心 (20,20) r15
  仍含原模型矩形几何 → 不变。
- `detail_curves.rs` / `detail_exact_curves.rs` / 其余 `detail_*.rs` 无 `DRAWVIEW`/`SECTIONVIEW`
  前置，模型仅在图层 `0`，过滤后源集合与过滤前完全一致 → 不变。
- `tests/drawing_detail_view.rs` 既有用例无 `DRAWVIEW`/`SECTIONVIEW` 前置 → 不变。
- 未发现其他依赖 “Model 空间全量实体” 的 `DETAILVIEW` 过滤点：
  `grep -n "SpaceId::Model" app_drawing_detail.rs` 的源实体过滤仅 `detail_view` 一处
  （文件中其他 `SpaceId::Model` 只用于写入副本/边界的实体构造）。
- 无诊断文案/i18n 键变化；`drawing.detail_created` 的 `(N rows)` 按新的实际复制行数自然变化。

## 4. 新测试（`crates/cad-app/src/tests/drawing/detail_source_filter.rs`，7 个；另 1 个集成用例）

夹具复用 `view_curves_helpers` 的 `sheet_app` / `make_sheet` / `run` / `drawview` / `entity` /
`circle_geometry` / `line_geometry` / `layer_entities`；本地 helper：`model_line` / `model_circle`、
`detail_circle` / `detail_rect`、`detail_rows`（不含 id 的 `(type_key, draw_order, geometry)` 排序行）、
`circles_on`、`has_line`、`box_body`（与 `section.rs` 相同的显示 Body3d 盒）。

1. `detail_after_drawview_matches_the_control_without_view_copies`：
   模型 = LINE `(-10,0)-(10,0)` + CIRCLE `(0,0)` r5（图层 0）。对照文档只做
   `MAKEDRAWING` + `DETAILVIEW` 圆 `(0,0)` r8；实验文档先 `DRAWVIEW FRONT`
   （断言 `VIEW_TOP` 2 行、`VIEW_FRONT` 2 行），再同一 `DETAILVIEW`。**核心断言**：实验详情层
   `detail_rows` 与对照**逐行完全相等**（`type_key` + `draw_order` + 几何 Debug 串）；并精确断言
   详情层仅 3 行：1 条裁剪模型线 `(-8,0)-(8,0)`、1 个精确圆副本 r5、1 个边界圆 r8；
   `VIEW_TOP` 的圆/线副本与 `VIEW_FRONT` 的侧视线均未进入源。
2. `detail_after_sectionview_ignores_section_and_cutmark_layers`：
   模型 = LINE `(45,34)-(55,34)` + 显示盒 Body3d `[0,100]×[0,60]×[0,40]`（图层 0）；
   `SECTIONVIEW [0,30]-[100,30]` 写 `SECTION_<n>`（≥8 行轮廓+剖面线）与 `CUTMARK_<n>`
   （模型空间 5 行 = 剖切线 + 4 条箭头腿；另有 2 个 paper 标签）；再 `DETAILVIEW` 圆 `(50,30)` r10
   （剖切线穿过圆心、剖面线穿过边界）。断言详情层仅 2 行（模型线副本 + 边界圆）、线段
   `(45,34)-(55,34)` 1 条、圆仅 r10 边界；详情层任意 `type_key/geometry` 不与
   `SECTION_*`/`CUTMARK_*` 的模型行相等；原模型 LINE id 1 仍存在。**旧行为**：剖面轮廓/剖面线
   与 CUTMARK 剖切线/箭头会被当作顶层模型再次裁剪复制（详情层 >2 行且出现斜线）。
3. `a_later_detail_does_not_copy_an_earlier_detail_or_its_marker`：
   模型 = LINE `(-8,0)-(8,0)` + CIRCLE `(0,0)` r4。先 `DETAILVIEW` A 圆 `(0,0)` r12
   （详情层 3 行：线 + 精确圆 r4 + 边界 r12；`DETAILMARK_*` 模型行仅 1 个 r12 边界圆），
   再 `DETAILVIEW` B 圆 `(1,0)` r8（不同边界/位置，与 A 区域重叠）。
   断言：A/B 各自独立 `DETAIL_<n>` 层；B 后 A 层逐行不变；B 详情层恰 3 行（1 条裁剪线
   `(-7,0)-(8,0)`、1 个精确圆 r4、1 个边界圆 r8）；B 层无 r12 圆、无线段采样噪声、
   不含 A 的 `DETAILMARK_*` 模型圆；B 层无任何 `Text`（paper `DETAIL A` 标签不作为模型源）。
   **旧行为**：B 会复制 A 的线、重复的 r4 圆、把 A 的 r12 边界圆采样成大量线段并复制
   A 的 DETAILMARK 圆（详情层远多于 3 行）。
4. `detail_copies_entities_on_ordinary_and_custom_user_layers`：
   层 0 的 CIRCLE `(0,0)` r3 + 自定义 `SKETCH` 层的 LINE `(-5,0)-(5,0)`；
   `DETAILVIEW` 圆 `(0,0)` r8 复制两者 → 详情层 1 条线（区间精确）+ 圆 `[(0,0,3),(0,0,8)]`。
5. `copy_layer_prefixes_are_ascii_case_insensitive_and_reference_layers_copy`：
   直接 `DrawingDatabaseBuilder` 建层：`0`、`view_custom`、`section_x`、`detail_x`、`detailmark_x`、
   `cutmark_x`、`SKETCH`、`DATUM_REF`、`ViEw_Custom`；每层（除 `0`）一条位于 r10 详情边界内的
   模型线。断言详情层只有 2 条线：`SKETCH` 的 `(-3,0)-(3,0)` 与 `DATUM_REF` 的
   `(-1,6)-(1,6)`；全部小写/混合大小写复制前缀层均被排除，参考几何图层不被排除。
6. `rect_detail_after_drawview_matches_the_control`：
   模型 = LINE `(-6,0)-(6,0)` + CIRCLE `(0,0)` r3；对照 `DETAILVIEW RECT -5 -5 5 5`；
   实验先 `DRAWVIEW FRONT` 再同一 RECT 详情。**核心断言**：`detail_rows` 与对照逐行相等；
   详情层 5 条线（4 条矩形边界 + 1 条裁剪模型线 `(-5,0)-(5,0)`）、圆仅 1 个精确副本 r3；
   `VIEW_TOP`/`VIEW_FRONT` 副本（均落在矩形内）未进入源。证明 RECT 边界同样应用过滤。
7. `detail_with_only_a_view_copy_inside_refuses_as_empty`：
   模型单条 LINE `(0,0,10)-(10,0,10)`；`DRAWVIEW FRONT` 后 `VIEW_TOP` 压平 z 到 y=0，
   `VIEW_FRONT` 副本为 `(0,10)-(10,10)`（断言确实在内）；`DETAILVIEW` 圆 `(5,10)` r8
   的原模型线在 y=0（距圆心 10 > 8）不在边界内，边界内只有 `VIEW_FRONT` 副本。
   断言：按 `drawing.detail_empty` 拒绝；无写入（revision/实体数/图层数不变），sheet 仍为
   2 个 viewport（base + side）。锁定过滤后的空结果诊断语义。
8. 集成 `a_detail_after_a_projected_view_survives_save_and_reinstall_without_copy_duplicates`
   （`crates/cad-app/tests/drawing_detail_view.rs`）：
   既有 `database()` 夹具（外框 + 内矩形各 4 线），`MAKEDRAWING` → `DRAWVIEW FRONT` →
   `DETAILVIEW` 圆 `(75,40)` r10 → `snapshot_document` → 新 `HostController::install_snapshot`
   重开。断言重开后 3 个 viewport；详情层恰 4 条内矩形线（原模型副本一次，`VIEW_TOP` 副本不重复）
   且端点都在 r10 圆内；详情层仅 1 个圆（边界圆）。

### 未覆盖/跳过的点

- ⑦ 的“边界内只有复制层副本”已改用 §4 第 7 项构造（模型线在 3D z=10，`VIEW_FRONT` 副本落在
  不同 2D 位置）并通过 `drawing.detail_empty` 拒绝，不再跳过。
- 其他边界（POLY/ELLIPSE）与 RECT 共用同一个 `detail_view` 源过滤调用点，未逐一新增用例；
  RECT 用例已覆盖“边界过滤与模型来源无关”的变体。

## 5. 主控验证命令（本 lane 未运行）

```text
cargo test -p cad-app --lib detail --locked
cargo test -p cad-app --test drawing_detail_view --locked
cargo test -p cad-app --lib drawing --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 6. 风险点

- **未编译/未运行**：本 lane 只编辑文件；Rust 类型/借用/`is_none_or`（Rust 1.82+，toolchain 1.99.1）
  及测试断言数值需主控编译运行确认。已对改动 Rust 文件执行单独 `rustfmt --edition 2021`，
  全仓 `cargo fmt --all -- --check` 仍 NOT RUN。
- **后缀/前缀冲突**：`DETAIL_` 前缀同时匹配 `DETAIL_<n>` 复制层；`DETAILMARK_` 因以
  `DETAILMARK_` 开头而不属于 `DETAIL_` 前缀，但两者都在排除表中。用户若把普通图层命名为
  上述前缀（ASCII 大小写不敏感），会被视为图纸复制图层而不参与 `DETAILVIEW` 来源——这是
  文档化的保留前缀行为（与 `DRAWVIEW`/`SECTIONVIEW` 既有图层保留约定一致）。
- **首次 `DETAILVIEW` 的复制副本**：被过滤的仅“源扫描”，`DETAILVIEW` 自己写出的
  `DETAIL_*`/`DETAILMARK_*` 内容不变；父视图 marker、`layer_overrides`、undo、诊断
  `drawing.detail_created` 行数（按过滤后的实际复制数）均保持既有结构。
- **`DRAWVIEW`/`SECTIONVIEW` 自身**未加过滤（超出本轮范围）：它们若在已有视图副本之后运行，
  仍可能复制副本图层；本轮仅修复 `DETAILVIEW` 的模型来源。
- **既有测试**：断言仅读 viewport/clip/override 的 `*_after_a_side_view_*` 用例预期不变；
  `detail.rs` 连续两次 `DETAILVIEW` 的成功路径依赖原模型内矩形几何，仍成立。若主控运行后
  发现其他隐藏依赖（例如某测试以 `detail_created` 文案的行数做精确字符串比较），需按新事实同步。
- **§4 第 7 项几何假设**：`DRAWVIEW FRONT` 对模型 LINE 的投影按 `(x,y,z)→(x,z)` 并压平 z，
  该映射由 `app_drawing_view.rs`/`app_drawing_view_curves.rs` 实现与 r175 `view_curves` 用例锁定；
  若投影实现再次改变，该空边界测试需按实际调整。
