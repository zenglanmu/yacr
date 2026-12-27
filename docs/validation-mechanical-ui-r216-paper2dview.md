# 验证记录：机械设计域第 216 轮 — 图纸空间切换/纸面 FIT 进入 2D 平面视图（lane `paper2dview`）

分支：`solidworks/r216-paper2dview`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r216-paper2dview`，基于 main `1a83b4cbd`，
含第 215 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、`tsc`、门禁脚本与截图全部 NOT RUN**：只编辑了源码、测试与文档，
`rustfmt --edition 2021 --check` 仅用于本地格式化编辑过的 Rust 文件（不是编译/测试），所有编译、
测试与真实截图验证由主控统一运行。运行事实全部 **NOT VERIFIED**。

真实截图证据（第 216 轮主控，`docs/evidence/mechanical-ui-r216-2026-12-28/`）：在 3D 零件文档里执行
`MAKEDRAWING` 后 `activeSpace` 已是 paper（`id 1`、`documentKind drawing`、`entityCount 43`、全部标注
命令 accepted），但 `r216-drawing-annotations.png/.log` 仍显示 3D 零件线框与“3D · 透视”状态；对比
`r216-drawing-open.png/.log` 打开已有 2D 工程图正常显示图纸。

## 1. 根因

`crates/cad-app/src/app_zoom/framing_rect.rs::fit_active_space` 只按 `viewport.view_mode.kind()` 分支：
`ProjectionKind::ThreeD => camera.enter_3d(...)`（只重框 3D，不切模式）、`TwoD => plan_camera`。
而 `MAKEDRAWING`/`NEWSHEET`（`crates/cad-app/src/app_drawing_sheet/sheet_w.rs::create_sheet` 末尾）、
`SPACE`/`MODEL` 与 `LAYOUT SET`（`crates/cad-app/src/space.rs::switch_space_command`）都只调用
`fit_active_space`。因此在一个视图原为 3D 的零件文档里新建/切换到图纸空间时，`active_space` 是
`Paper` 但 `viewport.view_mode` 仍是 `ThreeD`、`camera.projection` 仍是透视，画面继续显示 3D 零件；
打开已有 2D 工程图时视口本来就处于 2D，所以正常显示图纸。

## 2. 修复点

`crates/cad-app/src/app_zoom/framing_rect.rs::fit_active_space`（方案 A，统一在 fit 内处理）：

- 新增 `paper_space = matches!(session.active_space, SpaceId::Paper(_))`。
- **Paper 空间**：无论当前 `view_mode` 是 `TwoD` 还是 `ThreeD`，都做纸面 2D 平面 fit：
  `framing_rect(min, max, logical_size, FIT_MARGIN)` → `plan_camera(centre, scale, eye_z)`，
  最后 `viewport.view_mode = ViewMode2d3d::TwoD { saved: camera }`。
  - 已在 2D 时沿用原 2D 分支的 `viewport.camera.eye.z`。
  - 原为 3D 时计划眼高取 `ThreeD { saved_2d }` 的 saved 2D 相机 `eye.z`：Front/Left 等 3D 标准视图的
    eye 落在 `z = 0` 平面上，直接沿用当前 `camera.eye.z` 会得到 `eye == target` 的退化平面相机；
    saved 2D 相机的 `eye.z` 不是有限正数时回退到 `Camera::top_view_2d().eye.z`。
  - `record_history` 行为保持：`push_view_snapshot()` 仍在赋值前记录 pre-fit 视图（纸面从 3D 执行
    `FIT` 时 `ZOOM PREVIOUS` 可恢复原 3D 视图）；自动 fit（`record_history=false`）不记步。
  - `EmptyLayout` 仍在访问 viewport 之前返回，相机/模式不变（原测试契约保持）。
- **Model 空间**：保持旧语义 —— 3D 模式只 `enter_3d` 重框且 `view_mode` 不动（仍 3D）；2D 模式
  平面 fit 并更新 `TwoD { saved: camera }`。模型空间 3D `FIT` 不进入 2D。

通过这些路径进入 2D 纸面 plan：

| 路径 | 说明 |
|---|---|
| `MAKEDRAWING`（`make_drawing`→`create_sheet`） | 末尾 `active_space=Paper` 后调用 `fit_active_space`；3D 零件原 3D 视图现在落 2D 纸面 |
| `NEWSHEET`（`new_sheet`→`create_sheet`） | 同上，从 3D 模型或 3D 纸面新闻纸都落新纸面 2D |
| `SPACE #<id>` / `SPACE MODEL` / `LAYOUT SET`（`switch_space_command`） | 切到 Paper 时经 `fit_active_space` 进 2D 纸面；切到 Model 时保持当前模式（若当前是 2D 不会强制回 3D） |
| `LAYOUT DELETE` 活动图纸回退 | 走 `switch_space_command`，经上面的修复 |
| `LAYOUTMERGE`（活动源图纸被合并到目标图纸） | 新增：写发布后若 `active_space` 从 `Paper(source)` 变为 `Paper(target)`，调用 `fit_active_space(..., false)` 框目标图纸（3D 时一并回 2D）；诊断仍是唯一 `layoutmerge.applied` |
| 纸面上的 `FIT` / `ZOOM EXTENTS`（`fit_drawing`/`fit_viewport`→`fit_active_space`） | 纸面为 3D 模式时（例如纸面上选过 3D 标准视图）回到 2D 纸面 plan |

