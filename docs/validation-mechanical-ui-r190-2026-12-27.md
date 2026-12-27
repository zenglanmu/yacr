# 机械设计域 UI / 能力复刻第 190 轮验收（2026-12-27）

本轮 1 条 lane（`drawviewspline`，Rust 图纸：`DRAWVIEW` 精确投影源 SPLINE（NURBS 仿射不变性）；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `2ca267b0b` | **DRAWVIEW 精确投影源 SPLINE**（lane `drawviewspline`，6 文件）：`app_drawing_view_curves.rs`（441 行）`project_geometry` 新增 Spline 分支（控制点随视图旋转、z=0，degree/knots/weights/closed 原样；不校验 NURBS）；`copy_type_key` 加 Spline→`AcDbSpline`（同类保留源 key）；`app_drawing_view.rs`（926 行）`copyable` 纳 Spline、`bounds_of` 压平控制点 XY AABB（保守控制凸包）、`flatten` 加 Spline；模块文档写仿射不变性数学说明；`model_bounds` 已由 r189 含 Spline；无 schema/minor/命令 ID/i18n/前端/插件/新诊断码；新 `view_spline_source.rs` 791 行 10 项（TOP 逐项保持/FRONT XY 与 3D 压平/RIGHT/LEFT/BACK/BOTTOM/edge-on 退化仍 SPLINE/closed+有理权重保留/仅 Spline 建图成功+控制点包围盒居中/LINE+SPLINE+CIRCLE 顺序与 type_key/STANDARD 三视图+三 viewport 居中/malformed 与 snapshot 持久化）；`AGENTS.md` DRAWVIEW 句补 SPLINE。 |
| （fix 提交） | 主控修复：测试 1 实体计数 `base_entities + 2`（含 MAKE DRAWING 17 行）；malformed 用例按实际——`DRAWVIEW` 不校验 NURBS，但投影副本经文档几何校验拒绝 `Invariant("invalid entity geometry: spline has fewer control points than its degree requires")` 零写入 → 改为 `drawview_refuses_malformed_spline_copies_through_geometry_validation`（三类 malformed 均拒绝、错误文本含 invalid entity geometry+spline、无 VIEW_ 层/无实体变化），模块文档同步；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r190-drawviewspline.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 工程图“模型视图”（`DRAWVIEW FRONT|RIGHT|LEFT|BACK|BOTTOM|STANDARD`）现在也会投影模型里的样条
  （SPLINE）：视图旋转后控制点压平到纸面、保留阶数/节点/权重/闭合标记（NURBS 仿射不变性，精确无
  采样），输出 SPLINE 实体；闭合样条与有理（非均匀权重）样条保持原数据；仅含样条模型也可创建
  工程图并生成视图（视口按压平控制点包围盒居中，保守）；边对视图下退化为共线样条仍正确复制；
  保存/重开保持；非法样条的投影副本会被文档几何校验拒绝且不写入视图（不产生半成品）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib view_spline_source --locked           PASS 10 passed（修复后）
cargo test -p cad-app --lib view --locked                         PASS 551 passed
cargo test -p cad-app --test drawing_projected_view --locked      PASS 9 passed
cargo test -p cad-app --lib --locked                              PASS 5208 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1579 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11026 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7412 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 197 → **198**）；`.ymodel` minor 保持 **97**。

边界：源 Spline 投影为精确 NURBS 控制点压平（无采样），但非法 NURBS（控制点数不足/空/权重长度不匹配/非有限）在投影副本写入时被文档几何校验整命令拒绝（`invalid entity geometry`，零写入）而非原样复制；视口 fit 用控制点凸包 AABB（保守，可能大于真实曲线范围）；edge-on 视图保留退化共线样条（不自动折叠为线段）；源 Geometry 的 Body3d 等其它种类仍不投影（`copyable` 仅含 LINE/POLYLINE/POINT/CIRCLE/ARC/ELLIPSE/SPLINE）；`app_drawing_view.rs` 926 行、`app_drawing_view_curves.rs` 441 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
