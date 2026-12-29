# Round 298 — `DRAWVIEW <orthographic> ... HIDDEN`

状态：**NOT RUN**（本 lane 仅编辑文件，未运行 cargo test/check/build、npm test/build/tsc、截图）。
主控验证命令：

```bash
cargo test -p cad-app --lib view_hidden --locked
cargo test -p cad-app --lib drawview --locked
cargo test -p cad-app --lib make2d --locked
cargo test -p cad-ui-core --lib drawview --locked
cargo check -p cad-app --all-targets --locked
# 10-crate clippy + fmt
cargo fmt --all -- --check
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
# 前端（语法/测试改动）
(cd apps/desktop-ui && npm test && npm run build)
# 门禁
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 实现摘要

- 语法：`DRAWVIEW <FRONT|RIGHT|LEFT|BACK|BOTTOM> [SCALE <factor>] [ROTATE <deg>] [HIDDEN]`；
  `HIDDEN` 大小写不敏感、独立 token、与 `SCALE` 任意顺序、至多一次（UI 语法与 ui-core
  `drawview_argument` 均同步；旧无 `HIDDEN` 文本错误消息/派发逐字保持不变）。
  - `HIDDEN` + `STANDARD`/`ISO`/`DIMETRIC`/`TRIMETRIC` → `drawing.view_hidden`（"hidden lines apply to
    orthographic projected views (FRONT, RIGHT, LEFT, BACK, BOTTOM) only"），零写入。
  - `HIDDEN` + `ROTATE`（含 `ROTATE 0`）→ `drawing.view_hidden`（"DRAWVIEW HIDDEN does not take
    ROTATE; hidden-line views are not rotated in this build"），零写入；不写旋转记录。
  - 未知方向仍按旧 `drawing.view_unsupported`；重复/畸形 `HIDDEN` token 按 `drawing.view_argument`。
  - `DrawingViewInput` 新增 `hidden: bool`；32 个旧 Rust 测试/仓库 struct literal 仅补
    `hidden: false`，未改任何旧断言；ui-core 构造点传解析结果。
- HLR 数据流（新 `crates/cad-app/src/app_drawing_view_hlr.rs`）：
  - `ViewAxes::from_direction` + `app_make2d::geom::collect_filtered`（新增过滤入口；`MAKE2D` 原
    `collect` 仍委托 `|_| true`，行为不动）只收集顶层模型源（`is_model_source_layer`，排除
    `VIEW_`/`SECTION_`/`DETAIL_`/`DETAILMARK_`/`CUTMARK_` 复制层；已生成的隐藏层不会作为源）。
  - `hlr::classify(&edges, &axes, &triangles, extent, true, noop progress, || false)`；输出
    `visible`/`hidden` runs 转为 `SemanticGeometry::Line`（两点、`z=0`、跳过零长/非有限）；
    可见写 `VIEW_<dir>`（draw_order `1000+i`），隐藏写 `VIEW_HIDDEN_<dir>`（`900+i`）。
  - 首个 HIDDEN 视图仍按旧精确路径生成 `VIEW_TOP`（`view_source_entities_with_stats` +
    `project_geometry` identity）并照旧追加 body 诊断；后续追加 HIDDEN 只写新层/视口。
  - 视口/覆盖：首个视图沿用旧两带布局；追加沿用 `projected_view_clips` 分带/重 fit/4 侧上限。
    HIDDEN viewport 的 `layer_overrides` 让 `VIEW_<dir>` 与 `VIEW_HIDDEN_<dir>` 均未冻结、冻结
    其余全部复制层；其它 viewport 冻结新隐藏层；新普通/隐藏 viewport 均冻结既有隐藏层。
    `app_drawing_view_more` 的 projected-layout/refit helper 支持“可见+配对隐藏”两未冻结层。
  - 诊断：成功为 `drawing.view_hidden_created`（英文含 direction、`visible N`、`hidden N` 和层名）；
    旧无 HIDDEN 路径继续 `drawing.view_created`/旧文案。
  - 预算（同步命令，无进度通道）：`MAX_HIDDEN_EDGES=2000`、`MAX_HIDDEN_TRIANGLES=4000`、
    `MAX_HIDDEN_PAIRS=1000000`（edges×triangles）、`MAX_HIDDEN_SEGMENTS=5000`（visible+hidden）；
    超过按 `drawing.view_hlr_budget` 拒绝且零写入，不截断；空投影/无可用几何按
    `drawing.view_empty` 拒绝且零写入。
  - 隐藏层线型：仅当图纸已有大小写不敏感 `DASHED` 线型行时引用其线型名，否则保持默认
    `Continuous`（不创建/不伪造线型行；隐藏层由 `VIEW_HIDDEN_` 层名标识）。渲染虚线的真实
    线型取决于图纸已有线型表，本命令不保证视觉虚线。
  - 序列化沿用现有实体/层/布局行（无新表/minor）；一步 undo。
- 前端：`argument-bom-grammar.ts` DRAWVIEW 谓词接受独立 `HIDDEN`（任意位置、至多一次）；
  非正交/ROTATE 组合保持语法接受、交主机拒绝（与 STANDARD ROTATE 同策略）。
- 无新命令 ID/schema/minor/i18n 键（保持 11127）/后端其它/依赖。

## 文件/行数（编辑后）

| 文件 | 行数 | 变更 |
|---|---:|---|
| `crates/cad-app/src/app_drawing_view_hlr.rs` | 855 | 新增 HIDDEN HLR/层/视口/预算/诊断/提交 |
| `crates/cad-app/src/app_drawing_view.rs` | 963 | `DrawingViewInput.hidden` 与 HIDDEN 分支/拒绝 |
| `crates/cad-app/src/app_drawing_view_more.rs` | 386 | 配对层 helper/refit 可见；文档 |
| `crates/cad-app/src/app_make2d/geom.rs` | 509 | `collect_filtered`；`collect` 行为不变 |
| `crates/cad-app/src/app_make2d.rs` | 177 | `hlr` 可见性 `pub(crate)` |
| `crates/cad-app/src/lib.rs` | 626 | 注册 `app_drawing_view_hlr` |
| `crates/cad-app/src/command_payload/command_payload_types.rs` | 648 | DrawingView payload 文档 |
| `crates/cad-app/src/tests/drawing/view_hidden.rs` | 583 | 新增 8 个 host 契约测试 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 792 | 注册 `view_hidden` |
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs` | 925 | DRAWVIEW 解析 HIDDEN 与 payload |
| `crates/cad-ui-core/src/session/tests/tests_commands/command_vocabulary/command_normalization_covers_every_variant.rs` | 749 | 新 HIDDEN 解析/主机拒绝测试 |
| `apps/desktop-ui/src/commands/argument-bom-grammar.ts` | 687 | DRAWVIEW 谓词 HIDDEN |
| `apps/desktop-ui/test/argument-bom.test.ts` | 583 | HIDDEN 接受/拒绝矩阵 |
| 32 个旧 Rust 测试/helper 文件 | — | 仅补 `DrawingViewInput { hidden: false }` |
| `AGENTS.md` | — | DRAWVIEW HIDDEN 子集/拒绝/预算/无 ROTATE/无关联更新 |
| `docs/validation-mechanical-ui-r298-viewhlr.md` | — | 本文件（NOT RUN） |

