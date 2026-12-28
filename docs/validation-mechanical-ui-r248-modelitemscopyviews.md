# 机械设计域能力复刻第 248 轮 lane 记录（`modelitemscopyviews`，2026-12-28）

分支 `solidworks/r248-modelitemscopyviews`（基于 main `d23209209`，含前 247 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / 门禁 / 截图命令，
所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与现状（读源码确认）

r242/r243 已让 `DRAWMODELITEMS` 在选中 `VIEW_*` 副本层整实体时使用该视图 viewport 的变换/裁剪区和
`DRAWVIEW` 方向旋转（`VIEW_TOP` identity；其余方向 `projection_rotation`）；r244/r247 已让
`is_dimension_copy_layer`/`copy_layer_viewport` 覆盖 `VIEW_*`/`SECTION_*`/`DETAIL_*`，并把副本层
中心标记/中心线映射到纸面。但 `DRAWMODELITEMS` 仍只认 `VIEW_*`：`view_layer_rotation` 只解析
`VIEW_` 前缀，`selected_view_viewport` 逐实体拒绝非 `VIEW_` 层并按 `VIEW_` 过滤唯一未冻结复制层。
因此选 `DETAIL_<id>`/`SECTION_<id>` 副本层上的整实体仍回退第一受支持视图，与用户选中该视图的预期不符。

本轮把 `DRAWMODELITEMS` 的复制层选择扩展到 `SECTION_*`/`DETAIL_*`：

- `view_layer_rotation`：`VIEW_TOP` identity；`VIEW_<DIR>` 保持 `projection_rotation(DIR)`；
  `SECTION_<suffix>`/`DETAIL_<suffix>`（ASCII 大小写不敏感，任意后缀）返回 identity（模型 XY 顶视）；
  其它（`VIEW_CUSTOM` 等未知 token、`DETAILMARK_*`/`CUTMARK_*`、普通层）仍返回 `None`。
- `selected_view_viewport`：层名前缀改为复用 `is_dimension_copy_layer`；唯一未冻结复制层与匹配
  改由 r244 `copy_layer_viewport` 判定（同样按 `is_dimension_copy_layer` 过滤未冻结层）。选中
  `DETAIL_*`/`SECTION_*` 时取得该 viewport 的 `model_to_paper`/`paper_bounds` 和 identity rotation。
- 后续 LINE/CIRCLE/ARC/ELLIPSE 投影、裁剪判断、模型真实测量、去重、上限、事务、诊断消息与写出均不变；
  只有投影点落在目标 detail/section viewport `paper_bounds` 内的模型项被写入。

读取到的复制层/viewport 结构：

- `DETAILVIEW` 写 `DETAIL_<id>`（边界 CIRCLE/矩形/多边形边 LINE/椭圆 + 裁剪后的模型 LINE/精确曲线
  + `DETAIL A` 标签）与 `DETAILMARK_<n>`（父视图静态边界/A 标签）；`viewports[0]` 增加
  `layer_overrides.insert(detail_layer, true)`（冻结副本层），`viewports.push` 的 detail viewport 的
  `layer_overrides` 先冻结创建前的所有层（含模型层），只让 `DETAIL_<id>` 未冻结，并显式冻结新 marker 层。
- `SECTIONVIEW` 写 `SECTION_<id>`（剖面矩形 + 剖面线 + `SECTION A-A` 标签）与 `CUTMARK_<id>`；
  `viewports[0]` 冻结 `section_layer`，`viewports[1]` 冻结创建前所有层与 `mark_layer`，只让
  `SECTION_<id>` 未冻结。`SECTION_*` 层内是剖面表示几何（矩形/剖面线 LINE），选该层任意 LINE
  整实体即可触发层→viewport 映射；`DRAWMODELITEMS` 仍只投影顶层模型源（模型图层、非复制层）的
  LINE/CIRCLE/ARC/ELLIPSE，不把 `SECTION_*` 剖面线当作模型源。
