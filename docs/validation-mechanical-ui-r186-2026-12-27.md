# 机械设计域 UI / 能力复刻第 186 轮验收（2026-12-27）

本轮 1 条 lane（`drawviewellipse`，Rust 图纸：`DRAWVIEW` 精确投影源 ELLIPSE 实体；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `2abc0896a` | **DRAWVIEW 精确投影源 ELLIPSE**（lane `drawviewellipse`，8 文件）：`app_drawing_view_curves.rs`（398 行）统一 `project_conic`（CIRCLE=major u·r、ratio 1；r175 圆/弧数值等价）；确认 `Ellipse { center, normal, major_axis: Point3（向量）, ratio, start, sweep }` 及参数化/`minor_dir` 约定（与 cad_geometry 一致，在 cad-app 复刻，退化回退 cross(+Z,major)）；`A=(R·major).xy`、`B=(R·minor).xy`、`MᵀM` 特征分解（principal_axes；s1/s2/θ/w1；mirrored=det(A,B)<0；容差 1e-12）：退化 → LINE（整圈 ±amplitude；部分弧 arc_range 含内部极值 δ+kπ；hi−lo≤1e-12 跳过）；等奇异 → CIRCLE/ARC（alpha=atan2(A.y,A.x)；镜像 start−/sweep 取反）；其余 → ELLIPSE（center2、normal(0,0,1)、major_axis=w1·s1、ratio=s2/s1；部分弧非镜像 start−θ、镜像 θ−start、sweep 镜像取反；整圈 0/2π）；整圈判定 `|sweep|≥TAU−1e-12`；`copy_type_key` 跨类 Line/Circle/Arc/Ellipse → `AcDbLine/AcDbCircle/AcDbArc/AcDbEllipse`（同类保留源 key）；`copyable` 加 Ellipse；`project_geometry` 不经 flatten；**`app_drawing_sheet/sheet_w.rs`** `model_bounds` 新增 ELLIPSE 精确 XY 包围（仅 Ellipse 模型可 MAKEDRAWING）；无 schema/minor/命令 ID/i18n/前端/插件/新诊断码；新 `view_ellipse_source.rs` 758 行 9 项（TOP 0°/30° 精确 ELLIPSE/整圈规范/FRONT 直径线段；FRONT/RIGHT/LEFT/BACK 退化 LINE 端点、TOP 保持 ELLIPSE；BOTTOM 保持 ELLIPSE center (10,−20)；倾斜平面 normal=(0,1/√2,1/√2) TOP/FRONT 精确 ELLIPSE ratio √2/4、RIGHT 线段、16 点投影一致；ratio=1→CIRCLE r=5；短轴倾斜圆像整圈 CIRCLE r=4/部分弧 ARC；倾斜部分弧 TOP/FRONT/BOTTOM 参数映射与侧视极值区间；混合 6 源 12 副本顺序/type_key；仅 Ellipse 模型建图成功+fit 居中 top(10,20)/front(10,0)；STANDARD 三视图 ELLIPSE/LINE+三 viewport 居中）+ `drawing_projected_view.rs` 778→946 保存重开用例；`AGENTS.md` DRAWVIEW 句加 ELLIPSE；旧测试无需改。 |
| （fmt 提交） | 主控修复：`cargo fmt --all`（`sheet_w.rs` 换行）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r186-drawviewellipse.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 工程图“模型视图”（`DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM|STANDARD`）现在也会投影模型里的椭圆实体：
  与视图平面平行的椭圆保持为精确椭圆（长/短轴/旋转等价；投影为圆时输出圆）；垂直于视图平面的椭圆投影为
  精确线段（整椭圆取直径范围，部分椭圆弧按投影极值取线段）；倾斜平面上的椭圆/椭圆弧投影为精确椭圆/
  椭圆弧（2×2 SVD 合成、无采样近似）；源为部分椭圆弧时起止角按投影正确映射/镜像；仅含椭圆的模型也可
  正常创建工程图与视图（视口按椭圆包围盒适配/居中）；保存/重开保持。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib view_ellipse_source --locked          PASS 9 passed
cargo test -p cad-app --lib view --locked                         PASS 535 passed
cargo test -p cad-app --test drawing_projected_view --locked      PASS 9 passed
cargo test -p cad-app --lib --locked                              PASS 5174 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1578 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11024 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7407 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 193 → **194**）；`.ymodel` minor 保持 **97**。

边界：源 Spline/Body3d 仍不复制（DRAWVIEW 源仅 LINE/POLYLINE/POINT/CIRCLE/ARC/ELLIPSE）；退化/等奇异分类容差 1e-12 相对；整圈判定 `TAU−1e-12`；源 Ellipse `start/sweep` 非有限值未额外校验（与既有 Arc 一致）；`ellipse_minor_dir` 在 cad-app 复刻两处（curves 与 sheet_w），若 cad-geometry 私有约定变化需同步；`model_bounds` 纳入 Ellipse 使 DETAILVIEW/SECTIONVIEW/NEWSHEET 的父视图拟合同样计模型椭圆（与 CIRCLE/ARC 一致）；`app_drawing_view.rs` 909 行、`app_drawing_view_curves.rs` 398 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