## 新测试矩阵（`view_hidden`）

1. `front_hidden_creates_visible_and_hidden_layers_with_paired_overrides`：可见 4/隐藏 4 LINE、
   两层层名/默认 `Continuous`/draw_order、视口两层未冻结+其它冻结、revision+1、一步 undo/redo。
2. `drawview_front_without_hidden_keeps_the_historical_copy_rows_and_diagnostic`：旧路径复制行
   2、旧精确诊断文案、无隐藏层、旧 overrides。
3. `appending_a_hidden_view_refits_the_old_viewports_and_freezes_the_new_layers`：普通 FRONT 后
   追加 RIGHT HIDDEN，3 viewport 分带、重 fit、旧视口冻结新两层、新视口只放两层、诊断。
4. `appending_a_plain_view_after_a_hidden_view_keeps_both_pairs_visible`：HIDDEN 后追加普通视图，
   projected-layout/refit 支持成对层，新视口冻结既有隐藏层。
5. `hidden_scale_changes_only_the_new_side_viewport_and_rotate_is_refused`：SCALE 2 只缩新侧
   viewport；ROTATE 0/90、STANDARD/ISO/DIMETRIC/TRIMETRIC HIDDEN 均 `drawing.view_hidden` 零写入；
   未知方向保持 `drawing.view_unsupported`。
6. `hidden_zero_occlusion_degenerate_empty_and_budget_are_explicit`：无三角形全可见；
   边端视退化→`drawing.view_empty`；仅 Point→`drawing.view_empty`；2001 边→
   `drawing.view_hlr_budget`，全部零写入。
7. `hidden_directions_match_the_projected_axes_and_layer_names`：FRONT/RIGHT/LEFT/BACK/BOTTOM
   各自层名/轴线纸面坐标（FRONT/RIGHT (0,0)-(10,10)、LEFT/BACK (-10,0)-(0,10)、
   BOTTOM (0,-10)-(10,0)）与 4/4 行。
8. `hidden_views_survive_snapshot_and_reinstall`：snapshot/install 后两层 4/4 LINE、2 视口、
   配对 overrides 保留。

旧测试同步：32 个文件仅补 `hidden: false` 字面量；旧断言未放宽。ui-core/前端旧 DRAWVIEW
测试输入/期望不变；新增 HIDDEN 用例。

## 风险点

- 本 lane 未编译/未运行测试：Rust/TS 语法、clippy、门禁需主控实际跑。
- HLR 为显示三角面片采样（继承 MAKE2D 精度/边界与 `MAX_SAMPLES=1024`），非解析 B-rep HLR；
  Body3d 以 display mesh 参与，首个 VIEW_TOP 仍走精确边路径，故一个文件内可能同时出现两种来源。
- 同步 HLR 预算仅以 edges/triangles/pairs/segments 计；`collect` 本身对源实体/曲线采样是线性的，
  大图纸仍可能先做一次收集后被预算拒绝。
- 隐藏层默认 `Continuous`（图纸无线型行时）；若产品要求始终显示虚线，需要另增 DASHED 线型表
  写入/撤销路径（本轮不做，也未伪造 linetype 名）。
- `DRAWMODELITEMS`/中心标记等既有“唯一未冻结复制层”的副本选择路径遇到 HIDDEN 两未冻结层会
  按旧规则视为歧义/不可映射；未扩展其 HIDDEN 视图选择语义（本轮范围外）。

## 主控验证（2026-12-29）

- 主控修复：`view_hidden.rs` 测试局部变量 `sheet` 遮蔽 `sheet()` 函数（改用 `layout`）；clippy `&entity.geometry`→`entity.geometry`；`cargo fmt --all` 格式化 4 个文件。
- 主控验证：`cad-app --lib view_hidden` 8 passed、`--lib drawview` 83、`--lib make2d` 9、`cad-ui-core --lib drawview` 4、`cad-app --lib` 5709 / 3 ignored、`cad-ui-core --lib` 1667 / 1 ignored、10-crate clippy、fmt、`npm test` 6853 / 0 failed、`npm run build` OK、门禁（i18n 11127、file-size 7602、architecture 42、file-naming、command-docs 0 mismatches）全部通过；本轮无截图。
