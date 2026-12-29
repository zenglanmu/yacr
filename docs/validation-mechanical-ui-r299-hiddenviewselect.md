# Round 299 — `DRAWVIEW ... HIDDEN` 配对复制层选择识别

状态：**NOT RUN**（本 lane 仅编辑文件，未运行 cargo test/check/build、npm test/build/tsc、截图）。

主控验证命令：

```bash
cargo test -p cad-app --lib hidden_view_selection --locked
cargo test -p cad-app --lib smart --locked
cargo test -p cad-app --lib model_items --locked
cargo test -p cad-app --lib centerline --locked
cargo test -p cad-app --lib centermark --locked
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

- 新共享模块 `crates/cad-app/src/app_drawing_view_owner.rs`：
  - `CopyLayers { visible: LayerId, hidden: Option<LayerId> }`（`owns(layer)`）。
  - `pub(crate) fn copy_layer_view(drawing, layout_row, selected) -> Option<(SupportedView, CopyLayers)>`：
    - 先调用既有 `copy_layer_viewport`（单未冻结复制层规则逐字保持；签名/行为未改），命中即返回
      `CopyLayers { visible: selected, hidden: None }`。
    - 否则要求某个受支持 viewport 未冻结的复制几何层**恰好两个**：一个 `VIEW_<dir>`、一个
      `VIEW_HIDDEN_<dir>`（方向名大小写不敏感相等；`SECTION_*`/`DETAIL_*`/两个普通 `VIEW_*`/
      命名不匹配/多于两个未冻结复制层均拒绝）。`selected` 必须未冻结且属于该配对；返回该 viewport
      的 transform/overrides 与配对层集合。
  - `is_dimension_copy_layer` 未改（`VIEW_HIDDEN_*` 以 `VIEW_` 开头，仍被其识别）；旧
    `view_layer_rotation("VIEW_HIDDEN_FRONT")` 仍为 `None`，不会把隐藏层误当旧 `VIEW_<direction>`
    旋转令牌。
- `DRAWMODELITEMS`（`app_drawing_items_model.rs`）：`selected_view_viewport` 改用
  `copy_layer_view`；投影旋转取 `CopyLayers.visible`（普通视图=选中层；HIDDEN 配对=可见的
  `VIEW_<dir>` 层）的 `view_layer_rotation`。HIDDEN 视图无 ROTATE 记录（创建时已移除可见层键，
  隐藏层也从不写入），`drawing_view_rotations` lookup 仍按选中层键；普通旋转视图行为逐字不变。
  选择跨两个 HIDDEN 层仍按既有“混合层”规则回退第一受支持视图（旧行为保持；本轮需求为选中
  任一单层）。
- `DRAWSMARTDIM`（`app_drawing_items.rs`）：
  - 单实体：`copy_layer` 的映射改用 `copy_layer_view`；选中 HIDDEN 任一层副本均按配对 viewport
    投影并按副本自身显示几何测量。
  - 两线：同层沿用旧路径；**新增**允许 HIDDEN 配对的可见层+隐藏层混选（`copy_layer_view(first)`
    的 `CopyLayers.owns(second)` 为真时共用同一 viewport，同一显示几何集合视为同一视图），走同一
    夹角/平行距离路径。普通两个不同视图层、模型+副本混合仍按既有
    `drawsmartdim.not_in_view`（含原英文文案）拒绝零写入；同层未映射仍保留原文案
    “the copy layer is not displayed by a single supported viewport”。
- `CENTERMARK`/`CENTERLINE` 纸面副本（`app_extended_edit4/paper_center.rs`）：
  `copy_selection_view` 要求所有选中行是同一受支持 viewport 拥有的复制层集合（同一单层，或同一
  HIDDEN 配对的可见+隐藏两层；`CopyLayers` 相等）；层表隐藏、普通模型行、混合模型/纸面、跨视图
  层/集合仍返回 `None`，保留 `centermark.paper_space`/`centerline.paper_space`。
  - CENTERMARK 对 HIDDEN 层上的 LINE 现在先识别视图再报既有 `centermark.unsupported`（旧规则下
    HIDDEN LINE 是 paper_space；与旧单复制层视图的 LINE 一致）。
  - CENTERMARK SLOT 的 HIDDEN 4 行选择（可见/隐藏混合）进入 `slot_shape` 判槽；HLR 只产 LINE，
    非槽选择按既有 `centermark.slot_selection` 拒绝零写入。
  - CIRCLE/ARC 的 HIDDEN 配对映射（纸面中心/半径/臂长）由合成配对 viewport 测试覆盖；真实 HIDDEN
    HLR 输出仅 LINE 因而没有 CIRCLE/ARC 副本（如实覆盖，不伪造）。
- 无新命令 ID/i18n/schema/minor/后端其它/依赖；Rust 新文案仅注释/诊断复用旧英文。
- 旧单复制层行为/错误/几何逐字不变：`copy_layer_viewport` 未改，新增规则只在旧 helper 未命中时
  处理“恰好两个且为匹配 HIDDEN 配对”的情况；其它双未冻结（非配对/不同方向/普通双视图/
  SECTION/DETAIL 混入/第三个用户层）仍拒绝。

## 文件/行数（编辑后，rustfmt 单文件格式化）

| 文件 | 行数 | 变更 |
|---|---:|---|
| `crates/cad-app/src/app_drawing_view_owner.rs` | 112 | 新增共享 owner helper/`CopyLayers` |
| `crates/cad-app/src/lib.rs` | 627 | 注册 `app_drawing_view_owner` |
| `crates/cad-app/src/app_drawing_items.rs` | 945 | DRAWSMARTDIM 单/两线选择改用 owner helper；配对两层混选允许 |
| `crates/cad-app/src/app_drawing_items_model.rs` | 857 | DRAWMODELITEMS 副本层选择/旋转取可见基层 |
| `crates/cad-app/src/app_extended_edit4/paper_center.rs` | 467 | CENTERMARK/CENTERLINE 配对层集合映射 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 798 | 注册 `hidden_view_selection` 与 helpers 模块 |
| `crates/cad-app/src/tests/drawing/hidden_view_selection.rs` | 775 | 9 个新 host 契约测试 |
| `crates/cad-app/src/tests/drawing/hidden_view_selection_helpers.rs` | 484 | 新测试共享 fixture/断言 helper |
| `AGENTS.md` | — | DRAWVIEW HIDDEN 句更新配对层选择识别与旧拒绝边界 |
| `docs/validation-mechanical-ui-r299-hiddenviewselect.md` | — | 本文件（NOT RUN） |

## 旧测试同步

- 未修改任何旧测试文件/断言（`smart_dim_copy*`、`model_items*`、`paper_center_copy`、
  `centerline*`、`centermark*`、`view_hidden` 等全部保持原样）；旧单复制层视图路径的 helper 与
  错误文案未改，预期逐字通过。
- 唯一行为变化是 HIDDEN 配对层选择从旧的“失败/回退”变为按配对 viewport 映射（本轮目标）；
  旧普通视图/歧义/混合选择断言不受影响。

## 新测试矩阵（`hidden_view_selection`）

1. `model_items_with_a_selected_hidden_pair_layer_uses_the_hidden_viewport`：真实 HIDDEN FRONT
   fixture（box mesh 4/4 + 点标记 + 一条模型 LINE(20,0,0)-(30,0,10) → 5 visible + 4 hidden
   runs）；分别选中 `VIEW_FRONT` 与 `VIEW_HIDDEN_FRONT` 副本行运行 DRAWMODELITEMS：4 行尺寸、文本
   `14.14`、纸面尺寸线/文本锚点经前端 viewport（index 1）映射、诊断 `drawing.model_items`
   “wrote 1 linear dimension(s)”、revision+1、一步 undo/redo；两隐藏层均无 rotation 记录。
2. `smart_dim_copy_lines_on_either_hidden_pair_layer_use_the_hidden_viewport`：单选可见层水平
   （10.00）、可见层对角（14.14）、隐藏层水平/竖直（10.00）副本 LINE：4 行尺寸、纸面位置在配对
   viewport 内、诊断 `drawing.smart_dimension`、副本不动、一步 undo。
3. `smart_dim_two_copy_lines_spanning_one_hidden_pair_use_one_viewport`：可见层水平线 + 隐藏层
   竖直线（夹角 90.00°，ARC 中心映射交点、半径 12mm，2 行）；可见层底线 + 隐藏层顶线（平行距离
   10.00，4 行，诊断 “measured distance 10.00 model units between two parallel lines”）；各一步
   undo。
4. `centerline_on_hidden_pair_lines_writes_one_paper_line_and_undoes_once`：同隐藏层两平行线、
   可见+隐藏混选两平行线、同可见层两平行线：均写 1 条 layer 0/Paper/draw_order 805 中线（映射后
   y=5 中线端点），revision+1、副本不动、一步 undo。
5. `centermark_on_a_hidden_pair_circle_uses_the_pair_viewport`：合成配对 viewport（层 0 冻结，
   `VIEW_FRONT`+`VIEW_HIDDEN_FRONT` 未冻结，存储平面 scale=2 → model→paper 为 /2）；隐藏层上
   CIRCLE 副本 center(40,60)/r=10 → 纸面 center(20,30)/半径 5、默认臂 0.5；写 2 条 layer 0/
   Paper/805 十字线 `(19.5,30)-(20.5,30)`、`(20,29.5)-(20,30.5)`，`centermark.applied`，一步
   undo。
6. `centermark_on_hidden_pair_lines_keeps_unsupported_and_slot_refusals`：真实 HIDDEN fixture 上
   隐藏层 LINE 单选 → `centermark.unsupported`（已识别为视图，旧几何拒绝）；可见 2 线 + 隐藏 2 线
   的 `SLOT CENTER` → `centermark.slot_selection`；均零写入。
7. `copy_layer_owner_recognizes_only_the_matching_hidden_pair`：直接断言
   `is_dimension_copy_layer("VIEW_HIDDEN_FRONT") == true` 且
   `view_layer_rotation("VIEW_HIDDEN_FRONT") == None`；单层视图；配对任一层；大小写不敏感；第三
   未冻结复制层 / 方向不匹配 / 两普通视图 / SECTION 混入 → `None`；隐藏层被冻结时可见层回退旧
   单层规则、选中冻结层 → `None`；仅 `VIEW_HIDDEN_*` 一个未冻结层保持旧单层映射。
8. `hidden_pair_and_other_double_layer_states_keep_the_old_refusals`：配对+用户第三未冻结层、
   命名不匹配配对：DRAWSMARTDIM `drawsmartdim.not_in_view`、CENTERLINE `centerline.paper_space`
   零写入；隐藏层 layer OFF：隐藏副本 DRAWSMARTDIM `not_in_view`、混合 CENTERLINE
   `paper_space`、可见层仍正常写 4 行并 undo；隐藏层被冻结：选中冻结隐藏副本
   DRAWSMARTDIM `not_in_view`。
9. `cross_view_plain_view_and_mixed_model_copy_selections_are_refused`：HIDDEN 配对 + 普通
   VIEW_RIGHT 合成 viewport：配对层+普通视图两线 DRAWSMARTDIM 拒绝（“copies from different
   views”/not_in_view）、模型+副本混合拒绝（两顺序，“mixed model and copy geometry”）；
   CENTERMARK/CENTERLINE 对跨视图与模型混选保留 `*.paper_space`；两个普通单视图
   （VIEW_FRONT+VIEW_RIGHT）两线仍拒绝（not_in_view / paper_space）；全部零写入。

## 风险点

- 本 lane 未编译/未运行测试/门禁：Rust 语法、clippy、fmt、函数签名需主控实跑确认；测试文件只
  经单文件 rustfmt（未跑 cargo fmt 全量）。
- 测试预期值依据源码推算（尤其 HIDDEN FRONT 的 5 visible/4 hidden、前端 viewport 映射后的
  纸面坐标/文本锚点与合成 viewport 的 /2 映射）；若 HLR 对新增模型 LINE 的 run 合并/可见性有
  偏差，需按实际输出调整 fixture 断言（预期几何可由 `lines_from_runs` 每 run 一段推出）。
- 新测试因 HIDDEN HLR 只输出 LINE，无法用真实 HIDDEN fixture 测 CIRCLE/ARC 的 CENTERMARK 配对
  映射；已用合成 `VIEW_FRONT`+`VIEW_HIDDEN_FRONT` 配对 viewport 的 CIRCLE 副本覆盖，且真实
  fixture 覆盖 LINE 的 unsupported/slot 保持。
- `DRAWMODELITEMS` 选中跨配对两层的多重选择仍回退第一受支持视图（旧混合层规则）；本轮仅要求/
  实现任一单层选择映射到配对 viewport，若主控要求跨两层选择也固定到配对 viewport，需要再改
  `selected_view_viewport` 的同层要求。
- `DRAWSMARTDIM`/`CENTERMARK`/`CENTERLINE` 现在把配对两层视为同一视图：跨两层混选在真实视图
  第 3/4 侧视图追加布局下同样生效（通用 helper 按 viewport `layer_overrides` 识别，不按层名
  硬编码视图序号）；旧“不同视图”拒绝只由配对方向/层集合比对保证。
- helper 仍不检查层表 `visible`（与旧规则一致）；不可见层上的选中几何由各调用点既有可见性检查
  拒绝，隐藏层 layer OFF 的可见层副本仍可按配对 viewport 映射（见测试 8）。

## 主控验证（2026-12-29）

- 主控修复：测试 glob 导入歧义（显式导入 `revision`/`viewport_transform`）；`hidden_view_selection_helpers.rs` `active_space` 借用与 `SelectionRef` collect 类型；clippy `get().is_none()`→`!contains_key()`；`cargo fmt --all`。
- 主控验证：`cad-app --lib hidden_view_selection` 9 passed、`--lib smart` 70、`--lib model_items` 64、`--lib centerline` 30、`--lib centermark` 34、`--lib view_hidden` 8、`cad-app --lib` 5718 / 3 ignored、`cad-ui-core --lib` 1667 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11127、file-size 7605、architecture 42、file-naming、command-docs 0 mismatches）全部通过；本轮无截图。
