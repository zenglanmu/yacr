# Round 301 — `DRAWVIEW ... HIDDEN` 支持 `ROTATE <deg>`

状态：**NOT RUN**（本 lane 仅编辑文件；未运行 cargo test/check/build、npm test/build/tsc、截图）。

主控验证命令：

```bash
cargo test -p cad-app --lib hidden_view_rotation --locked
cargo test -p cad-app --lib view_hidden --locked
cargo test -p cad-app --lib drawview --locked
cargo test -p cad-app --lib hidden_view_selection --locked
cargo check -p cad-app --all-targets --locked
# 10-crate clippy + fmt
cargo fmt --all -- --check
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
# 门禁
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 实现摘要

### (A) 语法/拒绝

- 解析器未改（无新命令 ID/i18n/schema/minor/依赖）：`cad-ui-core` 的
  `drawview_argument` 仍接受 `<DIRECTION> [SCALE <factor>] [ROTATE <deg>] [HIDDEN]`
  （`SCALE`/`ROTATE` 任意顺序各至多一次、`HIDDEN` 任意位置至多一次）；重复
  `ROTATE`/非法数值继续按旧 `drawing.view_argument`/`drawing.view_rotate` 拒绝。
- `crates/cad-app/src/app_drawing_view_hlr.rs::hidden_argument_error` 去掉
  `ROTATE` 拒绝分支：现在只对 `HIDDEN` + 非正交方向
  （`STANDARD`/`ISO`/`DIMETRIC`/`TRIMETRIC`）返回 `drawing.view_hidden`；
  `FRONT`/`RIGHT`/`LEFT`/`BACK`/`BOTTOM` + `HIDDEN` + `ROTATE` 进入正常路径。
- `STANDARD` 拒绝顺序保持旧行为：`HIDDEN` 先按 `drawing.view_hidden`；不带
  `HIDDEN` 的 `ROTATE`（含 `0`）按 `drawing.view_rotate`。
- 非有限 `ROTATE` 仍由 `app_drawing_view.rs` 的有限性检查按
  `drawing.view_rotate` 拒绝（`HIDDEN` 也一样），零写入。
- 未知方向 `HIDDEN`/`ROTATE` 仍先走旧 `drawing.view_unsupported`。
- `ROTATE 0` 在 `app_drawing_view.rs` 仍被 `filter(|angle| *angle != 0.0)` 归一成
  `None`，因此 HIDDEN 与省略 `ROTATE` 完全等价（几何/诊断/记录）。

### (B) 两层旋转/fit/记录

- 新 helper `crates/cad-app/src/app_drawing_view_hlr_rotation.rs::rotate_hidden_copies`：
  - 输入为本次 HIDDEN 方向视图全部复制行（`VIEW_<dir>` visible + `VIEW_HIDDEN_<dir>`
    hidden，含所有 LINE 副本；两个空层时按 `drawing.view_empty` 拒绝）。
  - 用 `app_drawing_view::bounds_of` 计算**旋转前两层合并**包围盒，中心
    `((min.x+max.x)/2, (min.y+max.y)/2)`。
  - 复用与普通 `DRAWVIEW ROTATE` 完全相同的纸面旋转矩阵公式（`cos/sin`，平移到
    中心再移回），对两层的每个复制实体调用
    `cad_db::transform_geometry`；保持 `layer`/`space`/`id`/`object.id`/
    `draw_order`/`type_key`/`revision`，隐藏层 `linetype` 字段与 `DASHED` 行不变。
  - 返回 `(degrees, (center_x, center_y))`；`None` 时不动任何几何。
- `app_drawing_view_hlr.rs` 的 first/more 两条路径都在 `side_entities` 之后、计算
  新 viewport bounds 之前调用 helper：
  - first：`viewports[1]` 以旋转后的两层合并 bounds 调用既有
    `fit_transform_scaled(..., scale)` 重新 fit；`VIEW_TOP` 与左 viewport 不变。
  - more：已有的每个 viewport 仍按旧 `projected_view_layer_ids` +
    `refit_existing_viewport` 重 fit 到新分带（既有 HIDDEN 配对按两层合并 bounds）；
    新 viewport 以旋转后的两层合并 bounds fit 本次 `scale`；4 侧上限与已有视图
    overrides/冻结逻辑不变。
- 旋转记录在 `publish_candidate_with_linetypes` 成功后写入
  `Application::drawing_view_rotations`，键为
  `(document_id, layout_id, visible_layer)`（`VIEW_<dir>`，不是隐藏层），值为
  `(degrees, combined_pre_rotation_center)`；隐藏层不单独存记录。
  - `app_drawing_items_model.rs` 的 r299 配对选择已返回 `CopyLayers.visible`
    作为 lookup 键，因此选中可见层/隐藏层/两层多选时 `DRAWMODELITEMS` 都应用同一
    记录（与普通 ROTATE 的 `rotate_view_point`/`rotate_view_vector` 同公式）。
  - `DRAWSMARTDIM` 副本路径与 `CENTERMARK`/`CENTERLINE` 只经 viewport 映射已旋转的
    显示几何，不依赖 rotation map（读实际确认，无代码改动）。
- 清除路径沿用旧规则：
  - first/more 在层 id 固定后先 `remove` 该 visible 层键；`ROTATE 0`/未给旋转不再
    插入（重画无旋转/0 会清掉旧记录）；`STANDARD` 仍清理其三个层键；
  - HLR 预算/空输入在层 id/记录清理之前按旧 `drawing.view_hlr_budget`/
    `drawing.view_empty` 拒绝，不写任何记录/实体/层/viewport；
  - 非有限/非正交等拒绝零写入。
- 诊断：普通无 HIDDEN 路径逐字不变；HIDDEN 仍输出 `drawing.view_hidden_created`，
  未旋转文案逐字不变；旋转时仅在旧文案末尾追加
  `; VIEW_<dir>/VIEW_HIDDEN_<dir> rotated <deg> deg about their combined projected bounds centre`。
  `ROTATE 0`/未给无后缀。

## 文件/行数（编辑后，单文件 rustfmt --edition 2021）

| 文件 | 行数 | 变更 |
|---|---:|---|
| `crates/cad-app/src/app_drawing_view_hlr.rs` | 914 | `hidden_argument_error` 去掉 ROTATE 拒绝；first/more 调用两层旋转 helper、成功后写 visible 键记录、旋转诊断后缀 |
| `crates/cad-app/src/app_drawing_view.rs` | 962 | 文档注释更新；hidden 校验调用新签名；向 hidden 路径传归一的 `rotate_angle` |
| `crates/cad-app/src/app_drawing_view_hlr_rotation.rs` | 46 | 新 helper：两层合并包围盒中心/精确几何旋转 |
| `crates/cad-app/src/lib.rs` | 628 | 注册新 helper 模块 |
| `crates/cad-app/src/tests/drawing/view_hidden.rs` | 736 | 旧 HIDDEN+ROTATE 拒绝断言按新事实改为成功；测试名同步 |
| `crates/cad-app/src/tests/drawing/hidden_view_rotation.rs` | 997 | 新 host 测试（11 个） |
| `crates/cad-app/src/tests/drawing/hidden_view_rotation_records.rs` | 379 | 新 helper 中心契约、记录清除与快照重开测试（3 个） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 812 | 注册两个新测试模块 |
| `AGENTS.md` | — | DRAWVIEW HIDDEN 句：支持 ROTATE（两层绕合并中心/两层 fit/记录 visible 键），STANDARD/ISO/DIMETRIC/TRIMETRIC 仍拒绝 HIDDEN，STANDARD 仍拒绝 ROTATE |
| `docs/validation-mechanical-ui-r301-hiddenrotate.md` | — | 本文件（NOT RUN） |

## 旧测试同步（逐个旧 → 新）

只修改了一个旧测试文件中的 HIDDEN+ROTATE 拒绝断言：

1. `view_hidden.rs::hidden_scale_changes_only_the_new_side_viewport_and_rotate_is_refused`
   → 重命名为 `hidden_scale_changes_only_the_new_side_viewport_and_rotate_is_accepted`
   - 旧：对 `FRONT HIDDEN` 的 `Some(90.0)` 和 `Some(0.0)` 都断言
     `run_hidden(...).unwrap_err()` 且错误含 `drawing.view_hidden`、`assert_zero_write`
     （revision/层数/viewport 数不变）。
   - 新：每个角度用独立 app 调用 `run_hidden(..., Some(90.0))`/`Some(0.0)` 成功；
     断言诊断码仍 `drawing.view_hidden_created`、`VIEW_FRONT` 与
     `VIEW_HIDDEN_FRONT` 均创建；检查 visible 层键的旋转记录：
     `Some(90.0)` → `Some((90.0, (5.0, 5.0)))`（该 fixture 的 box 合并包围盒中心），
     `Some(0.0)` → `None`。
   - 该测试其余旧断言不变：`SCALE` 2 只把 `viewports[1]` 的
     `model_to_paper` 缩放一半、top viewport 不受影响；
     `STANDARD`/`ISO`/`DIMETRIC`/`TRIMETRIC` + `HIDDEN` 仍拒绝
     `drawing.view_hidden` 且 `assert_zero_write`；`SIDE` 仍
     `drawing.view_unsupported` 且零写入。为拒绝循环新建干净的 app，保证零写入断言
     与原意一致（不再复用已成功创建视图的 app）。
2. 未改任何旧无 HIDDEN 的 `DRAWVIEW ... ROTATE` 测试/断言
   （`view_rotate.rs`、`drawview_multiple.rs`、`drawview_five.rs`、
   `model_items_rotated*` 等保持原样）。
3. 未改 `hidden_view_selection.rs`/`hidden_view_pair_model_items.rs`/
   `hidden_view_linetype.rs` 的旧断言（未旋转 HIDDEN 不写记录、配对选择、
   DASHED 行等继续按旧预期）。

## 新测试矩阵

### `hidden_view_rotation`（11 个）

1. `hidden_front_rotate_90_spins_both_layers_about_combined_bounds_and_refits_the_viewport`：
   参考未旋转 HIDDEN FRONT（5 visible + 4 hidden rows，含 box mesh 与模型 LINE）；
   ROTATE 90 后逐行断言两层全部实体绕合并包围盒中心 `(15,5)` 精确旋转，id/layer/
   space/draw_order/type_key/object id 保持、hidden 层 `DASHED` 引用仍在且线型行
   仅 1 条；`VIEW_TOP` 与参考逐行相等；visible 层键记录
   `(90,(15,5))`、hidden 层无记录；viewport index1 矩阵等于按旋转后合并 bounds 的
   `fit_transform_scaled`、clip 不变、全部旋转副本点映射落在 clip 内；一步 undo
   移除两层/第二 viewport，redo 恢复同记录。
2. `hidden_rotate_30_and_45_transform_every_pair_copy_exactly`：FRONT 30°（中心
   `(15,5)`）与 RIGHT 45°（中心 `(5,5)`）各自与参考未旋转运行逐行比较两层旋转
   端点、记录、viewport fit/clip、`VIEW_TOP` 不变。
3. `hidden_rotate_with_scale_keeps_the_copies_and_scales_only_the_side_viewport`：
   `SCALE 1` 与 `SCALE 2` 的 `ROTATE 30`：… 三层复制实体逐行相等（SCALE 不改
   几何），记录中心同为 `(30,(15,5))`，side viewport 矩阵两轴各减半、top viewport
   不变。
4. `hidden_rotate_zero_is_identical_to_an_omitted_rotation`：`Some(0.0)` 与 `None`
   诊断文案/code/objects、三层实体、两个 viewport 矩阵/clip 全等；两者均无旋转
   记录。
5. `hidden_rotated_model_items_project_through_the_visible_layer_record`：旋转 90
   的 HIDDEN 视图分别选择 visible 层、hidden 层、两层各一个 LINE 副本多选；
   `DRAWMODELITEMS` 均写 1 个 4 行线性尺寸、文本 `14.14`（真实模型长度不变）、
   尺寸线/文本锚点按记录与配对 viewport 映射到旋转后位置（并与未旋转位置不同）、
   落在 clip 内；revision/entity count 一步增量、undo/redo 各一次。
6. `centerline_on_rotated_hidden_pair_copies_still_maps_the_pair_viewport`：在旋转 90
   的 HIDDEN pair 上选一个 visible 水平副本 + 一个 hidden 水平副本，`CENTERLINE`
   写一条 layer 0/Paper(layout)/draw_order 805 纸面线，端点等于该 viewport 映射的
   旋转后中线 `(10,-5)-(20,-5)`；隐藏副本本身不动。
7. `appending_a_second_rotated_hidden_view_keeps_earlier_geometry_and_refits_every_band`：
   先 FRONT HIDDEN ROTATE 30 再 RIGHT HIDDEN ROTATE 45；先前两层实体逐行不变；
   两条记录各自 `(30,(15,5))`/`(45,(5,5))`；3 个 viewport 的 clip 等于
   `projected_view_clips(region,3)`、矩阵各自按对应层的合并/单层 bounds 与新 band
   重 fit；两层 pair 与新层在旧/新 viewport 的冻结关系正确。
8. `plain_and_hidden_views_append_each_other_without_losing_rotations`：
   (a) 旋转 HIDDEN FRONT 90 后追加普通 `DRAWVIEW RIGHT`：旧层不动、旧记录保留、
   普通层无记录、诊断 `drawing.view_created`、无 `VIEW_HIDDEN_RIGHT`；
   (b) 普通 `DRAWVIEW FRONT` 后追加 RIGHT HIDDEN ROTATE 45：普通层不动、新记录
   `(45,(5,5))`、`VIEW_HIDDEN_RIGHT` 存在、共 3 个 viewport。
9. `four_rotated_hidden_side_views_fit_and_the_fifth_is_refused`：FRONT 10/RIGHT 20/
   BACK 30/LEFT 40 四个 HIDDEN 侧视图成功并各记录对应合并中心（含 BACK `(-15,5)`、
   LEFT `(-5,5)`），共 5 个 viewport；第五个 `BOTTOM` 按 `drawing.view_limit`
   拒绝且 revision/层数/viewport 数不变；重复 FRONT 按 `drawing.view_exists` 拒绝。
10. `hidden_rotate_refusals_and_invalid_angles_leave_no_write`：`STANDARD`/`ISO`/
    `DIMETRIC`/`TRIMETRIC` + `HIDDEN`（带/不带 ROTATE）均 `drawing.view_hidden` 且
    零写入/无记录；`STANDARD` 不带 HIDDEN + `ROTATE 0` 仍 `drawing.view_rotate`；
    `FRONT HIDDEN` + NaN/+∞/−∞ 仍 `drawing.view_rotate` 零写入；`SIDE` + ROTATE 仍
    `drawing.view_unsupported`。
11. `hidden_rotate_keeps_hlr_budget_and_empty_refusals_before_rotation`：仅 Point 的
    源 + HIDDEN ROTATE 30 仍 `drawing.view_empty`；2001 条 LINE 仍
    `drawing.view_hlr_budget`（`2001 edge segments`）；两者零写入/无记录。

### `hidden_view_rotation_records`（3 个）

1. `hidden_rotation_helper_uses_the_combined_visible_hidden_bounds_centre`：直接
   调用 helper；visible LINE `(0,0)-(10,0)`（层 1、draw_order 1000）与 hidden LINE
   `(20,0)-(30,10)`（层 2、draw_order 900）的合并包围盒中心 `(15,5)`（visible 自身
   中心 `(5,0)`/hidden 自身中心 `(25,5)` 均不同），ROTATE 90 后精确断言两线段端点、
   layer/draw_order/type_key 保持；`None` 返回 `None` 且实体系列完全不变。
2. `redrawing_a_hidden_view_without_rotation_clears_the_stale_record`：对 redraw
   `None` 和 `Some(0.0)` 两轮，先创建 FRONT HIDDEN ROTATE 90 记录
   `(90,(15,5))`，undo 后在下次分配将成为 visible 层的 id 预置 stale 记录
   `(45,(1,2))`，无旋转重画后 stale 键被移除、重画出的 visible 层即该新键且无
   记录、hidden 层无记录（undo 遗留的旧层 id 记录按既有 ordinary ROTATE 语义保留，
   不参与新视图查找）；随后
   `DRAWMODELITEMS` 选中 VIEW_FRONT 副本输出按未旋转投影的尺寸线/`14.14` 文本。
3. `rotated_hidden_view_record_and_pair_geometry_survive_snapshot_reinstall`：
   HostController 中 MAKEDRAWING + FRONT HIDDEN ROTATE 90；快照
   `tables/drawing-view-rotations.json` 一行
   `{layout, layer: visible_layer, degrees:90, center:[15,5]}`；保存前
   `DRAWMODELITEMS`（选 hidden 层副本）输出含 `14.14`；安装到新 HostController
   后记录回到同 visible 键 `(90,(15,5))`、两层旋转几何与保存前逐行相等、hidden
   层 `DASHED` 引用仍在、两个 viewport 矩阵/clip 与保存前相等、重开后选 hidden 层
   副本的 `DRAWMODELITEMS` 输出与保存前逐元素相等。

## 解析器/命令文档

- 无新命令 ID/schema/minor/i18n/依赖；`cad-ui-core` 解析代码未改。重复
  `ROTATE`/非法参数仍按旧 `drawing.view_argument`/`drawing.view_rotate` 拒绝；
  该解析层不在 `cad-app` host 测试范围内（由既有 `cad-ui-core` 测试/门禁覆盖）。
- `docs/compatibility.md` 与 `docs/mechanical-command-target.md` 由主控更新，本 lane
  未改。

## 风险点

- 本 lane **NOT RUN**：未编译、未跑测试、未跑 clippy/fmt 门禁；所有新测试预期
  （尤其是 FRONT/RIGHT/BACK/LEFT 合并中心 `(15,5)/(5,5)/(-15,5)/(-5,5)`、HIDDEN
  行数 5/4、旋转后 CENTERLINE 端点 `(10,-5)-(20,-5)`、`ROTATE 0` 诊断逐字、
  快照后 `DRAWMODELITEMS` 输出逐元素相等）系按源码推导，需主控实跑确认。
- `bounds_of` 对 LINE 是精确端点，对 SPLINE 等是控制多边形保守盒；当前 HIDDEN
  输出全部是 LINE（HLR runs 转线段），因此两层合并中心按线段端点计算。
- 实际 HLR 中 hidden 层通常是 visible 包围盒的子集，命令级 fixture 的两层合并中心
  与 visible 自身中心可能相同；合并中心区别于单层中心由
  `hidden_rotation_helper_uses_the_combined_visible_hidden_bounds_centre` 直接测试。
- 旋转记录 map 与历史 undo/redo 的同步维持既有 ordinary ROTATE 语义（map 不随 undo
  回滚；redo 使用同层 id；层 id 分配器单调、undo 不回收 id；重画时清理新层键）；
  本 lane 未新增 map 的历史回滚逻辑。
- 测试文件 `hidden_view_rotation.rs` 为 997 行，已贴近 1000 行上限；主控如继续在
  该文件追加断言需先拆分。

## 主控验证（2026-12-29）

- 主控修复：测试 glob 导入歧义（显式导入 `revision`/`viewport_transform`）；`view_hidden.rs` ROTATE 0/90 记录断言（ROTATE 0 不写记录）；`hidden_view_rotation_records.rs` 快照重开比较忽略运行时 `draw_order`（快照解码恒 0）并 clone `SpaceId`；ui-core `command_normalization` 旧 HIDDEN+ROTATE 拒绝用例改为接受（STANDARD/ISO/DIMETRIC/TRIMETRIC HIDDEN 仍拒绝）；clippy 未使用变量；`cargo fmt --all`。
- 主控验证：`cad-app --lib hidden_view_rotation` 14 passed、`--lib view_hidden` 8、`--lib drawview` 84、`--lib hidden_view_selection` 9、`cad-app --lib` 5738 / 3 ignored、`cad-ui-core --lib` 1667 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11127、file-size 7610、architecture 42、file-naming、command-docs 0 mismatches）全部通过；本轮无截图。
