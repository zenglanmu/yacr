# 验证记录：机械设计域第 199 轮 — `DRAWVIEW` 投影实体体（`Body3d`）精确 B-rep 边（lane `drawviewbodyedges`）

分支：`solidworks/r199-drawviewbodyedges`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r199-drawviewbodyedges`，基于 main `9551ea7d8`，
含第 198 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件，所有验证由主控统一运行。
运行事实全部 **NOT VERIFIED**。

无 schema/minor、无新命令 ID、无插件/依赖，无 i18n/前端变化。无新诊断码（沿用
`drawing.view_created`/`drawing.view_empty`，文案未改）。新 Rust 诊断英文。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_view_body.rs`（新增 421 行） | `copyable`（由 `app_drawing_view.rs` 移入）、`expand_source`、`view_source_entities`、`body_source_edges`、`EdgeKey` 去重键、`convert_edge`（BrepCurve→SemanticGeometry + key）、`edge_entity`（临时 `AcDbLine`/`AcDbCircle`/`AcDbArc` 模型行）、`placement_reflects`、`plane_angle` 等私有 helper；模块文档写明不变量/公式/容差 |
| `crates/cad-app/src/app_drawing_view.rs`（926 → 895 行） | 模块文档补 `Body3d` 说明；导入 `view_source_entities`（删 `is_model_source_layer` 导入与本地 `copyable`）；`draw_view`（原 447-455）与 `draw_standard_views`（原 714-722）两处源收集改为 `let source: Vec<DbEntity> = view_source_entities(&candidate);`；副本创建/`project_geometry`/`copy_type_key`/`bounds_of`/诊断/事务/撤销未改 |
| `crates/cad-app/src/lib.rs` | 注册 `mod app_drawing_view_body;` |
| `crates/cad-app/src/tests/drawing/view_body_edges.rs`（新增） | 盒体 B-rep：去重 12 条、FRONT（TOP 8/FRONT 8）、STANDARD（三视图各 8 + 3 viewport）、`Unavailable`/全 `Unsupported` 体拒绝为空、实体体+SECTION 副本跨图纸过滤（对照控制组） |
| `crates/cad-app/src/tests/drawing/view_body_curves.rs`（新增） | 手工 B-rep：Circle/Arc 边（含 `Unsupported` 混入跳过）、TOP 精确保留 Circle/Arc + FRONT 侧视成线；placement（平移/缩放/旋转）应用到线/圆/弧；反射 placement 下弧法向取反 |
| `crates/cad-app/src/tests/drawing/view_body_edges_helpers.rs`（新增） | 共享夹具：40×30×20 六面盒 B-rep（24 条 loop 边、12 条几何边、每边被两面反向共享）、单面任意边 B-rep、精确/`Unavailable` 体实体、断言辅助 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 注册 `mod view_body_edges; mod view_body_edges_helpers; mod view_body_curves;` |
| `crates/cad-app/src/tests/drawing/view_source_filter.rs`（556 → 560 行） | 夹具 `box_body` 是 `BodyExact::Unavailable`（display-only），新事实下仍不贡献边：更新注释（“不是可复制源”→“无精确 B-rep 边”），旧测试名改为 `drawview_with_only_a_display_body_and_section_copies_refuses_as_empty_without_writing`（断言未放宽） |
| `crates/cad-app/src/command_id/ids.rs`（998 行，未增行） | `DrawView` 注释补“exact body B-rep edges included” |
| `AGENTS.md` | `DRAWVIEW` 句补源 `Body3d` 精确 B-rep 去重边投影说明（placement、去重规则、Unavailable 不回退、Unsupported 跳过、无 HLR、静态） |
| `docs/validation-mechanical-ui-r199-drawviewbodyedges.md`（新增） | 本记录 |

所有改动文件 ≤1000 行（`app_drawing_view.rs` 895 行、`app_drawing_view_body.rs` 421 行、最大测试文件 429 行）。
无 `enum`/`namespace`/参数属性（Rust 侧仅内部 `EdgeKey` 枚举作为去重键，非对外 TS 类型）；无 `part<数字>`
命名；新 Rust 诊断英文。

