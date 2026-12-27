# 机械设计域 UI / 能力复刻第 174 轮验收（2026-12-27）

本轮 1 条 lane（`detailexactcurves`，Rust 图纸：DETAILVIEW 中完全位于边界内的 CIRCLE/ARC 复制为精确实体；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `d55b90dc4` | **DETAILVIEW 边界内整圆/整弧精确复制**（lane `detailexactcurves`，9 文件）：`app_drawing_detail_curves.rs`（313 行）：`Copies` 增 `exact: Vec<SemanticGeometry>`；`add` 对 CIRCLE/ARC 先 `circle_fully_inside`（命中 `exact.push(geometry.clone())`，不采样、不增 `curves`）；`is_empty` 计入 `exact`；`exact_entity` 保留原几何仅换 id/layer/`SpaceId::Model`（type_key `AcDbCircle`/`AcDbArc`）；`app_drawing_detail.rs`（983 行）`detail_view` 在 points 后、边界前追加 `copies.exact` 实体；`app_drawing_detail_poly.rs` `point_strictly_inside` 改 `pub(crate)`；保守内部判定（整圆、M=1e-6）：Circle 边界 `hypot(c−bc)+r ≤ R−M`；Rect `cx±r/cy±r` 落 `[min+M,max−M]`；Ellipse（含旋转）整圆 128 点逆旋转/缩放 `u²+v²≤1−M`；Poly 整圆 128 点全部 `point_strictly_inside`；ARC 用整圆条件（保守）；完全在外不复制不计数；`drawing.detail_approx` 仅计近似曲线线段（精确副本不计）；无 schema/minor/命令 ID/i18n/前端/插件；旧测试同步：`detail_curves.rs`（内圆 64 弦→精确 CIRCLE；线段 106→42；circles 2；points order 8042/8043；边界 8045；标签 8046；detail rows 47；objects 49；approx 3→2）、`detail_ellipse.rs`（r=8 圆→精确 CIRCLE；lines 71→7；detail 行 10；边界 8009；label 8010；objects 13；诊断 1（无 approx）；`(11 rows)`；undo 移除 13）、`drawing_detail_view.rs`（精确 ARC 加入夹具；lines 65→1；保存/重开断言精确 CIRCLE/ARC 字段）；新 `detail_exact_curves.rs` 765 行 9 项（圆内精确 CIRCLE；弧精确；穿边界近似+approx；全在外 `detail_empty` 零写入；Rect 精确/穿边近似；椭圆 0°/45° 内圆精确/穿椭圆近似；Poly 含圆精确/触穿近似；仅精确圆非空+DETAIL A+第二 viewport+layer override；混合顺序/行数/approx 只计 1 近似弧）。 |
| `9526e74ad` | 主控修复：`detail_ellipse.rs` `outcome.objects.len()` 12→13、undo 移除数 12→13、诊断 `(10 rows)`→`(11 rows)`（lane 计数笔误；首跑失败后修复）；`AGENTS.md` DETAILVIEW 句同步（整圆完全在边界内的 CIRCLE/ARC 精确复制，其余 64 弦近似）；`cargo fmt --all`（`app_drawing_detail_curves.rs` 条件换行、`detail_exact_curves.rs`/`drawing_detail_view.rs` 格式）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r174-detailexactcurves.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 局部放大视图里，完全落在边界内的圆与圆弧现在直接复制为**精确的圆/圆弧实体**（不再拆成 64 段折
  线）；部分穿过边界的圆/弧仍按线段近似裁剪并给出近似诊断；点、直线/折线行为不变；保存/重开保持
  精确实体；仅含精确圆的局部放大视图也能正常生成（标签/视口/父标记）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib detail --locked                       PASS 47 passed（修复后）
cargo test -p cad-app --test drawing_detail_view --locked         PASS 4 passed
cargo test -p cad-app --lib --locked                              PASS 5112 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1567 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11013 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7392 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU /
物理显示器 / OS 键鼠验收；精确 CIRCLE/ARC 副本的真实渲染/像素（仅代码层+实体断言）。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 184 → **185**）；`.ymodel` minor 保持 **97**。

边界：内部判定为**保守整圆**（ARC 整圆在内才精确，弧在边界内而整圆不在 → 仍近似）；Ellipse/Poly 用 128 点采样 + M=1e-6，极贴近边界存在极小误判窗口（按 lane 规格；严格解析判定可后续替换）；精确副本保留原 center.z（不压平），线段/POINT 副本 z=0；`drawing.detail_approx` 仅计近似曲线；`detail_created` rows 动态；`app_drawing_detail.rs` 983 行（接近上限）；AGENTS 句已同步。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
