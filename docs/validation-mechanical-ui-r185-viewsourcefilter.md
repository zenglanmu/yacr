# 第 185 轮机械设计域：`DRAWVIEW` 模型来源排除图纸复制图层

分支：`solidworks/r185-viewsourcefilter`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r185-viewsourcefilter`，基于 main
`1bf1d06de`，含第 184 轮全部工作）。

**本 lane 的编译、测试、check、clippy、fmt、截图与门禁脚本全部 NOT RUN**：
只编辑了源码、测试、`AGENTS.md` 与本文档，所有验证由主控统一运行。运行事实全部
NOT VERIFIED。

## 范围

- `DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM` 与 `DRAWVIEW STANDARD` 的模型来源扫描
  在既有 `entity.space == SpaceId::Model && copyable(&entity.geometry)` 之上接入
  `is_model_source_layer(&candidate, entity.layer)`：`VIEW_*`、`SECTION_*`、
  `DETAIL_*`、`DETAILMARK_*`、`CUTMARK_*`（ASCII 大小写不敏感前缀）图层上的
  Model 空间实体不再作为投影来源，先前 `DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW`
  写入图纸的副本不会被再次投影进新视图。
- 复用 r176 的 `crate::app_drawing_detail_curves::is_model_source_layer`
  （内部调用 `is_view_copy_layer`；未知图层 id 视为普通用户层），未改
  `app_drawing_detail*.rs`，未新增 `enum`/`namespace`/参数属性。
- 两个方向流（单视图的 `VIEW_TOP` + `VIEW_<dir>` 副本、STANDARD 的
  `VIEW_TOP`/`VIEW_FRONT`/`VIEW_RIGHT`）使用同一个过滤后的 `source` 集合。
- `drawing.view_exists`（已存在投影图层）、`drawing.view_empty`（无 copyable 几何）
  的拒绝码、文案、写入时机与零写入语义不变；`drawing.view_created` 消息不变。
- 无 schema / `.ymodel` minor / 命令 ID / i18n / 前端 / 插件 / 新诊断码变化；
  持久化实体格式不变（仅投影来源集合缩小）。

## 接入点

- `crates/cad-app/src/app_drawing_view.rs`
  - 导入 `crate::app_drawing_detail_curves::is_model_source_layer`。
  - `execute` 的单方向流程（`VIEW_TOP` + `VIEW_<direction>`）与
    `draw_standard_views`（`VIEW_TOP`/`VIEW_FRONT`/`VIEW_RIGHT`）两处
    `candidate.entities().filter(...)` 均改为：
    `entity.space == SpaceId::Model && is_model_source_layer(&candidate, entity.layer) && copyable(&entity.geometry)`。
    调用处作用域内的克隆体变量名是 `candidate`（`drawing` 的克隆，新图层尚未写入，
    因此与传 `&drawing` 的判定一致）。
  - 模块文档补充“仅顶层模型几何，排除应用自有的图纸复制图层前缀”，并保留
    `SECTION_*`/`CUTMARK_*`/`DETAIL_*`/`DETAILMARK_*`/`VIEW_*` 前缀说明。
- `AGENTS.md` `DRAWVIEW ...` 句补“仅顶层模型几何，排除
  `VIEW_`/`SECTION_`/`DETAIL_`/`DETAILMARK_`/`CUTMARK_` 等图纸复制图层”，与
  `DETAILVIEW` 句措辞一致。

## 测试新增（全部 NOT RUN）

新增 `crates/cad-app/src/tests/drawing/view_source_filter.rs`（551 行，
`crates/cad-app/src/tests/drawing/mod.rs` 注册 `mod view_source_filter;`）。
夹具复用 `view_curves_helpers`（`sheet_app`/`make_sheet`/`run`/`drawview`/
`layer_entities`/`line_geometry`/`circle_geometry`/`entity`），并复刻
`detail_source_filter.rs` 的 `box_body`、`model_line`、`model_circle`、
`detail_circle` 与 `box_body` 断面数据。

1. `drawview_after_sectionview_matches_the_control_without_section_copies`
   - 文档：layer 0 上模型 LINE `(-10,0)-(10,0)`、CIRCLE `(0,0) r=5`、`box_body(10)`。
   - 对照：`MAKEDRAWING` → `NEWSHEET` → `DRAWVIEW FRONT`；记录 `VIEW_TOP`
     （2 行）与 `VIEW_FRONT`（2 行）的 `(type_key, draw_order, geometry)` 排序行。
   - 实验：`MAKEDRAWING` → `SECTIONVIEW`（`[0,30]→[100,30]`，写 `SECTION_*` 轮廓/
     剖面线 ≥8 行模型空间实体与 `CUTMARK_*` 5 行模型空间实体）→ `NEWSHEET` →
     `DRAWVIEW FRONT`。断言 `VIEW_TOP`/`VIEW_FRONT` 行与对照逐行相等（含
     `type_key`+`draw_order`+`geometry`）且各 2 行：无 `SECTION_` 轮廓/剖面线、
     无 `CUTMARK_` 剖切线/箭头。
   - 说明：`SECTIONVIEW` 已占用所在图纸的第二个 viewport（同图纸 `DRAWVIEW` 会按
     `drawing.view_limit` 拒绝），故后续 `DRAWVIEW` 在 `NEWSHEET` 的新图纸执行；
     过滤是文档级（按图层名），跨图纸的 `SECTION_`/`CUTMARK_` Model 副本同样是
     来源排除对象。
2. `drawview_after_detailview_matches_the_control_without_detail_copies`
   - 文档：模型 LINE `(-10,0)-(10,0)` + CIRCLE `(0,0) r=5`。
   - 对照：`MAKEDRAWING` → `NEWSHEET` → `DRAWVIEW FRONT` 行记录。
   - 实验：`MAKEDRAWING` → `DETAILVIEW` 圆形边界 `(0,0) r=8`（写 `DETAIL_*`
     ≥3 模型空间行：线段副本/精确圆/边界圆，及 `DETAILMARK_*` ≥1 模型边界行）→
     `NEWSHEET` → `DRAWVIEW FRONT`。断言 `VIEW_TOP`/`VIEW_FRONT` 与对照逐行相等且
     各 2 行：无 DETAIL 复制线、精确圆、边界圆、`DETAILMARK_` 边界。
3. `drawview_still_refuses_when_projected_view_layers_already_exist`
   - `MAKEDRAWING` → `DRAWVIEW FRONT`（sheet1 已有 `VIEW_TOP`/`VIEW_FRONT`）→
     `NEWSHEET` → 再 `DRAWVIEW FRONT`：拒绝码仍含 `drawing.view_exists`，消息仍含
     `this document already has a projected-view layer`；revision、实体数、图层数、
     sheet2 viewport 数（=1）不变。
4. `drawview_projects_user_layers_and_excludes_case_variant_copy_layers`
   - 9 个图层各一条 x 区间不同的模型 LINE：`0`、`SKETCH`、`DATUM_REF`、
     `view_custom`、`section_x`、`detail_x`、`detailmark_x`、`cutmark_x`、
     `ViEw_Custom`。
   - `DRAWVIEW FRONT` 后 `VIEW_TOP`/`VIEW_FRONT` 均只有 3 条（x 区间 `0..1`、
     `10..11`、`20..21`），低位小写/混合大小写复制前缀图层全部被排除；
     `SKETCH`/`DATUM_REF` 等普通/参考图层正常投影；`VIEW_TOP` 与 `VIEW_FRONT`
     行集合相等（两端共用同一过滤源集合）。
5. `drawview_with_only_a_body_and_section_copies_refuses_as_empty_without_writing`
   - 文档只有 `box_body(10)`（无可复制模型实体）；`MAKEDRAWING` →
     `SECTIONVIEW`（写 `SECTION_*` ≥8、`CUTMARK_*` 5 模型空间行）→ `NEWSHEET`。
   - `DRAWVIEW FRONT` 现按 `drawing.view_empty` 拒绝（旧行为会把 `SECTION_*` 线条
     投影并通过视图），且零写入：revision、实体数、图层数不变，无 `VIEW_*` 图层
     生成，sheet1 仍 2 个 viewport（模型+剖视），sheet2 仍 1 个 viewport。
6. 既有 `DRAWVIEW` 测试核对（只读 grep，不改测试）：
   - `crates/cad-app/src/tests/drawing/*` 与 `crates/cad-app/tests/drawing_*` 中
     没有“先 `SECTIONVIEW`/`DETAILVIEW` 再 `DRAWVIEW`”且断言行数/投影行数依赖旧
     行为的用例；`view_curves.rs`、`sheet_view_region.rs`、`sheet_format_partial.rs`、
     `drawing_projected_view.rs` 均为纯模型源或 `DRAWVIEW` 在 section/detail 之前；
     `detail.rs`/`detail_rect.rs`/`detail_ellipse.rs`/`detail_poly.rs` 及
     `drawing_detail_view.rs` 均为先 `DRAWVIEW` 后 `DETAILVIEW`（r176 已过滤
     `VIEW_*`），不受本轮改动影响。`detail_source_filter.rs` 同前。
   - 故无需同步旧测试；`detail_ellipse.rs` 的侧视用例（`DRAWVIEW` 在前）模型不含
     复制图层，结果不变。
7. 保存/重开集成测试（可选）：未新增。源过滤只发生在 `DRAWVIEW` 写入时的源集合
   选择，写入后的 `VIEW_*` 副本持久化格式不变；既有
   `crates/cad-app/tests/drawing_projected_view.rs` 继续覆盖 `DRAWVIEW` 保存/重开。
   未加“先 section 后 drawview 保存重开”新断言，记为可选未做项。

## 主控验证命令（本 lane 全部 NOT RUN，由主控执行）

```text
cargo test -p cad-app --lib view --locked
cargo test -p cad-app --lib detail --locked
cargo test -p cad-app --lib drawing --locked
cargo test -p cad-app --test drawing_projected_view --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 证据边界

- 本轮“新增行/拒绝行为”以 Rust 合成夹具测试表达；未经主控运行前全部 NOT VERIFIED。
- 过滤仅按图层名前缀（`VIEW_`/`SECTION_`/`DETAIL_`/`DETAILMARK_`/`CUTMARK_`，
  ASCII 大小写不敏感），与 r176 `DETAILVIEW` 源过滤的边界一致：用户若把普通
  模型实体放在这些前缀的自定义图层上，也会被当作图纸复制图层排除；未知图层 id
  仍按普通层处理。
- 跨图纸行为：`NEWSHEET` 后每张图纸的 viewport 通过 layer override 隐藏其他图纸的
  复制图层，但模型空间实体是文档级的；本轮过滤使其不再进入新 `DRAWVIEW` 源集合，
  不改变图层归属、可见性或 viewport override 语义。
- 未运行全量测试、wasm/web 构建、其它平台交叉编译或真实界面探针；无 UI/像素/GPU
  结论。