## 2. B-rep 边 → SemanticGeometry 转换（公式与先例）

`convert_edge(curve: &BrepCurve, placement: &BrepPlacement)`，世界坐标为
`world = placement.scale · (p · matrix) + translation`（ACIS 行向量约定，与 `BrepPlacement::apply`
及 `app_hole/face_*` 先例一致）：

- **Line**：`start/end = placement.apply(..)`；`|end−start| ≤ 1e-9` 跳过（复用 `project_geometry` 的
  zero-length LINE 规则量级）；输出 `SemanticGeometry::Line`。
- **Circle**：`center = placement.apply(center)`，`radius_world = radius * placement.scale`
  （同 `app_hole/face_area.rs` 的 `mapped = radius * placement.scale` 先例；非有限或 `≤ 1e-12` 跳过），
  `normal = placement.apply_direction(normal)`（归一化，长度 `< 1e-12` 跳过）；输出
  `SemanticGeometry::Circle { center, normal, radius: radius_world }`。`u_dir` 不进入
  `SemanticGeometry::Circle`（域模型无该字段，圆点集与参数起点无关）。
- **Arc**：`center/start/end = placement.apply(..)`，半径/法向同上；`SemanticGeometry::Arc` 的
  `normal` 取世界法向，`(u, v, _) = cad_geometry::arbitrary_axis(normal)`，`start`（弧度）=
  `atan2((start_w−c)·v, (start_w−c)·u)`，`sweep` = 从映射后的 start 到 end 绕该 `normal` 逆时针扫角
  `delta = end_angle − start_angle`；`delta == 0` 跳过；`delta < 0` 时 `+ 2π`（`(0, 2π)`）；
  `sweep ≤ 1e-12` 跳过。这与 `app_hole/face_region.rs::arc_angles` 的“端点角 + 逆时针正扫角”规则
  一致，但改用 `SemanticGeometry` 的 `arbitrary_axis` 参数框架（`p(t)=c+r(u cos t + v sin t)`，
  与 `cad_db::transform_geometry`/tessellator/`app_drawing_view_curves` 相同）。源 `u_dir` 只定义
  B-rep 参数零方向，权威端点是 `start`/`end` 点坐标，故世界 `start` 由端点世界坐标反解，不直接搬运
  `u_dir` 夹角。
- **反射 placement**（线性部分 `det < 0`）：反射把绕 `n` 的逆时针映射成绕 `L(n)` 的顺时针；为使
  `SemanticGeometry::Arc` 的**正** `sweep` 约定仍沿同一弧点集从 `start_w` 走到 `end_w`，世界 `normal`
  取反（`placement_reflects = det(matrix) * scale < 0`）。`Circle` 无朝向，不翻转。反射下 `sweep`
  仍由端点在新法向的 `arbitrary_axis` 框架里的逆时针角差求出；测试 6 验证端点与点集。
- **Unsupported**：跳过，不采样、不回退。
- **Unavailable**：`body_source_edges` 直接返回空 `Vec`，**不**读取 `display.mesh` 或
  `display.edges`。

没有现成的 `BrepCurve → SemanticGeometry` 公开 helper（grep 确认 `cad-app`/`cad-domain`/`cad-kernel-adapter`
仅有 `BrepCurve` 的 2D 面内积分/采样用法），因此在 `app_drawing_view_body.rs` 内实现，公式与既有
Arc 约定对齐（见上）。

### 2.1 去重键（世界空间，绝对容差 `1e-6`，保序保留首次出现）

`EdgeKey` 保存未量化的世界坐标，`same()` 按容差比较点集：

- `Line`：无序端点（`a≈a' && b≈b'` 或 `a≈b' && b≈a'`）；
- `Circle`：中心、半径、轴（`normal ≈ ±axis'`，同一圆法向相反视为同一）；
- `Arc`：中心、半径、弧中点、无序端点。弧中点 =
  `center + radius·(u cos(start+sweep/2) + v sin(start+sweep/2))`（在最终 `arbitrary_axis(normal)`
  框架里算），所以同弧反向遍历（端点互换+法向反）中点相同→合并；同圆同端点的大弧/补弧中点不同→保留。
