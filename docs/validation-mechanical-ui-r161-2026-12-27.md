# 机械设计域 UI / 能力复刻第 161 轮验收（2026-12-27）

本轮 1 条 lane（`detailcurves`，Rust 图纸：DETAILVIEW 复制被裁剪的 CIRCLE/ARC 与边界内 POINT；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `00f6d5106` | **DETAILVIEW 复制 CIRCLE/ARC（线段近似）与边界内 POINT**（lane `detailcurves`，12 文件）：新 `app_drawing_detail_curves.rs`（197 行）：`CIRCLE_SEGMENTS=64`、`Copies{segments,points,curves}`、`circle_segments`（整圆 64 弦，末段显式闭合回 p0）、`arc_segments`（`|sweep|≥2π−1e-9` 为 64 弦整圈，否则 `ceil(|sweep|/2π·64)` 钳制 2..=256；center+r(cos,sin) 弧度、正 sweep 逆时针同 loft/sweep；非正/非有限半径/中心/角度或 `|sweep|≤1e-9` 跳过）、`point_entity`（POINT→AcDbPoint z=0）；`app_drawing_detail.rs`（973 行）：`Boundary`/`clip_segment` 改 `pub(crate)`、新增 `Boundary::contains_point`（Circle `hypot≤r+1e-9`；Rect ±1e-9；Ellipse `u²+v²≤1+1e-9`；Poly `point_on_segment\|\|point_strictly_inside`）；删除旧 `clipped`，`detail_view` 用 `Copies` 写线段副本（每条采样弦 `boundary.clip_segment`、`hi−lo>1e-9` 保留，副本为 `DETAIL_<id>` 普通 AcDbLine 近似）与 POINT 副本；实体顺序 LINE 副本→POINT→边界→`DETAIL A`，draw_order 统一 8000+index，父标记 9600/9610 不变；`app_drawing_detail_ellipse.rs`（145 行）加 `ellipse_contains_point`；`app_drawing_detail_poly.rs`（290 行）加 `point_in_or_on_polygon`；诊断：`detail_created` 仍 [0]；至少一条 CIRCLE/ARC 产生线段副本时追加 [1] `drawing.detail_approx: DETAILVIEW: copied N CIRCLE/ARC curve(s) as clipped line-segment approximations`；`detail_empty` 文案扩为 `...LINE/POLYLINE/CIRCLE/ARC/POINT geometry`；无 schema/minor/命令/payload/前端/i18n 变化；旧“点/圆不复制”断言同步（`detail_ellipse.rs`/`detail_rect.rs`/`detail_poly.rs` 计数/draw_order/消息/undo；无 CIRCLE/ARC/POINT 的模型输出不变）；新 `detail_curves.rs` 663 行 6 项；`drawing_detail_view.rs` 新增曲线/点保存重开。 |
| `0fb61e2fc` | 主控修复：`detail_ellipse.rs` `rows.len()` 74→73（71 线段副本 + 1 点 + 1 椭圆边界，lane 计数笔误；测试失败后修复）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r161-detailcurves.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 局部放大视图（DETAILVIEW）现在也复制边界内的**圆/圆弧**（按 64 弦/整圈采样裁剪为线段副本，
  近似；有曲线复制时给出 `drawing.detail_approx` 说明）与边界内/边界上的**点**（复制为点实体）；
  边界外部分不复制，直线/折线裁剪、边界实体、标签、视口、父标记、撤销/保存重开保持既有行为。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib detail_curves --locked                PASS 6 passed
cargo test -p cad-app --lib detail --locked                       PASS 37 passed（修复后）
cargo test -p cad-app --lib drawing --locked                      PASS（修复后随 broad 通过）
cargo test -p cad-app --test drawing_detail_view --locked         PASS 4 passed
cargo test -p cad-app --lib --locked                              PASS 5056 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1558 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7376 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU /
物理显示器 / OS 键鼠验收；点实体的下游（DWG 导出/选择/显示）运行未验证。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、clippy、fmt 与门禁；不能推广为真实 GPU、
真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 172 → **173**）；`.ymodel` minor 保持
**97**。

边界：CIRCLE 64 弦/ARC 采样 `ceil(|sweep|/2π·64)` 钳制 2..=256 为**线段近似**（副本是普通 LINE 实体
不是 CIRCLE/ARC；`drawing.detail_approx` 诊断给出曲线条数）；非正/非有限半径/中心/角度或
`|sweep|≤1e-9` 跳过；曲线按模型 XY 采样（不投影 normal/z）；POINT 边界内/边界上复制为 POINT（z=0，
容差 1e-9 各边界），外不复制，非有限坐标跳过；只采集 Model 顶层实体；draw_order 统一 8000+index
（含曲线/点时既有夹具顺序/计数已同步，无 CIRCLE/ARC/POINT 的模型输出不变）；`detail_created` 文案
未改（rows 动态含 POINT）；`detail_empty` 文案扩为含 CIRCLE/ARC/POINT；POINT 实体的下游（dl 层
bounds/选择/DWG 导出）未运行验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/
`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