未改变：`VIEW RESTORE`/`VPMAX`/`SCENE RESTORE` 等显式恢复已保存相机与空间的路径（按快照原样恢复，
不是切空间语义）；`cad_set_view` 绝对相机/预设（显式放置，未调用 `fit_active_space`）；`LAYOUT NEW`/
`LAYOUT COPY` 不切换活动空间。未改前端/i18n/命令 ID/schema/minor，无新诊断码，无用户可见文案改动。

## 3. 新增测试（`crates/cad-app/src/tests/drawing/paper_view.rs`，mod 注册于 `drawing/mod.rs`）

所有用例构造真实 3D 线框零件（XY 矩形 + 竖边，`document_is_3d == true`）与 A4 纸面几何，用
`Application`/`SessionState`/`ViewportId(1)` 走命令路径；纸面断言统一验证：`view_mode.kind()==TwoD`、
`camera.projection == Orthographic` 且 scale 等于
`framing_rect(paper_layout_bounds, logical_size, FIT_MARGIN)`、`camera.target/eye` 位于纸面 bounds 中心
（target.z = 0）、`eye.z` 为预期 plan 眼高、up = +Y、`view_mode == TwoD { saved: camera }`。

1. `makedrawing_from_a_3d_part_lands_on_the_2d_paper_plan`：3D 透视视图下执行 `MAKEDRAWING` →
   active_space `Paper(LayoutId(1))`、2D 纸面 plan；自动 fit 不记 `ZOOM PREVIOUS` 步；随后显式 `FIT`
   得到的相机与自动 fit 完全一致（多 1 步历史）。
2. `switch_space_from_a_3d_model_to_an_existing_sheet_enters_the_2d_paper_plan`：`SPACE Paper` 从
   模型空间 3D 视图切回已有图纸 → 2D 纸面 plan；前置断言 `SPACE MODEL` 保持当前 2D 模式。
3. `layout_set_from_a_3d_model_enters_the_2d_paper_plan`：`LAYOUT SET` 从模型空间 3D 切换 → 2D 纸面 plan。
4. `newsheet_from_a_3d_model_lands_on_the_new_sheet_in_the_2d_plan`：模型空间 3D 下 `NEWSHEET` →
   新布局为 active 且 2D 纸面 plan（含 `drawing.sheet_created`）。
5. `switch_space_from_a_3d_sheet_to_another_sheet_enters_the_target_2d_plan`：活动图纸 3D 观察下
   `SPACE Paper(第一张)` → 目标图纸 2D plan。