- 跨种类不相等；重复边只在 `body_source_edges` 内去重（共享面边只投影一次）；投影后重合的*不同* B-rep
  边（如盒体顶/底边在 TOP 上重叠、圆柱两圆在 TOP 上重合）**不去重**，按边数各生成一份副本。
- 顺序：`shell → face → loop → edge`，去重后保持首次出现顺序。

### 2.2 临时源行

每条边生成 `DbEntity { object: DbObject { id: ObjectId(0), type_key: "AcDbLine"|"AcDbCircle"|"AcDbArc",
revision: Revision(0), source_handle: None }, id: EntityId(0), layer: body_entity.layer,
space: SpaceId::Model, geometry, draw_order: body_entity.draw_order }`；随后走既有
`project_geometry`/`copy_type_key`（同 kind 保留源 key：`AcDbLine→AcDbLine`、`AcDbCircle→AcDbCircle`、
`AcDbArc→AcDbArc`；投影跨类如侧视 `AcDbCircle/AcDbArc→AcDbLine` 由 `copy_type_key` 给出
`AcDbLine`），`bounds_of` 对 Line/Circle/Arc 已支持。

## 3. 插入点

- `app_drawing_view.rs::draw_view`（方向形式）：`let source: Vec<DbEntity> = view_source_entities(&candidate);`
- `app_drawing_view.rs::draw_standard_views`（STANDARD）：同一行。
- `view_source_entities` 过滤条件与原代码一致：`entity.space == SpaceId::Model` 且
  `is_model_source_layer(&drawing, entity.layer)`（排除 `VIEW_`/`SECTION_`/`DETAIL_`/`DETAILMARK_`/
  `CUTMARK_` 前缀，ASCII 大小写不敏感）；过滤在展开前进行，因此复制图层上的整个 `Body3d` 被排除。
- `copyable` 语义迁入 `app_drawing_view_body.rs`，未改匹配列表；`Body3d` 经 `expand_source` 单独展开，
  不在 `copyable` 内（`copyable` 仅决定非体曲线）。

## 4. 测试夹具与断言

夹具**全部手工构造 `BrepData`**（`cad-app` 库测试不链接 solidcore，`EXTRUDE` 的真实 modeler 路径在本
crate 的测试中不可用；沿用 `section.rs`/`view_source_filter.rs` 的手工 `Body3d` 先例）。体都带
40×30×20 盒显示网格顶点，使 `MAKEDRAWING` 的 `model_bounds`（含 `Body3d.display.mesh.vertices`）非空。
盒 B-rep 为 6 个平面四边形面、24 条 `BrepCurve::Line` loop 边，每条几何边被相邻两面以相反端点顺序
共享（12 条唯一边）。

1. `body_source_edges_deduplicates_shared_box_edges_into_twelve_lines`
   （`view_body_edges.rs`）：直接调 `body_source_edges`，断言 12 条、12 个预期 3D 线段均存在（无序端点
   容差比较）、全部 `AcDbLine`、`layer=0`、`space=Model`、`draw_order=10`。
2. `drawview_projects_exact_box_brep_edges_into_top_and_front_views`
   （`view_body_edges.rs`）：盒体-only → `MAKEDRAWING`+`DRAWVIEW FRONT` 成功；`objects.len()==16`
   （8+8）；诊断唯一 `drawing.view_created` 且 message 含 `VIEW_TOP/VIEW_FRONT (16 copied rows)`；
   viewports==2；`VIEW_TOP` 8 条 `AcDbLine`、无序线段多重集 = 4 条 xy 边各两份（z 向 4 条投影成点被
   `project_geometry` 跳过）；`VIEW_FRONT` 8 条 = 4 条 x 边（z=0/20 各两份）+ 4 条 z 边（x=0/40
   各两份）；`draw_order=10`。
