# 机械设计域能力复刻第 241 轮 lane 记录（`modelitemsafterview`，2026-12-28）

分支 `solidworks/r241-modelitemsafterview`（基于 main `011ebec79`）。本文件是子智能体 lane 的实现与
测试设计记录；**本轮 lane 未运行任何 cargo / npm / 门禁 / 截图命令，所有验证均为 NOT RUN**，由主控在
工作树运行后回填结果。

## 1. 根因

`DRAWVIEW`（`crates/cad-app/src/app_drawing_view.rs`）为纸面隔离把所有非 `VIEW_TOP` 图层
（包括模型图层 0）写进 `layout.viewports[0].layer_overrides` 并置 `true`，使纸面只显示顶部视图副本。
`first_supported_view` 同时返回 viewport 投影变换与该 `layer_overrides` 冻结表，三条模型源路径却把
冻结表当成模型几何可见性：

- `app_drawing_items_model.rs` 旧 193 行：`if frozen.get(&entity.layer)... { continue; }`；
- `app_drawing_items.rs` 旧 272 行（单实体 `DRAWSMARTDIM`）：
  `if !layer_visible || frozen.get(&entity.layer)... { return Err(not_in_view); }`；
- `app_drawing_items.rs` 旧 654 行（两线角度/平行路径）：同样的 `!layer_visible || frozen...`。

因此在已有额外投影视图（`DRAWVIEW FRONT/RIGHT/...` 产生 2 个 viewport）的图纸上，模型图层 0 被顶部
viewport 冻结，`DRAWMODELITEMS` 跳过全部模型 LINE/CIRCLE/ARC/ELLIPSE（可能落到 `drawitem.nothing`），
`DRAWSMARTDIM` 误报 `drawsmartdim.not_in_view`。

## 2. 修复点（逐行）

| 文件 | 行（改后） | 改动 |
|---|---|---|
| `crates/cad-app/src/app_drawing_items.rs` | 30–35 | `SupportedView` / `first_supported_view` 文档注明 freeze map 只控纸面显示，不决定模型源可见性；返回 tuple 签名保留。 |
| 同上 | 176–180 | `draw_smart_dim` 文档：选中行必须是可见的非复制模型层，viewport 冻结不影响模型源。 |
| 同上 | 242 | 单实体路径 `let (viewport, _) = first_supported_view(...)`。 |
| 同上 | 273–283 | 可见性判断改为 `!layer_visible || !is_model_source_layer(&drawing, entity.layer)`；错误码/文案保持 `drawsmartdim.not_in_view`。 |
| 同上 | 611 | 角度/平行路径 `let (viewport, _) = first_supported_view(...)`。 |
| 同上 | 657–667 | 两线逐条可见性判断同样改为 `!layer_visible || !is_model_source_layer(&drawing, entity.layer)`。 |
| `crates/cad-app/src/app_drawing_items_model.rs` | 13–23 | 模块文档：模型源可见性 = 图层表可见性 + `is_model_source_layer`；viewport `layer_overrides` 仅纸面显示。 |
| 同上 | 153 | `let (viewport, _) = first_supported_view(...)`。 |
| 同上 | 189–195 | 删除 `if frozen.get(&entity.layer)... { continue; }`；保留 `visible_layers` 与 `is_model_source_layer` 过滤。 |
| `AGENTS.md` | 355–360 | `DRAWMODELITEMS`/`DRAWSMARTDIM` 句补充：模型源可见性只看模型图层可见性与非复制层，不受视口 `layer_overrides` 冻结影响。 |

不变项：`DRAWVIEW`（`app_drawing_view.rs`）继续写 `layer_overrides` 冻结非顶部图层，纸面显示行为不变；
`app_drawing_sheet` 默认 viewport、`DETAILVIEW`/`SECTIONVIEW` 的 layer_overrides 不变；
`first_supported_view` 返回类型未改，仅调用处忽略第二项；无新命令 ID/schema/`FORMAT_MINOR`/i18n/插件/依赖；
权限、空间、模型源类型、`MODEL_ITEM_CAP = 64`、去重、投影、`drawitem.*`/`drawsmartdim.*` 诊断文案均未改。

说明：`DRAWSMARTDIM` 此前没有 `is_model_source_layer` 检查（只有 `DRAWMODELITEMS` 有）。移除 frozen 条件后，
若不同时加该检查，选中 `VIEW_*` 复制层上的 Model 空间副本会被错误接受（此前只是被 frozen 副作用挡住）。
本轮按 lane 契约里“模型源可见性 = 层可见性 + `is_model_source_layer`”把该过滤补到 `DRAWSMARTDIM` 的
单实体路径和两线路径，拒绝码沿用 `drawsmartdim.not_in_view`，既有错误文案不变。

## 3. 回归测试矩阵

### 新增 `crates/cad-app/src/tests/drawing/model_items_after_view.rs`（375 行，注册于 `tests/drawing/mod.rs`）

