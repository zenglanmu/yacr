# 机械设计域 UI / 能力复刻第 238 轮 lane `viewrotate` 验证记录（2026-12-28）

本轮给 `DRAWVIEW` 增加可选 `ROTATE <deg>`：语法
`DRAWVIEW <DIRECTION> [SCALE <factor>] [ROTATE <deg>]`（`SCALE` 与 `ROTATE` 任意顺序、各至多一次）。

## 1. 变更摘要

| 域 | 文件 | 内容 |
|---|---|---|
| host | `crates/cad-app/src/app_drawing_view.rs` | `DrawingViewInput.rotate: Option<f64>`；非 STANDARD 有限度校验（`drawing.view_rotate`）；STANDARD+`ROTATE`（含 0）拒绝（`drawing.view_rotate: DRAWVIEW STANDARD does not take ROTATE; rotate one projected view instead`，零写入）；`Some(0.0)` 等同未给；`VIEW_<dir>` 副本经 `transform_geometry` 绕旋转前投影包围盒中心在纸面平面内旋转；旋转后用旋转后包围盒 `fit_transform_scaled` 右侧 viewport；诊断默认前缀逐字保留，有效非零旋转时追加 `; VIEW_<dir> rotated <deg> deg about its projected bounds centre` |
| 语法 | `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs` | `drawview_argument` 解析可选 `SCALE`/`ROTATE` 对（任意顺序、重复/未知/缺值 → `drawing.view_argument` 更新为含 `[ROTATE <deg>]`）；`ROTATE` 数值非数/非有限 → `drawing.view_rotate: the view rotation must be a finite number of degrees; got ...`（Debug 词法）；STANDARD+ROTATE 语法层接受、host 拒绝 |
| 前端 | `apps/desktop-ui/src/commands/argument-bom-grammar.ts` | `isDrawViewArgument` 同步接受 `SCALE`/`ROTATE` 对（任意顺序、各至多一次，ROTATE 任意有限、SCALE `(0,1000]`）；View Palette/ribbon/i18n 不变 |
| 测试 | `crates/cad-app/src/tests/drawing/view_rotate.rs`（新）、`crates/cad-app/src/tests/drawing/mod.rs`、`crates/cad-ui-core/.../command_normalization_covers_every_variant.rs`、`apps/desktop-ui/test/argument-bom.test.ts` | 新 ROTATE 几何/视口/消息/错误矩阵；既有 `DrawingViewInput` 字面量补 `rotate: None` |
| 文档 | `AGENTS.md`、本文件 | DRAWVIEW 句补 `[ROTATE <deg>]` 语义与错误码 |

无新命令 ID / schema / `.ymodel` minor / i18n 键 / 插件 / 依赖。新增错误码：`drawing.view_rotate`（另有既有 `drawing.view_argument` 文案更新）。几何旋转公式（纸面平面，绕旋转前投影包围盒中心 `(cx,cy)`，角度 `θ` 度）：
`x' = cosθ·(x−cx) − sinθ·(y−cy) + cx`，
`y' = sinθ·(x−cx) + cosθ·(y−cy) + cy`，`z' = z`（投影副本 `z=0`）；矩阵行为
`[cosθ, −sinθ, 0, cx − cosθ·cx + sinθ·cy]`、`[sinθ, cosθ, 0, cy − sinθ·cx − cosθ·cy]`、`[0, 0, 1, 0]`。

## 2. 建模规则

- 旋转对象仅为请求方向的投影副本（`VIEW_<dir>` 层，右侧第二个 viewport 的视图）；`VIEW_TOP` 与左侧 viewport 不变。
- 先按既有投影与 id 分配顺序（top/front 按源实体交替 `allocate_entity_id`）生成全部副本，再对 front 层副本应用旋转；id/layer/space/draw_order/type_key 不变。
- `project_geometry` 可产出的全部几何类型（LINE/POLYLINE/POINT/CIRCLE/ARC/ELLIPSE/SPLINE）均由 `cad_db::transform_geometry` 支持（刚体旋转是相似且保向变换，圆/弧/椭圆/样条精确旋转，无采样、无类型变化）。
- `bounds_of` 按既有定义；旋转后以旋转后 `front` 包围盒计算 `fit_transform_scaled`（右带 clip 不变，`SCALE` 仍只乘右侧 viewport 的 paper-per-model 缩放）。
- `ROTATE 0`（与 `-0`）与省略 `ROTATE` 在几何、视口矩阵、诊断消息上逐字相同；诊断仅在有效非零旋转时追加后缀。
- `DRAWVIEW STANDARD` + 任意 `ROTATE`（含 `ROTATE 0`）按 `drawing.view_rotate` 拒绝且零写入；直接构造 payload 的非有限 `ROTATE` 同样拒绝且零写入（语法层先挡文本形式）。

## 3. 主控验证命令（本 lane 未运行，全部 NOT RUN）

```bash
cargo test -p cad-ui-core --lib draw --locked
cargo test -p cad-app --lib view --locked
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-architecture.py
python3 scripts/check-tauri-capabilities.py
python3 scripts/check-fixture-manifest.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
python3 scripts/check-i18n.py
```

## 4. 证据边界（NOT RUN）

本 lane 按约束**只编辑文件、未运行**任何 cargo test/build/check、clippy、fmt、npm test/build/tsc、截图或门禁；以上验证均为 **NOT RUN**，需主控执行。所有断言基于源码阅读与手工公式推导，未经实际编译/测试结果确认。

## 主控验证修正（2026-12-28）

- 新测试 `view_right_rotate_30_turns_a_projected_edge_on_circle_line`：`top[0].geometry` 与 `DbEntity` 比较类型错误 → 改为匹配 `SemanticGeometry::Circle` 并断言 x/y 未旋转、z 被投影压平为 0、normal +Z、radius 5；`drawview_iso_rotate_45...` 的顶视圆 z=0 比较保留。`cargo fmt --all`。
- 主控验证：`cad-ui-core --lib draw` 82 passed；`cad-app --lib view` 601 passed；`cad-app --lib` 5403 / 3 ignored；`cad-ui-core --lib` 1612 / 1 ignored；10-crate clippy、fmt、`npm test` 6758、门禁（i18n 11095、file-size 7487、architecture 42）通过。