3. `drawview_standard_projects_exact_box_brep_edges_into_three_views`
   （`view_body_edges.rs`）：`DRAWVIEW STANDARD` → `objects.len()==24`、诊断唯一
   `drawing.view_created`、viewports==3、`VIEW_TOP/VIEW_FRONT/VIEW_RIGHT` 各 8 条 `AcDbLine` 且各自
   无序线段多重集精确（RIGHT：y 边→((0,0),(30,0))×2 与 ((0,20),(30,20))×2，z 边→
   ((0,0),(0,20))×2 与 ((30,0),(30,20))×2）。
4. `drawview_projects_exact_body_circles_and_arcs_and_skips_unsupported_edges`
   （`view_body_curves.rs`）：单面 B-rep 含 Circle(z=20,+z) / Circle(z=0,-z) / 半圆 Arc（半径 5，+x→−x，
   绕 +z 上半，sweep π）/ `Unsupported{INTVCURVE}`。`body_source_edges` 出 3 条（type key
   `AcDbCircle/AcDbCircle/AcDbArc`，radii=5，Arc start 0/sweep π）；`DRAWVIEW FRONT` 后 TOP 3 条
   （2 Circle 均 center(10,20,0) 半径 5、Arc center(40,20,0) start 0/sweep π），FRONT 3 条
   `AcDbLine`（圆 1 侧视 ((5,20),(15,20))、圆 2 ((5,0),(15,0))、半圆弧 ((35,0),(45,0))）。
5. `drawview_applies_the_brep_placement_to_lines_circles_and_arcs`
   （`view_body_curves.rs`）：placement = 绕 z +90° 的行向量矩阵 `[[0,1,0],[-1,0,0],[0,0,1]]`、
   translation (10,0,0)、scale 2；Line(0,0,0)→(1,0,0) 世界 (10,0,0)→(10,2,0)；Circle 中心
   (10,0,0) 半径 2；Arc 世界 center (10,0,0) 半径 2、start π/2、sweep π/2（用 `curve_point` 校验
   端点 (10,2,0)→(8,0,0)）。`DRAWVIEW FRONT`：`objects.len()==5`（TOP 3 + FRONT 2，放置后的线在
   FRONT 沿纸面 x 退化被跳过），TOP 3 条 `AcDbLine/AcDbCircle/AcDbArc` 几何精确，FRONT 2 条
   `AcDbLine`：圆 ((8,0),(12,0))、弧 ((8,0),(10,0))。
6. `body_source_edges_negates_the_arc_normal_under_a_reflected_placement`
   （`view_body_curves.rs`）：placement = diag(-1,1,1)（x→−x，det<0）；四分之一弧 +x→+y 绕 +z →
   世界弧点集 (-1,0,0)→(0,1,0)，`body_source_edges` 输出 Arc center 0 半径 1、normal (0,0,-1)、
   start 0、sweep π/2，`curve_point(start)`=(−1,0,0)、`curve_point(start+sweep)`=(0,1,0)。
7. `drawview_refuses_unavailable_and_all_unsupported_exact_bodies_as_empty`
   （`view_body_edges.rs`）：
   - `Unavailable` 体（kind Unknown，带非空 display.edges 折线 + display mesh）→
     `body_source_edges` 空；`DRAWVIEW FRONT` 仍 `drawing.view_empty`，无新实体/图层、仍 1 viewport；
   - exact B-rep 仅含 `Unsupported` 边 → `body_source_edges` 空；`DRAWVIEW FRONT` 仍
     `drawing.view_empty`，无新实体、无 `VIEW_` 层、仍 1 viewport。
8. `drawview_projects_an_exact_body_on_another_sheet_while_section_copies_stay_filtered`
   （`view_body_edges.rs`）：
   - 控制组：仅精确盒体 → sheet 1 `MAKEDRAWING` → `DRAWVIEW FRONT`，`view_rows(VIEW_TOP/VIEW_FRONT)`
     各 8 行；
   - 实验组：同精确盒体 → `SECTIONVIEW 0 10 40 10`（生成 SECTION_/CUTMARK_ 模型空间行：≥8 条
     SECTION_ 行、≥5 条 CUTMARK_ 行）→ `NEWSHEET` → `DRAWVIEW FRONT` 成功；`VIEW_TOP/VIEW_FRONT`
     的 `view_rows` 与控制组逐字相等（无 SECTION_/CUTMARK_ 行混入，仍 8 行）；
   - 对照：仅 display-only（`Unavailable`）体 + SECTION 副本 → `NEWSHEET` + `DRAWVIEW FRONT` 仍
     `drawing.view_empty`，revision/实体数不变、无 `VIEW_` 层。

