# 机械设计域 UI / 能力复刻第 203 轮验收（2026-12-27）

本轮 1 条 lane（`detailprojectedcurves`，Rust 图纸：`DETAILVIEW` 把非 XY 平面实体体 B-rep 圆/弧按模型 XY 投影采样为折线段并计入 `drawing.detail_approx`；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `53c837ea1`） | **DETAILVIEW 非 XY 体圆/弧投影采样**（lane `detailprojectedcurves`，7 文件）：`app_drawing_detail_body.rs`（212 行）、`app_drawing_detail_curves.rs`（962 行）：`Copies::add_sampled_curve`（相邻点 `windows(2)`→`add_segment`（clip+退化守卫）写入 `segments`；有增长则 `curves += 1`；无段不计数）；`body_edge_geometry` ±Z 路径原样（−Z 弧换帧）；非 XY Circle/Arc 投影采样：帧 `arbitrary_axis(normal)`（校验 normal 有限且 length ≥1e-12、center/radius 有限 >0）；圆 64 段 65 点闭合（末点强制首点）；弧 `start` 帧角、`|sweep|>1e-9`、全转 64 段闭合否则 `ceil(|sweep|/2π*64).clamp(2,256)` 段开放折线；样本非有限整条跳过；edge-on 成线段不特殊处理、逐弦裁剪并计 1；零长弦由旧守卫丢弃；无 schema/minor/命令 ID/i18n/前端/插件/依赖/新诊断码（复用 `detail_approx` 文案计数）；`app_drawing_detail.rs` 995 行未改；`AGENTS.md` DETAILVIEW 句更新；新 `detail_projected_curves.rs` 504 行 8 项（edge-on 圆 64 弦总长 20/x 15..25、倾斜圆 64 弦、半圆弧 32 弦 y20→10、穿边界 64→44 弦 x 20/35、全在外 detail_empty、XY 精确+非 XY 近似+LINE 混合 65 LINE/exact circles 2/rows 68/objects 70、XY ±Z 回归、f64::MAX 溢出 → detail_empty）；旧 `detail_body_edges.rs` 第 4 项同步（旧 skip/empty → 现 [detail_created, detail_approx]，`copied 2 ...`、80 LINE、`(82 rows)`、objects 84、Arc=0、唯一精确边界 (20,15,1,30)、viewports=2）。 |
| （fix 提交） | 主控修复：混合测试 `detail view (69 rows)`→`(68 rows)`、objects 71→70（注释改 “65 lines + 2 circles + label + marker circle + marker label”）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r203-detailprojectedcurves.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 局部放大视图（`DETAILVIEW`）现在也会显示**非正视平面**的实体体圆/弧（例如孔的侧向圆、倾斜圆）：
  按其模型 XY 投影采样为折线段（圆 64 段；弧按角度比例 2–256 段，整圆 64 段闭合），裁剪到边界后
  写入 `DETAIL_*` 层，并在诊断中按曲线条数计入 `drawing.detail_approx`（每条近似曲线 1 条）；正视
  （法向 ±Z）的圆/弧仍按原有精确/采样路径；完全在边界外的曲线不写也不计数；这条路径不改变旧 2D
  图元、盒体水平线或既有诊断文案格式。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib detail_projected_curves --locked      PASS 8 passed（修复后）
cargo test -p cad-app --lib detail_body_edges --locked            PASS 9 passed
cargo test -p cad-app --lib detail --locked                       PASS 105 passed
cargo test -p cad-app --test drawing_detail_view --locked         PASS 7 passed
cargo test -p cad-app --lib --locked                              PASS 5276 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1580 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11036 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7432 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 210 → **211**）；`.ymodel` minor 保持 **97**。

边界：DETAILVIEW 的“投影”是模型 XY 正交投影（非视图方向投影），倾斜圆呈椭圆状折线；无隐藏线消除/关联更新；固定采样密度（圆 64 段；弧 `ceil(|sweep|/2π*64).clamp(2,256)`，整圆 64 段闭合）；edge-on 圆投影成线段并按逐弦近似计入 `detail_approx`；`|sweep|<=1e-9`、退化法向/非有限样本跳过；每条款计 1 且全在外不计数；`add_sampled_curve` 计 `curves` 依据 `segments.len()` 增长（若曲线弦与已有曲线重叠仍计）；`detail_approx` 文案仍为 `copied N CIRCLE/ARC/ELLIPSE/SPLINE curve(s)`；依赖 `arbitrary_axis` 帧与 r199 Arc 约定；`app_drawing_detail_body.rs` 212 行、`app_drawing_detail_curves.rs` 962 行、`app_drawing_detail.rs` 995 行；测试全为手工 B-rep；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
