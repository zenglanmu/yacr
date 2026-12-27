# 机械设计域 UI / 能力复刻第 159 轮验收（2026-12-27）

本轮 1 条 lane（`detailellipse`，Rust 图纸：`DETAILVIEW ELLIPSE` 椭圆边界局部放大；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `576e64753` | **`DETAILVIEW ELLIPSE` 椭圆边界局部放大视图**（lane `detailellipse`，12 文件）：会话语法（cad-ui-core）：新 `drawing_arguments/detail_ellipse_argument.rs`（35 行）+ `drawtitle_argument.rs` 的 `ELLIPSE` 分支（`ELLIPSE` 大小写不敏感，恰好 4 个有限模型值，`rx>0 && ry>0`；少/多参、非数字、NaN/inf、≤0 → `drawing.detail_argument: DETAILVIEW ELLIPSE takes four finite model values (cx cy rx ry) with rx > 0 and ry > 0`）；圆/RECT/POLY 分支与拒绝文案逐字未动；host `app_drawing_detail.rs`（912 行）：`DetailViewInput::Ellipse { center, rx, ry }`、`DetailShape::Ellipse`、`Boundary::Ellipse`（新 `app_drawing_detail_ellipse.rs` 85 行：`clip_to_ellipse` 缩放 `u=(x−cx)/rx, v=(y−cy)/ry` 后复用既有 `clip_to_disc(center=(0,0), radius=1)`；`clip_to_disc` 仅可见性改 `pub(crate)`；`ellipse_bounds`）、`clipped`/`fit_bounds` 接入；边界写出精确 `SemanticGeometry::Ellipse`（1 实体：center=(cx,cy,0)、normal=(0,0,1)、major_axis=(rx,0,0)、ratio=ry/rx、start=0、sweep=TAU、type_key=`AcDbEllipse`、`DETAIL_<id>` 图层，draw_order 紧接裁剪副本）+ `DETAILMARK_<n>` 层（9600）；`DETAIL A` 标签固定纸面锚点（同既有）、父标记 `A` 位于椭圆 45° 边界点经父视口变换后外移 2 mm；paper viewport 右带/两带布局、layer_overrides、draw_order 沿用既有；一事务/一步 undo；host 再校验：中心非有限 `drawing.detail_center`、半轴非有限/≤0/>10000 `drawing.detail_ellipse`（新码）、空 `drawing.detail_empty`、no_sheet/no_view/detail_limit/empty_model 沿用；`command_payload.rs`/命令 ID/`argument_table.rs`/前端/i18n/插件未改；测试新 `src/tests/drawing/detail_ellipse.rs` 638 行 6 项（中心 (0,0) rx=10 ry=5 水平/竖直/斜线裁剪、内部保留/外部删、标签/视口、undo、边界 ELLIPSE 实体断言）+ `crates/cad-app/tests/drawing_detail_view.rs` 新增椭圆保存/重开集成测试；`cad-ui-core` 新 `detail_ellipse_arguments.rs` 120 行 3 项；旧圆/RECT/POLY 断言未改。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r159-detailellipse.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- `DETAILVIEW ELLIPSE cx cy rx ry` 创建椭圆边界局部放大：椭圆边界内模型线（LINE/折线段）按
  椭圆裁剪后复制到局部放大图层并配 paper viewport、`DETAIL A` 标签与父视图 45° 边界标记 `A`；
  边界是精确椭圆实体；支持一步撤销与保存重开；半轴须为正且有限（≤10000）；圆/矩形/多边形边界
  保持既有行为。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked      PASS
cargo test -p cad-app --lib detail_ellipse --locked               PASS 6 passed
cargo test -p cad-app --lib detail --locked                       PASS 27 passed
cargo test -p cad-app --lib drawing --locked                      PASS 2388 passed
cargo test -p cad-app --test drawing_detail_view --locked         PASS 2 passed
cargo test -p cad-ui-core --lib detail --locked                   PASS 9 passed
cargo test -p cad-app --lib --locked                              PASS 5046 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1558 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7373 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU /
物理显示器 / OS 键鼠验收；椭圆边界的真实渲染/像素（仅代码层核对 conic + `clip_conic` + sql 表支持，运行 NOT VERIFIED）。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、clippy、fmt 与门禁；不能推广为真实 GPU、
真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 170 → **171**）；`.ymodel` minor 保持
**97**。

边界：椭圆边界为轴对齐（无旋转参数）；rx/ry 有限正且 ≤10000（host 校验）；只复制 Model 的
LINE/POLYLINE（折线逐段；POINT/CIRCLE/ARC 不复制，同既有边界）；边界写入精确 Ellipse 实体
（ratio 可 >1，minor 长 = |major|·ratio，代码层核对 conic/`clip_conic`/sql 表读写，无 schema/minor
变更；真实渲染未验证）；新诊断码 `drawing.detail_ellipse`（英文）；会话层 `drawing.detail_argument`
拒绝走既有码；`DETAIL A` 标签沿用既有固定纸面锚点（不随边界）；椭圆 45° 父标记；`DETAILVIEW` 仍
仅活动图纸/既有视图上限等不变。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/
`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
