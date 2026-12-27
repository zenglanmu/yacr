# 机械设计域 UI / 能力复刻第 187 轮验收（2026-12-27）

本轮 1 条 lane（`detailellipsesource`，Rust 图纸：`DETAILVIEW` 模型源支持 ELLIPSE 椭圆；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `2b401ea90` | **DETAILVIEW 模型源支持 ELLIPSE**（lane `detailellipsesource`，12 文件）：`app_drawing_detail_curves.rs`（839 行）Ellipse 分支、`EllipseFrame/xy_ellipse_frame/ellipse_point/ellipse_fully_inside/boundary_contains_with_margin/ellipse_segments`、`ELLIPSE_FULL_TURN_MARGIN=1e-12`、`XY_ELLIPSE_TOLERANCE=1e-9`、`exact_entity` 加 `AcDbEllipse`；`app_drawing_view_curves.rs` 1 处 `ellipse_minor_direction` 改 `pub(crate)`；`app_drawing_detail.rs`（999 行）`detail_empty` 加 ELLIPSE、`detail_approx` 改 `CIRCLE/ARC/ELLIPSE`、模块文档；规则：仅 XY 平面椭圆（normal.x/y≤1e-9、|normal.z|≈1、|major.z|≤1e-9；参数有限/ratio>0/|major|>0/|sweep|>1e-9 否则跳过）；参数化复用 r186；整圈阈值 TAU−1e-12；精确判定保守采样（整圈 128 点、弧 max(16, ceil(|sweep|/TAU*128))，余量 1e-6，四类边界判定），全部满足 → exact clone；近似整圈 64 段、弧 ceil(|sweep|/TAU*64) clamp 2..=256、逐弦裁剪（交集>1e-9）、产生段才 `curves += 1`；`exact_entity` 输出 AcDbEllipse 保留字段；无 schema/minor/命令 ID/i18n/前端/插件/新诊断码；新 `detail_ellipse_source.rs` 822 行 9 项（整椭圆精确/30° 旋转/部分弧/穿边界 approx=1/全在外 detail_empty 零写入/Rect+旋转 Ellipse+Poly 边界/内切与微超出/非 XY 与非法跳过/混合 approx=2）+ `tests/drawing_detail_view.rs` 新增保存重开用例；旧 approx/empty 文案断言同步；`AGENTS.md` DETAILVIEW 句补 ELLIPSE。 |
| （fix 提交） | 主控修复：新测试 `drawing_of` 的 `Arc<DrawingDatabase>` 解引用 clone；两处 detail 层行数期望改为 2（`DETAIL A` 标签在其它层；`drawing.detail_created` 消息 rows 含标签=3 保持）；`cargo fmt --all`（`app_drawing_detail_curves.rs` 换行）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r187-detailellipsesource.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 局部放大视图（`DETAILVIEW`）现在也复制模型里的**椭圆**（仅限 XY 平面椭圆，如草图/导入的平面椭圆）：
  整椭圆或部分椭圆弧完全落在边界内时复制为精确 ELLIPSE（保留中心/长短轴/旋转/起止角）；穿过边界时
  按椭圆采样为线段近似裁剪并计入 `drawing.detail_approx` 诊断（文案含 ELLIPSE）；完全在外不复制；
  非 XY 平面或参数非法的椭圆被跳过；仅含椭圆在内也可正常生成局部视图；保存/重开保持。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib detail_ellipse_source --locked        PASS 9 passed
cargo test -p cad-app --lib detail --locked                       PASS 79 passed
cargo test -p cad-app --test drawing_detail_view --locked         PASS 7 passed
cargo test -p cad-app --lib --locked                              PASS 5183 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1578 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11024 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7408 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 194 → **195**）；`.ymodel` minor 保持 **97**。

边界：椭圆源四类边界均按 128 点/圈（弧最少 16 点含端点）采样 + 1e-6 余量保守判定（采样点间短凸起可能漏判，与 r174/r179 同级）；`ratio≤0` 跳过（r186 DRAWVIEW 对源 ELLIPSE 用 `ratio.abs()`）；非 XY 平面椭圆静默跳过；`|sweep|≤1e-9` 跳过；`app_drawing_detail.rs` 999 行（接近上限）；近似/空诊断文案变更同步了代码内断言（历史 validation 文档保留旧文字）；`exact_entity` 复制 AcDbEllipse 保留原字段；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
