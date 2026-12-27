# 机械设计域 UI / 能力复刻第 175 轮验收（2026-12-27）

本轮 1 条 lane（`drawviewcurves`，Rust 图纸：`DRAWVIEW` 精确投影圆形/圆弧为圆/弧、侧视线段、倾斜椭圆；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `9435436cd` | **DRAWVIEW 精确投影 CIRCLE/ARC**（lane `drawviewcurves`，9 文件）：新 `app_drawing_view_curves.rs`（313 行）：`project_geometry`（LINE/POLYLINE/POINT 沿用；CIRCLE/ARC 精确投影）、`copy_type_key`、2×2 SVD、弧区间极值、反射映射；`app_drawing_view.rs`（893 行）：`copyable` 加 Circle/Arc、`flatten` 加 Ellipse、`bounds_of` 加 Ellipse AABB、方向视图/STANDARD 两循环改用 `project_geometry`+`copy_type_key`；`lib.rs` 注册；规则（精确无采样，容差 1e-12）：`s2 ≤ 1e-12·s1` → LINE（圆直径；弧 `q(t)=a cos t+b sin t` 区间 min/max 含内部极值 `delta+kπ`、|sweep|≥TAU−1e-12 全范围；零长跳过）；`s1−s2 ≤ 1e-12·s1` → 圆/弧（`alpha=atan2(U.y,U.x)`；非镜像 `start+alpha, sweep`；镜像 `alpha−start, −sweep`）；倾斜 → Ellipse（`center=(c2,0)`、`normal=+Z`、`major_axis=w1·s1`、`ratio=s2/s1`；弧非镜像 `start−θ, sweep`，镜像 `θ−start, −sweep`；整圆 `start=0, sweep=TAU`）；各视图：XY 圆 FRONT/RIGHT/LEFT/BACK → 线段（y=cz：`cx±r` / `cy±r` / `−cy±r` / `−cx±r`）；BOTTOM 圆 `(cx,−cy)` 同半径、弧 `−start/−sweep`；FRONT 的 XZ 圆仍圆/弧（镜像 `π−start/−sweep`）；RIGHT 的 YZ 圆保向；`bounds_of` Ellipse AABB `half_x=hypot(major.x,ratio·major.y)`、`half_y=hypot(major.y,ratio·major.x)`，Circle/Arc 仍 `center±radius` 保守；`copy_type_key` 仅类别变化时改 key（→LINE `AcDbLine`，→ELLIPSE `AcDbEllipse`，同类别保留源 key；draw_order 复制源值）；`drawing.view_empty` 语义/文案不变；`copyable` 不含 Ellipse/Spline/Body3d；无 schema/minor/命令 ID/i18n/前端/插件；测试新 `view_curves.rs` 724 行 10 项 + `view_curves_helpers.rs` 385 行 + `drawing_projected_view.rs` 577→778（`curved_database` + 圆/弧保存重开）；旧测试无需修改；`AGENTS.md` DRAWVIEW 句同步（LINE/POLYLINE/POINT 直接投影，CIRCLE/ARC 精确投影为圆/弧、侧视为线段、倾斜为精确椭圆）。 |
| `42f7ac43f` | 主控修复：`view_curves.rs` 两处实体计数期望（`drawing.entities().count()` 1/4 为仅模型实体；实际文档含 `MAKE DRAWING` 的 17 行 → 改为命令前记录 `base_entities` 并在拒绝/Undo 后断言相等；首跑 2 项失败后修复）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r175-drawviewcurves.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 工程图“模型视图”（`DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM|STANDARD`）不再跳过圆和圆弧：
  - 圆/弧所在平面与图纸平行（如 BOTTOM 视图、或位于 XZ/YZ 平面的圆在对应前/右视图）→ 复制为
    **精确的圆/圆弧**（镜像视图的起止角按反射正确换算）；
  - 圆/弧平面与视图垂直（如默认 XY 平面圆在前/右/左/后视图）→ 投影为**精确线段**（圆为直径线，
    弧按弧段投影范围含极值点）；
  - 倾斜平面（带任意法向的圆/弧）→ 投影为**精确椭圆/椭圆弧**（2×2 SVD 合成，无采样近似）；
  - 仅含圆的模型也可生成视图；视图视口按投影后几何（含椭圆包围盒）适配；STANDARD 三视图各层
    按对应方向正确投影；保存/重开保持。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib view_curves --locked                  PASS 10 passed（修复后）
cargo test -p cad-app --test drawing_projected_view --locked      PASS 8 passed
cargo test -p cad-app --lib --locked                              PASS 5122 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1567 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11013 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7395 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU /
物理显示器 / OS 键鼠验收；投影椭圆/圆弧在真实渲染/PDF 输出的像素级表现（仅实体几何断言）。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 185 → **186**）；`.ymodel` minor 保持 **97**。

边界：精确投影只针对 CIRCLE/ARC（Ellipse/Spline/Body3d 仍不复制）；分类容差 1e-12 相对；`|sweep|≥TAU−1e-12` 按整圈（比 tessellator 的 TAU−1e-9 略紧）；`bounds_of` 对 Circle/Arc 仍保守 `center±radius`；`DRAWVIEW` 的 `VIEW_*` 副本（Model 空间）会进入后续 `DETAILVIEW` 的模型源（`detail_ellipse` 侧视用例只断言 viewport/clip/override 通过；未改 DetailView 过滤）；`model_bounds` 未纳入 Ellipse（既有边界，本轮无变化）；源 Ellipse 不复制（投影后椭圆只作为输出）；无渲染/导出像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