夹具：模型 LINE 10 `(0,0,0)-(100,0,0)`、LINE 11 `(0,0,0)-(100,60,0)`、CIRCLE 12 center `(50,30,0)` r5
（+Z）、ARC 13 center `(20,50,0)` r8（+Z，0..π/2）；`MAKEDRAWING` A4 后执行 `DRAWVIEW FRONT`。

1. `model_items_and_smart_dim_after_drawview_front_keep_frozen_model_layer_sources`
   - 前置断言：`layout.viewports[0].layer_overrides.get(&LayerId(0)) == Some(&true)` 且
     `layer(0).visible == true`（证明修复前会被 frozen 误判）；`viewports.len() == 2`。
   - `DRAWMODELITEMS` 成功：`objects.len() == 12`（LINE 10 四项 + LINE 11 四项 + CIRCLE 两项 + ARC 两项）、
     entity count +12、revision +1；纸面文本含 `100.00`、`116.62`、`Ø10.00`、`R8.00`；诊断
     `drawing.model_items` 且消息含 `wrote 4 dimension(s)` / `visible model geometry`。
   - `DRAWSMARTDIM` 选 LINE 10：成功、4 实体（尺寸线/两刻度/文本）、entity count +4、诊断
     `drawing.smart_dimension`、消息含 `measured 100.00`。
   - `DRAWSMARTDIM` 选 CIRCLE 12：成功、2 实体、entity count +2、消息含 `diameter 10.00`。
   - `DRAWSMARTDIM` 选 ARC 13：成功、2 实体、entity count +2、消息含 `radius 8.00`。
   - `DRAWSMARTDIM` 选 `[10, 11]` 两线角度：成功、2 实体（ARC+TEXT）、entity count +2、消息含
     `angle 30.96 degrees`、纸面文本含 `30.96°`（不再误报 `drawsmartdim.not_in_view`）。
2. `model_items_and_smart_dim_after_drawview_keep_hidden_and_copy_layers_excluded`
   - 前置同样断言 DRAWVIEW 冻结模型层；模型层 0 可见 LINE 10，隐藏层 1（`visible=false`）放 CIRCLE 20；
     `DRAWVIEW FRONT` 后：
   - `DRAWMODELITEMS` 只写 LINE 10 的 4 个实体，纸面出现 `100.00`、不出现 `Ø10.00`（隐藏层仍生效）。
   - `DRAWSMARTDIM` 选隐藏层 CIRCLE 20：拒绝 `drawsmartdim.not_in_view`。
   - `DRAWSMARTDIM` 选 `VIEW_TOP` 图层上的复制 LINE：拒绝 `drawsmartdim.not_in_view`（非顶层模型源）。

### 既有测试同步（只同步旧“viewport 冻结即不可见”断言，隐藏层断言逐字保留）

| 文件 / 测试 | 同步内容 |
|---|---|
| `model_items_curves.rs::model_items_skips_circles_on_hidden_layers_and_keeps_viewport_frozen_layers`（原 `...hidden_and_frozen_layers`） | 隐藏层半段不变（4 实体、无 Ø10.00）；viewport 冻结半段改为 6 实体（line 4 + circle 2）、entity count +6、纸面含 `Ø10.00`。 |
| `smart_dim.rs::smart_dim_refuses_an_arc_on_a_hidden_layer_and_keeps_a_viewport_frozen_layer`（原 `...hidden_or_frozen_layer`） | 隐藏层半段不变；冻结半段改为成功 2 实体、文本 `R20.00`。 |
| `smart_dim.rs::smart_dim_refuses_a_circle_on_a_hidden_layer_and_keeps_a_viewport_frozen_layer`（原 `...hidden_or_frozen_layer`） | 隐藏层半段不变；冻结半段改为成功 2 实体、文本 `Ø40.00`。 |
| `smart_dim_ellipse.rs::smart_dim_refuses_an_ellipse_on_a_hidden_layer_and_keeps_a_viewport_frozen_layer`（原 `...hidden_or_frozen_layer`） | 隐藏层半段不变；冻结半段改为成功并 `check_major_dimension(..., "Ø60.00")`。 |
| `smart_dim_parallel.rs::smart_dim_parallel_refuses_lines_on_a_hidden_layer_and_keeps_a_viewport_frozen_layer`（原 `...hidden_or_frozen_layers`） | 隐藏层半段不变；冻结半段改为成功、4 实体线性距离 `10.00`（`assert_linear_dimension` + 文本）。 |
| `smart_dim_angle.rs::smart_dim_angle_refuses_lines_on_a_hidden_layer_and_keeps_a_viewport_frozen_layer`（原 `...hidden_or_frozen_layers`） | 隐藏层半段不变；冻结半段改为成功、2 实体、消息含 `angle 26.57 degrees`、文本 `26.57°`。 |

