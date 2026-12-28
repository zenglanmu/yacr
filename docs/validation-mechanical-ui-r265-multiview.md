# 机械设计域能力复刻第 265 轮 lane 记录（`multiview`，2026-12-28）

分支 `solidworks/r265-multiview`（基于 main `dc3b1d7e7`，含前 264 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / tsc /
门禁 / 截图命令，所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与实现

`DRAWVIEW <direction>` 不再把一张图纸限制为「top + 1 个侧视图」：首个 `DRAWVIEW` 仍写
`VIEW_TOP` + `VIEW_<direction>` 两个复制层与 2 个 viewport（布局、几何、`SCALE`、`ROTATE`、
诊断消息与既有测试逐字不变）。已有 `VIEW_TOP` 且所有 viewport 都是 `DRAWVIEW` 投影视图时，
再调用**不同方向**的 `DRAWVIEW` 会追加：

- 一个 `VIEW_<direction>` 复制层与对应的纸面 viewport（只投影顶层模型源，不写也不重写
  `VIEW_TOP` 副本）；最多 3 个侧视图（top + 3 side，共最多 4 个 viewport）。
- 追加后的确定性纸面布局：`projected_view_clips(region, views)` 复用
  `DRAWVIEW STANDARD` 的左列 top/front 带；3 个 viewport 时右侧为第一侧视图整高带，
  4 个 viewport 时右列按竖向中点与 8 mm（A4，随图纸缩放）gutter 拆成上/下两带：
  A4 精确为 `((30,118)-(150,190))`、`((30,60)-(150,110))`、
  `((160,129)-(277,190))`、`((160,60)-(277,121))`。
- 追加时既有投影 viewport 按原 `SCALE` 因子重新 fit 到各自新带（由旧
  `model_to_paper` 对角元反推原 scale），新 viewport 使用本次 `SCALE`。
- `ROTATE <deg>` 只旋转本次新 `VIEW_<direction>` 副本（绕旋转前投影包围盒中心），新
  viewport 按旋转后包围盒 fit；旋转记录写入
  `Application::drawing_view_rotations`，键为 `(document, layout, VIEW_<direction>)`，
  持久化表 `tables/drawing-view-rotations.json`（minor 99）沿用。
- `layer_overrides`：旧 viewport 追加冻结新层（`true`），新 viewport 冻结所有既有层
  （含普通模型层与旧复制层），仅自己的复制层未冻结；因此每个 viewport 仍满足
  「唯一未冻结复制层」，`DRAWMODELITEMS`/`DRAWSMARTDIM`/`CENTERMARK`/`CENTERLINE`
  的 `copy_layer_viewport` 与 `selected_view_viewport` 对新视图继续工作，无需改动下游
  查找逻辑（逐 viewport 扫描，新 viewport 的自身层是唯一未冻结复制层）。
- 同一方向重复（含 `DRAWVIEW TOP`）按旧消息 `drawing.view_exists` 拒绝；第 4 个侧视图按
  `drawing.view_limit`（`this build supports at most three projected side views per sheet`）
  拒绝；`DRAWVIEW STANDARD` 保持旧 3 视图与 `viewports.len() >= 2` 时旧
  `drawing.view_limit` 拒绝；`SECTIONVIEW`/`DETAILVIEW` 的 viewport 限制不变（已有额外
  视图时继续按各自旧限制拒绝）。
- 追加层同步在其它图纸的 viewport 冻结（`freeze_layers_in_other_layouts`），一次事务 /
  一步撤销，诊断码仍为 `drawing.view_created`。

## 2. 文件清单

- `crates/cad-app/src/app_drawing_view.rs`：`draw_view` 在 `viewports.len() >= 2` 时识别
  `DRAWVIEW` 投影布局并委托 `draw_view_more`；非投影布局保持旧 `drawing.view_limit`；
  `bounds_of` 提升为 `pub(crate)`；首调后续逻辑/文案未改。
- `crates/cad-app/src/app_drawing_view_more.rs`（新）：投影布局识别、追加层/实体投影、
  `ROTATE`、旧 viewport 按原缩放重 fit、新带布局、overrides、事务/撤销、诊断。
- `crates/cad-app/src/app_drawing_sheet/frame.rs` + `app_drawing_sheet.rs`：新增并导出
  `projected_view_clips(region, views)`（3/4 视图的确定性带）。
- `crates/cad-app/src/lib.rs`：注册 `app_drawing_view_more`。
- `crates/cad-app/src/tests/drawing/drawview_multiple.rs`（新）+ `tests/drawing/mod.rs`
  注册：多视图布局/层/overrides/重复/上限/undo、第二侧视图的
  `DRAWMODELITEMS`/`DRAWSMARTDIM` 选择、追加侧视图的 `ROTATE`。
- `crates/cad-app/tests/drawing_projected_view.rs`：旧 `a_second_projected_view_is_refused_by_name`
  （FRONT 后 RIGHT 期望 `drawing.view_limit`）改为
  `a_duplicate_projected_direction_is_refused_by_name`（FRONT 后再次 FRONT 期望
  `drawing.view_exists`；不同方向第二次调用现在成功）。