- 两个 viewport 的 `layer_overrides` 使 `is_dimension_copy_layer` 过滤后恰有唯一未冻结复制层（选中层），
  旧的“恰有一个”保守规则成立；混合/未冻结歧义/跨图纸/隐藏/普通层仍回退第一视图。

## 2. 改动文件

| 文件 | 行数 | 改动 |
|---|---|---|
| `crates/cad-app/src/app_drawing_items_model.rs` | 674 | `view_layer_rotation` 新增 `SECTION_`/`DETAIL_` identity；`selected_view_viewport` 改用 `is_dimension_copy_layer` 并复用 `copy_layer_viewport`；模块/函数注释更新。 |
| `crates/cad-app/src/tests/drawing/model_items_copy_views.rs` | 693 | 新测试文件（4 项）：rotation 扩展断言、DETAIL 副本选择、SECTION 副本选择、回退/模型/混合选择。 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 707 | 注册 `model_items_copy_views` 模块（+3 行注释/声明）。 |
| `AGENTS.md` | — | `DRAWMODELITEMS` 句补充 `SECTION_*`/`DETAIL_*` 复制层、identity 模型 XY 投影与唯一未冻结复制层规则。 |
| `docs/validation-mechanical-ui-r248-modelitemscopyviews.md` | 本文件 | 本轮 lane 记录（NOT RUN）。 |

无新命令 ID/参数/payload/schema/minor/i18n 键/插件/依赖；未触碰 998/999/989/992/954/957/900/859
边缘文件；未改既有测试断言；`DRAWSMARTDIM`、`CENTERMARK`、`CENTERLINE`、`app_extended_edit4/paper_center.rs`
未改。

## 3. 新测试矩阵（预期，待主控运行确认）

`view_layer_rotation`：

- `VIEW_TOP`、`DETAIL_1`、`SECTION_1`、`DETAIL_ABC`、`detail_12`、`section_3` → `Some(identity)`。
- `VIEW_CUSTOM`、`DETAILMARK_1`、`CUTMARK_1`、`DETAIL`、`0` → `None`。
- 既有 `VIEW_*` 方向断言未改，仍由旧 `model_items_projection.rs` 覆盖。

DETAIL 副本选择（fixture：外矩形 100×60、内矩形 10×10（70..80,35..45）、横线 y=45；
`DETAILVIEW 75 40 18` 生成 `DETAIL_<id>` 与 viewport[1]；选 `DETAIL_*` 上的 LINE 副本）：

- 预置：2 个 viewport；viewport[0] 冻结 `DETAIL_*`，viewport[1] 不冻结 `DETAIL_*` 且冻结模型层 0。
- 选中结果：仅内矩形 4 条模型线在 detail viewport 裁剪区（模型 XY identity 投影、按 detail
  `model_to_paper` 缩放适配），写出 **16 objects**（4 线 × 4 实体），4 个文本均为 `10.00`，
  全部写出点在 viewport[1].paper_bounds 内、位于父视图裁剪区右侧；内矩形底边尺寸线与文本锚点按
  viewport[1] 精确匹配；诊断 `drawing.model_items`、`wrote 4 linear dimension(s)`、`visible model lines`；
  单事务（实体数 +16、revision +1）。
- 无选择 baseline（viewport[0] 覆盖整个模型）：9 条模型线（外矩形 4 + 内矩形 4 + 横线 1）→
  **36 objects**；文本 9 个：`10.00`×4、`100.00`×3（外矩形上下边 + 横线）、`60.00`×2；
  诊断 `wrote 9 linear dimension(s)`。

SECTION 副本选择（fixture：盒体 display mesh 0..100×0..60×0..40 + 外矩形 4 线 + 模型线 y=120；
`SECTIONVIEW 0 30 100 30` 生成 `SECTION_<id>` 与 viewport[1]；选 `SECTION_*` 上的 LINE 副本）：