未加保存/重开测试（副本是普通 `DbEntity`，`drawing_projected_view` 既有持久化用例已覆盖同类副本）。

## 5. 旧测试同步

- `view_source_filter.rs`：夹具 `box_body` 使用 `BodyExact::Unavailable`，新实现返回空边集，
  因此 `line_circle_body_doc`/`drawview_after_sectionview_matches_the_control_without_section_copies`
  的行数断言（2 行）与 `drawview_still_refuses_when_projected_view_layers_already_exist` 等全部
  保持通过；仅改注释与将最后一个测试重命名为
  `drawview_with_only_a_display_body_and_section_copies_refuses_as_empty_without_writing`（断言逐字
  未放宽，涵盖“仅 display-only 体 + SECTION 副本仍 empty”）。
- 其它含 `Body3d` 的图纸测试（`detail_source_filter.rs`、`section.rs`、`sheet_view_region.rs`）的
  夹具均为 `BodyExact::Unavailable`，不受投影新增边影响；`view_curves.rs`（纯线/圆/弧/椭圆/样条）、
  `view_ellipse_source.rs`、`view_spline_source.rs`、`drawing_projected_view.rs` 无 `Body3d` 源，
  行为不变。
- 诊断文案未改（`view_created`/`view_empty` 模板逐字不变）；现有测试整句断言仍成立；新增测试只断言
  `view_created` 的 message 含 `VIEW_TOP/VIEW_FRONT (16 copied rows)`。

## 6. 主控验证命令（未运行，NOT RUN）

```bash
cargo test -p cad-app --lib view_body_edges --locked
cargo test -p cad-app --lib view_body_curves --locked
cargo test -p cad-app --lib view --locked
cargo test -p cad-app --lib view_source_filter --locked
cargo test -p cad-app --test drawing_projected_view --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 7. 风险点

- **无隐藏线消除（HLR）**：所有精确边（含被遮挡边）逐条投影；后侧/遮挡边也会进入 `VIEW_*` 图层。
  与既有 `DRAWVIEW` 静态副本模型一致，文档已写明。
- **`Unsupported` 边跳过**：不采样、不近似，可能导致视图缺少部分轮廓；若体全部边为 `Unsupported`，
  视图按 `drawing.view_empty` 拒绝（与无源一致）。不新增诊断码。
- **`Unavailable` 体不回退 display edges**：只有 display mesh/edges 的体会得到 `drawing.view_empty`；
  这是显式边界，不是失败转空成功。`model_bounds` 仍使用 display mesh，若 exact 体 display mesh 为空，
  命令会在 `drawing.empty_model` 先拒绝（既有行为，未改）。
- **placement 假设**：按 `BrepPlacement` 的相似变换约定（正交矩阵×均匀 scale）缩放半径/长度；矩阵含
  剪切时圆/弧会失真但本实现仍按半径×scale 输出（与 `face_area.rs` 先例一致，未新增校验）。
  反射 placement 的弧法向取反已专用测试覆盖。
- **去重容差**：世界空间绝对 `1e-6`。相邻面共享边若坐标偏差大于该值会保留两条；同一几何边的
  Arc 大弧/小弧由“弧中点”区分（不会错误合并）；极端接近补弧（中点距离 < 1e-6）可能误合并。
- **投影重合不二次去重**：不同空间 B-rep 边投影到同一线段时保留多份（测试 2/4 已锁定），视图
  包围盒仍正确；`DRAWMODELITEMS` 等按可见模型 LINE 计数的下游命令在实体体视图上会看到这些重复边行
  （语义上都是源边）。
- **静态、无关联**：副本不随体或特征更新；`.ymodel` 持久化依赖既有 copies 机制，无 schema 变化。
- 未运行测试/构建；以上“通过”均需主控运行后确认。