- `AGENTS.md`：DRAWVIEW 约定补充多视图规则。
- `docs/validation-mechanical-ui-r265-multiview.md`：本文件。

## 3. 测试矩阵（新增 `drawview_multiple.rs`）

1. `second_and_third_side_views_share_the_sheet_without_duplicating_top`
   - `MAKEDRAWING` 后 `DRAWVIEW FRONT`、`RIGHT`、`ISO`：4 个 viewport；
     `VIEW_TOP` 仅一层且副本数不因后续调用增加；`VIEW_FRONT`/`VIEW_RIGHT`/`VIEW_ISO`
     各层存在且对象数等于各次 `DRAWVIEW` 返回对象数；4 带 A4 坐标精确且互不重叠、都在
     图纸内；每个 viewport 只有自身复制层未冻结（其它 3 个复制层冻结、模型层冻结）；
     重复 `RIGHT` 与 `TOP` 为 `drawing.view_exists` 且不写；第 4 个方向 `LEFT` 为
     `drawing.view_limit`（新文案）；`STANDARD` 保持旧 `drawing.view_limit`；
     逐步 undo 回退 ISO→RIGHT→FRONT（viewport 4→3→2→1，层/副本移除）。
2. `second_view_is_selectable_for_model_items_and_smart_dim`
   - X/Y/Z 三轴模型线 fixture；`FRONT` + `RIGHT` 后选 `VIEW_RIGHT` 上长度 60 的副本：
     `DRAWMODELITEMS` 走右视图 viewport（文本 60.00/20.00，不含顶视 100.00，全部纸面
     点在 viewport 2 内）；`DRAWSMARTDIM` 选中同一副本按副本几何写 `60.00`（4 对象、
     `measured 60.00`、viewport 2 内）。
3. `rotate_on_a_later_side_view_rotates_only_that_layer`
   - `FRONT` 后 `DRAWVIEW RIGHT ROTATE 90`：`VIEW_TOP`/`VIEW_FRONT` 副本几何与 id 不变；
     `VIEW_RIGHT` 两条副本按 (0,10) 中心精确旋转；rotation map 只含
     `(doc, layout, VIEW_RIGHT) → (90, (0,10))`；新 viewport 使用 3 视图带并按旋转后
     包围盒 (-10,-20)-(10,40) fit。

## 4. 主控验证命令（NOT RUN）

```text
cargo test -p cad-app --lib drawview
cargo test -p cad-app --lib model_items
cargo test -p cad-app --test drawing_projected_view
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-architecture.py
```

以上均 **NOT RUN**（lane 未运行）。主控运行后在此节回填实际结果。

## 5. 风险点 / 边界

- 首调（1 个 viewport）路径未改；但追加时既有投影 viewport 的 `clip`/`model_to_paper`
  会按新带布局重排并保留原 scale，旧 `ROTATE` 记录不变（后续 undo/redo 由完整
  `layout_patch` 恢复）。
- `DRAWVIEW` 投影布局识别要求所有 viewport 的唯一未冻结复制层以 `VIEW_` 开头；带
  `SECTION_*`/`DETAIL_*` viewport、导入 viewport 或手动 viewport 的图纸仍按旧
  `drawing.view_limit` 拒绝。
- `STANDARD` 在已有额外视图时仍使用旧 `view_limit` 文案（仅表示 STANDARD 自身不接受
  追加，未改成新多视图文案）；`SECTIONVIEW`/`DETAILVIEW` 既有 viewport 限制未改。
- 实际 `projection_rotation` 没有 `TOP` 方向（`DRAWVIEW TOP` 在进入布局判断前仍按
  `drawing.view_unsupported` 拒绝）；同方向重复只由已支持的 `VIEW_<direction>` 层存在
  触发 `drawing.view_exists`。`DRAWVIEW STANDARD` 生成的三视图布局满足投影布局条件，
  之后可再追加一个不同方向到 4 个 viewport；再调用 `DRAWVIEW STANDARD` 仍按旧
  `drawing.view_limit` 拒绝。
- 不新增命令 ID / 参数 / schema / `.ymodel` minor / i18n / 前端按钮；View Palette 既有
  `DRAWVIEW <direction>` 按钮可重复点击不同方向。未运行任何验证，未声称 cargo/clippy/
  fmt/门禁通过。

## 主控验证修正（2026-12-29）

- 修复 `drawview_multiple.rs` 变量遮蔽编译错误（外层 `bounds` → `all_bounds`、内层 `rect`）；clippy `unnecessary_get_then_check` → `!contains_key`；`cargo fmt --all` 格式化 `app_drawing_view_more.rs`/`drawview_multiple.rs`/`drawing_projected_view.rs`。
- 主控验证：`cad-app --lib drawview` 75 passed、`cad-app --lib model_items` 63、`cad-app --test drawing_projected_view` 9、`cad-app --lib` 5519 / 3 ignored、`cad-ui-core --lib` 1622 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11106、file-size 7515、architecture 42）通过。
