# 机械设计域 UI / 能力复刻第 179 轮验收（2026-12-27）

本轮 1 条 lane（`detailarcexact`，Rust 图纸：DETAILVIEW 弧段级精确复制判定——弧整体在边界内但整圆不在时也复制精确 ARC；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `b076eb7c5` | **DETAILVIEW 弧段级精确复制**（lane `detailarcexact`，6 文件）：`app_drawing_detail_curves.rs`（516 行）新增 `ARC_SAMPLE_MIN=16`、`arc_fully_inside(center,radius,start,sweep,boundary)`、`visit_congruent`、`arc_inside_samples`；`add` ARC 分支改调 `arc_fully_inside`（CIRCLE 仍整圆）；规则：`|sweep|<=1e-9` false；`|sweep|>=TAU−1e-9` 走整圆 `circle_fully_inside`；否则 `start=rem_euclid(TAU)`、`[lo,hi]=[start,start+sweep] min/max`（负 sweep/跨 0 同一闭区间）；Circle 边界精确（端点 + `φ+2πk`，最大距离² ≤ `(R−M)²`）；Rect 精确（端点 + `0+πk`/`π/2+πk`，min/max 与 `[min+M,max−M]`）；Ellipse/Poly 先整圆快路径，否则弧采样 `n=max(16, ceil(|sweep|/TAU*128))` 保守（`u²+v²≤1−M` 全部 / 全部 `point_strictly_inside`）；命中 exact 不采样不计数；`start` 归一化仅判定用；无 schema/minor/命令 ID/i18n/前端/插件/新诊断码；新 `detail_arc_inside.rs` 675 行 9 项（圆边界 R=10 弧 (8,0) r=5 左半：max √89≈9.434<10、整圆 13>10 → 精确 ARC；右半穿边界近似；矩形左半精确/右半近似；椭圆 0°/30° 内半圆精确/反半圆近似；Poly cx 8 精确、10 触边/12 穿边近似；sweep=TAU 走整圆（内精确/外近似）；负 sweep 内精确/外近似；跨 0 弧在 rect 精确、在圆边界近似；混合顺序/approx 只计 1/Arc 数 1）；`AGENTS.md` DETAILVIEW 句同步（圆或整段圆弧完全位于边界内 → 精确实体；弧按弧段、圆按整圆；椭圆/多边形弧采样保守判定）；旧测试断言无需改（`detail_exact_curves` 仅模块头注释同步）。 |
| `8d7481af4` | 主控修复：新测试“跨 0 弧对 r=10 圆边界”夹具整段弧实际在R=10 圆外（弧上点距原点约 12.07..13，应 `drawing.detail_empty` 拒绝）→ 改边界为 **r=12.5**（弧跨边界、部分在内）以正确覆盖近似路径；`cargo fmt --all`（`app_drawing_detail_curves.rs` 条件换行等）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r179-detailarcexact.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 局部放大视图里，圆弧只要**整段弧本身**落在边界内（即使其所在的完整圆超出边界）现在也会直接复制为
  精确的圆弧实体，不再拆成 64 段折线：圆形/矩形边界按弧参数区间精确取极值判定；椭圆/多边形边界
  先试整圆快路径、否则对弧采样保守判定（宁可近似，不误精确）；整圈弧仍按整圆判定；部分穿边界的
  弧保持线段近似并给出近似诊断；点/直线/折线与圆的行为不变。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                    PASS
cargo test -p cad-app --lib detail --locked                      PASS 63 passed（修复后）
cargo test -p cad-app --lib detail_arc_inside --locked           PASS 9 passed
cargo test -p cad-app --test drawing_detail_view --locked        PASS 5 passed
cargo test -p cad-app --lib --locked                             PASS 5138 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                         PASS 1573 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                          PASS 403 passed
cargo test -p cad-db --lib --locked                              PASS 608 passed
cargo test -p cad-constraint --lib --locked                      PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked              PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1        PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                       PASS
python3 scripts/check-i18n.py                                    PASS 11014 keys, 2 catalogs
python3 scripts/check-file-size.py                               PASS 7400 files, limit 1000
python3 scripts/check-file-naming.py                             PASS
python3 scripts/check-command-docs.py                            PASS 0 mismatches
python3 scripts/check-architecture.py                            PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收；圆弧在渲染/PDF 的像素级表现。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 188 → **189**）；`.ymodel` minor 保持 **97**。

边界：Circle/Rect 弧判定为精确区间极值；Ellipse/Poly 用弧采样保守（采样间极短凸起可能漏判为“在内”，M=1e-6，与 r174 整圆采样同级）；整圈阈值 `TAU−1e-9` 与 `arc_segments` 一致；`detail` 源仅 XY 平面几何（法向 +Z；沿用既有）；`start` 归一化仅判定用、实体保留原 start/sweep；`app_drawing_detail.rs` 991 行未改（接近上限）；`app_drawing_detail_curves.rs` 516 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