未改：`model_items.rs`、`model_items_filter.rs`、`model_items_curves.rs` 其它断言、`smart_dim*` 其它断言、
`tests/drawing/mod.rs` 既有行（仅追加 3 行新模块注释+注册）、`sheet_view_region.rs`、`view_*` 测试。
`first_supported_view` 签名未变，无其它调用者需同步（全仓 grep 仅 `app_drawing_items.rs` 两处与
`app_drawing_items_model.rs` 一处）。

## 4. 行数

| 文件 | 改后行数 |
|---|---|
| `crates/cad-app/src/app_drawing_items.rs` | **756**（原 748） |
| `crates/cad-app/src/app_drawing_items_model.rs` | **559**（原 559，净 0） |
| `crates/cad-app/src/tests/drawing/model_items_after_view.rs` | 新增 **375** |
| `crates/cad-app/src/tests/drawing/mod.rs` | **687**（原 684） |
| `crates/cad-app/src/tests/drawing/model_items_curves.rs` | **859**（原 858） |
| `crates/cad-app/src/tests/drawing/smart_dim.rs` | **802**（原 806） |
| `crates/cad-app/src/tests/drawing/smart_dim_ellipse.rs` | **578**（原 572） |
| `crates/cad-app/src/tests/drawing/smart_dim_parallel.rs` | **651**（原 649） |
| `crates/cad-app/src/tests/drawing/smart_dim_angle.rs` | **761**（原 756） |
| `docs/validation-mechanical-ui-r241-modelitemsafterview.md` | 新增（本文件） |

未触碰：`app_drawing_detail.rs`（998）、`argument-commands.ts`（999）、
`mechanical-help-center.test.ts`（989）、`mechanical-hole.test.ts`（992）、`app_drawing_symbols.rs`（954）。
全部代码/测试文件 ≤1000 行。

## 5. 主控验证命令（NOT RUN）

```bash
cd /home/zenglanmu/sources/rust/yacr-worktrees/r241-modelitemsafterview
$HOME/.cargo/bin/cargo test -p cad-app --lib model_items --locked
$HOME/.cargo/bin/cargo test -p cad-app --lib draw_smart --locked
$HOME/.cargo/bin/cargo test -p cad-app --lib drawing --locked
$HOME/.cargo/bin/cargo check -p cad-app --all-targets --locked
# clippy（10 crate 门禁，按 AGENTS.md 全量命令）
$HOME/.cargo/bin/cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
$HOME/.cargo/bin/cargo fmt --all -- --check
python3 scripts/check-architecture.py
python3 scripts/check-file-size.py
```

补充建议命令（覆盖新增与同步测试）：

```bash
cargo test -p cad-app --lib model_items_after_view --locked
cargo test -p cad-app --lib model_items_curves --locked
cargo test -p cad-app --lib smart_dim --locked
```

以上全部 **NOT RUN**：本 lane 只编辑文件，未运行 cargo test/build/check、npm test/build/tsc、截图或门禁。

## 6. 风险点

1. 新增 `DRAWSMARTDIM` 的 `is_model_source_layer` 过滤改变了“选中 VIEW_* 复制层模型行”的旧行为（旧行为
   在无冻结的默认视口下会接受）：这是 lane 契约要求的模型源规则，回归测试覆盖 `VIEW_TOP` 复制 LINE 被拒。
2. 既有 6 个测试的 frozen 半段语义被有意反转（隐藏层仍拒、viewport 冻结不再拒）；若主控在全仓 grep 到
   其它依赖 frozen 拒绝对 `DRAWSMARTDIM`/`DRAWMODELITEMS` 的断言需同步。
3. 新回归测试 A 依赖 `DRAWVIEW FRONT` 的两带布局（左带 30..150、右带 160..277）与自动 fit；如果后续轮次
   改动 `two_band_split`/`fit_transform` 布局，测试前置断言（仅冻结层）不受影响，但几何投影包络与纸面文本
   仍应保持成立。
4. `DRAWVIEW` 行为未改，纸面仍通过 `layer_overrides` 冻结模型层（前置断言固定这一点）；若未来有人“顺手”
   清掉这些 overrides，前置断言会显式失败，提醒纸面显示隔离已被破坏。

## 主控验证修正（2026-12-28）

- 新测试 `model_items_after_view.rs` `select()` 的 `.collect()` 类型推断歧义 → 改为 `.collect::<Vec<_>>()`；`cargo fmt --all`。
- 主控验证：`cargo check -p cad-app --all-targets --locked` 通过；`cad-app --lib model_items` 23 passed、`--lib smart_dim` 42、`--lib drawing` 2744、`--lib` 5410 / 3 ignored；`cad-ui-core --lib` 1612 / 1 ignored；10-crate clippy、fmt、`npm test` 6761、门禁（i18n 11097、file-size 7489、architecture 42）通过。
