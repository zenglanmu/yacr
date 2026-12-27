# 验证记录：机械设计域第 174 轮 — `DETAILVIEW` 完全位于边界内的 CIRCLE/ARC 复制为精确曲线（lane `detailexactcurves`）

分支：`solidworks/r174-detailexactcurves`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r174-detailexactcurves`，基于 main `b1012a538`，
含第 173 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了文件，所有验证由主控统一运行。
运行事实全部 **NOT VERIFIED**。无 schema/minor、无新命令 ID、无新诊断码（沿用
`drawing.detail_created` / `drawing.detail_approx` / `drawing.detail_empty`）、无插件/依赖改动。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_detail_curves.rs`（197 → 314 行） | `Copies` 新增 `exact: Vec<SemanticGeometry>`；`add` 对 CIRCLE/ARC 先做保守整圆判定 `circle_fully_inside`，命中则 `exact.push(geometry.clone())` 并返回（不采样、不增 `curves`）；否则维持原 64 弦 / 弧采样裁剪；`is_empty` 计入 `exact`；新增 `exact_entity(id, layer, geometry) -> Option<DbEntity>`（保留原几何，仅换 id、`DETAIL_<id>` 图层、`SpaceId::Model`、draw_order 由调用方统一编号；type_key 映射 `AcDbCircle`/`AcDbArc`） |
| `crates/cad-app/src/app_drawing_detail.rs`（973 → 983 行） | 顶部模块注释同步；`detail_view` 在 points 之后、边界几何之前追加 `copies.exact` 的精确副本实体（逐实体顺序、各占一个副本位与 `8000 + index` draw_order）；其余逻辑（`detail_empty`、`detail_created` 的 `detail_rows`、`drawing.detail_approx` 计数、边界/标记/标签/viewport/undo）不变 |
| `crates/cad-app/src/app_drawing_detail_poly.rs` | `point_strictly_inside` 可见性由私有改为 `pub(crate)` 供保守整圆判定复用（逻辑不变） |
| `crates/cad-app/src/tests/drawing/detail_exact_curves.rs`（新增，765 行）+ `drawing/mod.rs` 注册 | 9 个 `#[test]`：① 圆边界内 CIRCLE 精确（center/normal/radius/type_key/space/layer/draw_order，无 approx）；② 圆边界内 ARC 精确（center/normal/radius/start/sweep/type_key）；③ 穿圆边界的 CIRCLE 仍线段 + `detail_approx`；④ 全在外 → `drawing.detail_empty` 零写入；⑤ Rect 内圆精确 / 穿边近似；⑥ 椭圆（0° 与 45° 旋转）内圆精确、穿椭圆近似；⑦ Poly 完全包含精确、顶点触/穿边界近似；⑧ 仅一个精确圆 → 非空、`DETAIL A` 标签/第二 viewport/layer override 正常；⑨ 混合（线 + 精确圆 + 精确弧 + 近似弧 + 点）顺序/行数/诊断只计近似 1 条 |
| `crates/cad-app/src/tests/drawing/detail_curves.rs`（663 → 687 行） | 旧→新：r=5 完全在内圆从 64 弦线段改为精确 CIRCLE（无弦线）；线段 106→**42**（38 部分圆 + 3 弧 + 1 线）；`circles` 从仅边界 `(0,0,8)` 改为 `[(0,0,5),(0,0,8)]`；点 draw_order 8106/8107→8042/8043，边界 8108→8045，标签 8109→8046；detail rows 110→**47**，objects 112→**49**；`detail_approx` 计数 3→**2**（部分圆 + 弧）；R2/部分圆/弧/点/注销断言保持 |
| `crates/cad-app/src/tests/drawing/detail_ellipse.rs`（654 → 685 行） | 旧→新：夹具圆 (50,30) r=8 完全在 30×20 椭圆内 → 精确 CIRCLE；线段 71→**7**，detail 层行数 73→**10**，边界 ELLIPSE draw_order 8072→8009，标签 8073→8010，objects 76→**12**，诊断 2→**1**（无 `detail_approx`），undo 行数同步；删除“无 CIRCLE 几何”断言，改为精确 CIRCLE 字段断言 |
| `crates/cad-app/tests/drawing_detail_view.rs`（532 → 646 行） | 夹具新增完全在 r=15 边界内的 ARC（center (50,30) r=5, start 0, sweep π/2）；旧→新：线段 65→**1**（仅裁剪 y=30 线），圆/弧不再 64 弦；保存重开断言精确 CIRCLE（center/normal/radius=10/type_key/space/layer）与精确 ARC（center/normal/radius/start/sweep/type_key）以及边界 CIRCLE 均保持（覆盖主控要求的保存/重开项） |
| `docs/validation-mechanical-ui-r174-detailexactcurves.md`（新增） | 本记录 |

未改 schema/minor/命令 ID/i18n/前端/插件；`detail.rs` 行数 **983**（≤1000）。

## 2. 保守“完全内部”判定规则（`circle_fully_inside`，全部整圆判定）