6. `fit_on_a_paper_sheet_from_a_3d_view_returns_to_the_2d_plan`：纸面 3D 模式下 `FIT`/`ZOOM EXTENTS`
   → 2D 纸面 plan 并记 1 步历史；`ZOOM PREVIOUS` 恢复 fit 前的 3D 纸面观察。
7. `layoutmerge_of_the_active_sheet_from_a_3d_view_lands_on_the_target_2d_plan`：活动 `Sheet2` 在 3D
   观察下 `LAYOUTMERGE Sheet2 -> Sheet1` → active 为 `Sheet1`、2D 纸面 plan 框住合并后的目标图纸；
   诊断仅 `layoutmerge.applied`。
8. `model_space_3d_fit_still_only_reframes_and_stays_a_3d_observation`（对照）：模型空间 3D `FIT`
   仍保持 `ThreeD`/透视、眼方向与 up 不变、目标为模型 bounds 中心（含 z）、saved 2D 相机不变。

## 4. 现有测试同步（旧 → 新）

**无现有测试断言需要修改**：全仓检索未发现断言“纸面空间 3D 模式下 FIT 保持 3D”或“切到 Paper 后保持
ThreeD”的用例；`view_camera/fit_in_three_d_keeps_the_direction_and_only_reframes` 与
`view_camera/fit_in_two_d_still_returns_the_plan_camera` 都在模型空间，新行为下照旧通过；
`drawing_space.rs::switch_space_fits_the_target_space_then_model_again`（默认 2D 视口）的相机/scale
断言不变；`drawing_space.rs::switch_space_to_an_unframable_layout_reports_fit_empty_and_keeps_the_camera`
仍走 `EmptyLayout` 早返回，相机不变。未放宽任何旧断言。

## 5. 主控验证命令

```bash
cargo test -p cad-app --lib paper
cargo test -p cad-app --lib fit
cargo test -p cad-app --lib drawing
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-app --all-targets --locked -- -D warnings
cargo fmt --all -- --check
# 门禁（见 AGENTS.md）：check-file-size / check-file-naming / check-architecture / check-i18n /
# check-command-docs / check-fixture-manifest 等
```

主控还会重建 debug host 并重截真实截图（`MAKEDRAWING` 于 3D 零件文档）验证纸面显示与“2D”状态。
本 lane 未运行任何 cargo 编译/测试/clippy/fmt-all/前端命令/截图。

## 6. 风险点 / 未验证边界

- 本 lane 未运行编译与测试，新测试的编译、断言值与修复后的真实行为 **NOT VERIFIED**，由主控运行
  §5 命令确认；尤其需确认 `ViewMode2d3d` 匹配与 `paper_layout_bounds` 在测试中的可访问性。
- `LAYOUTMERGE` 新增自动重框目标图纸：这是行为增强（之前合并没有 fit），若主控认为合并应保持相机，
  可去掉该段调用；现有测试不断言合并后的相机，仅新增测试覆盖新行为。
- 纸面 `fit` 在 3D 时使用 saved 2D 相机的 `eye.z` 而非当前透视 `eye.z`：当前透视 eye 在
  Front/Left 等标准视图下可能为 0（会生成退化相机），因此有意避开；这不改变 2D 纸面 fit 的原有
  `camera.eye.z` 语义。若 saved 2D 相机眼高也不可用，回退 `Camera::top_view_2d().eye.z`（1000）。
- 纸面 `EmptyLayout` 情况下 `active_space` 可切到空图纸但视图仍保留原 3D 模式（既有 `layout.fit_empty`
  语义“camera unchanged”）；这不是本次截图 bug 的场景（MAKEDRAWING 图纸总有模板几何与 viewport）。
- 非法/未知 viewport 的 fit 错误仍由 `switch_space_command` 回滚 `active_space`（fit 在取 viewport
  前失败，`view_mode` 未变）；`create_sheet` 与新增 `LAYOUTMERGE` fit 调用忽略 fit 错误（与既有
  `let _ = ...` 一致）。
- 本轮仅 cad-app 逻辑与测试、文档；未改前端/i18n/命令 ID/schema/minor/诊断码；真实 GPU 截图与其它
  载体 NOT VERIFIED。