- 预置：2 个 viewport；viewport[0] 冻结 `SECTION_*`，viewport[1] 不冻结 `SECTION_*` 且冻结模型层 0。
- 选中结果：section viewport 变换按剖视范围 (0..100)×(0..40) 拟合右侧纸面带；位于视口内的 4 条
  外矩形模型线写出 **16 objects**，文本 `100.00`×2、`60.00`×2；y=120 模型线两端投影落在
  viewport[1].paper_bounds 之外被跳过；全部写出点在 viewport[1].paper_bounds 内；底边 (0,0)-(100,0)
  的尺寸线与文本锚点按 viewport[1] identity 模型 XY 投影精确匹配；诊断 `wrote 4 linear dimension(s)`；
  实体数 +16、revision +1。
- 无选择 baseline（viewport[0] 拟合完整模型范围含 y=120）：5 条模型线 → **20 objects**；
  文本 5 个：`100.00`×3、`60.00`×2；诊断 `wrote 5 linear dimension(s)`。
- 决策说明：`SECTION_*` 层内是剖面矩形/剖面线表示几何，不是顶层模型投影副本；但选该层 LINE 整实体
  仍映射到 section viewport 并按模型 XY 投影顶层模型源，与 r247 接受 `SECTION_*`/`DETAIL_*` 副本层
  一致；测试覆盖该映射且不把剖面线当模型源。

回退/旧行为：

- 选中顶层模型实体（layer 0）或无选择 → 第一受支持视图，结果与 baseline 逐行相同（36 objects）。
- `DETAIL_*` 副本与模型实体混合选择 → 回退第一视图，结果与 baseline 相同。
- 旧 `model_items_view.rs`/`model_items_projection.rs` 的 `VIEW_TOP`/`VIEW_FRONT`/`STANDARD`/
  手动 `VIEW_CUSTOM`/跨图纸/混合层/block 成员断言未改；`model_items_after_view.rs` 等模型源可见性
  测试未改。

## 4. 主控验证命令（NOT RUN；由主控在工作树运行）

```text
cargo test -p cad-app --lib model_items --locked
cargo test -p cad-app --lib drawing --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

本轮 lane 未运行以上任何命令，也未运行 `npm test`/`npm run build`/截图；未新增前端/i18n。

## 5. 边界与风险点

- `view_layer_rotation` 对任意 `SECTION_*`/`DETAIL_*` 后缀（含空后缀）返回 identity；但无匹配
  viewport 或未冻结/歧义选择仍由 `copy_layer_viewport` 拒绝并回退第一视图，不会误映射。
- `selected_view_viewport` 复用 `copy_layer_viewport` 后与 `DRAWSMARTDIM`/`CENTERMARK`/`CENTERLINE`
  的复制层判定完全一致（`is_dimension_copy_layer` + 唯一未冻结复制层 + Supported viewport）。
- DETAIL/SECTION 选择只按模型 XY 投影顶层模型几何，不读取副本自身几何作为测量源；`DRAWMODELITEMS`
  语义仍是“从模型源生成尺寸”，副本层只决定目标 viewport 的变换/裁剪区/方向。
- 本 lane 的预期对象数/坐标基于源码 transforms 推导，尚未经运行验证；若主控运行发现 fixture 细节
  （例如 `fit_transform` 的 0.9 边距导致裁剪边界端点归属）与推导不一致，应以实际运行结果为准并
  精确调整 fixture 或断言，不放宽行为断言。

## 主控验证（2026-12-29）

- `cargo fmt --all` 格式化 `model_items_copy_views.rs`；`cargo check -p cad-app --all-targets --locked` 通过。
- 主控验证：`cad-app --lib model_items` 40 passed、`--lib drawing` 2784、`cad-app --lib` 5450 / 3 ignored、`cad-ui-core --lib` 1612 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11097、file-size 7496、architecture 42）通过；旧 `model_items_view.rs`/`model_items_projection.rs`/`model_items_after_view.rs` 断言未改且通过。