前置：沿用既有跳过条件——CIRCLE/ARC 的中心 `x/y`、半径必须有限且 `>
0`；ARC 还要求 `start`/`sweep` 有限且 `|sweep| > 1e-9`；否则整条跳过（原行为，既不复制也不计 `curves`）。判定函数本身对非有限中心/半径、非正半径也返回 `false`。

CIRCLE 与 ARC 都使用**整圆**条件（保守）：若整圆不完全在边界内但弧本身在边界内，ARC 仍走采样裁剪近似（不复制为精确 ARC）。

| 边界 | 判定（余量 `M = 1e-6`） | 保守性说明 |
|---|---|---|
| `Circle { center: bc, radius: R }` | `hypot(c - bc) + r <= R - M`（`R` 非有限则 false） | 解析整圆内切判定；相切或在余量内 → 近似 |
| `Rect { min, max }` | `cx - r >= min.x + M && cx + r <= max.x - M && cy - r >= min.y + M && cy + r <= max.y - M` | 整圆 AABB 落入矩形内缩 M |
| `Ellipse { center, rx, ry, angle }` | 在实体整圆上采样 128 点（`2π k/128`），逆旋转/缩放 `u=(dx cos+dy sin)/rx`、`v=(-dx sin+dy cos)/ry`，要求全部 `u²+v² <= 1 - M`；椭圆参数非有限/非正则 false | 旋转椭圆正确（与 `clip_to_ellipse` 同一逆变换）；整圆 128 点采样 + 余量 M |
| `Poly { vertices }` | 在实体整圆上采样 128 点，要求全部 `point_strictly_inside`（严格内部，边界上不算） | 触边/穿边/顶点触边 → false → 近似；凹多边形自然成立（严格内） |

超出边界的实体（完全在外）仍走原采样路径，产生 0 个线段 → 不复制、不计 `curves`；`Copies::is_empty` 仍为真 → 若边界内无其它几何则 `drawing.detail_empty`（原行为）。

## 3. 精确副本语义

- 命中精确时 `SemanticGeometry::Circle`/`Arc` **原样克隆**（center 含 z、normal、radius、start、sweep 全保留），仅：
  - 新 `EntityId`（`candidate.allocate_entity_id()`）；
  - `layer = DETAIL_<id>` 图层；
  - `space = SpaceId::Model`（与既有线段/POINT 副本规则一致）；
  - `object.type_key = "AcDbCircle"` / `"AcDbArc"`，`revision = Revision(0)`，`source_handle = None`；
  - `draw_order` 由 `detail_view` 统一按实体顺序赋 `8000 + index`（精确副本排在全部线段副本与 POINT 副本之后、边界几何与 `DETAIL A` 标签之前；逐实体处理时 `exact` 保持原模型实体迭代顺序）。
- 精确副本计入 `detail_rows`、`is_empty`、`objects`、undo/patch 与保存重开（普通 DbEntity 写入），不产生 `drawing.detail_approx`。
- `drawing.detail_approx` 仅在 `copies.curves > 0`（至少一条扫描曲线贡献了线段副本）时追加，文案不变：`DETAILVIEW: copied N CIRCLE/ARC curve(s) as clipped line-segment approximations`，N 只计近似曲线（精确副本不计）。
- `detail_created` 诊断的 `(rows)` 取 `detail_rows = entities.len()`（含精确副本），边界/标记/标签/viewport/undo/`detail_empty` 文案均不变；仅一个完全在边界内的精确圆时 `is_empty()` 因 `exact` 非空而为 false，正常生成 detail（`DETAIL A` 标签、第二 viewport、layer override）。

## 4. 主控验证命令（本 lane 未运行）

```text
cargo test -p cad-app --lib detail --locked
cargo test -p cad-app --test drawing_detail_view --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 5. 风险点

- **采样保守性的理论边界**：Ellipse/Poly 用 128 点整圆采样 + `1e-6` 余量判定包含；极端贴近边界（偏差小于采样步长对应量级）的圆存在极小概率被误判为整圆在内（Poly 另有 `point_on_segment` 1e-9 级容差）。按 lane 规格采用该保守规则；如主控要求严格解析判定可后续替换。
- **ARC 整圆保守**：弧在边界内但整圆不在边界内时仍按 64 弦近似（不出精确 ARC）；这是刻意的保守取舍。
- **既有测试计数变化**：`detail_curves.rs`、`detail_ellipse.rs`、`drawing_detail_view.rs` 的行数/诊断/顺序断言已按新事实更新；`detail_ellipse_rotated.rs`、`detail_poly.rs`、`detail_rect.rs`、`detail.rs` 夹具无完全在内 CIRCLE/ARC，未改动。若其它未列文件隐藏依赖旧 64 弦计数，需要主控跑测试后按同模式同步。
- 未运行编译/测试，Rust 语法、rustfmt 与 clippy 仍需主控确认（新测试文件与 `detail_curves.rs` 的部分 tuple assert 可能被 rustfmt 重排）；本 lane 只保证逻辑与断言意图。
- 精确 CIRCLE/ARC 副本保留原实体中心 `z`（不压平），而边界/线段/POINT 副本仍为 `z = 0`；与原实体同字段要求一致，但若下游假定 detail 图层全为 `z = 0` 需注意。
