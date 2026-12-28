# 机械设计域能力复刻第 246 轮 lane 记录（`smartdimcopyangle`，2026-12-28）

分支 `solidworks/r246-smartdimcopyangle`（基于 main `73017f8c5`，含前 245 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo / npm / 门禁 / 截图命令，
所有验证均为 NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与现状（读源码确认）

r244 已让 `DRAWSMARTDIM` 对单选的副本几何（`VIEW_*`/`SECTION_*`/`DETAIL_*` 层，`SpaceId::Model`）
改用 `copy_layer_viewport` 命中该层的唯一未冻结复制几何 viewport 并测量副本显示几何，但两选
（`refs.len() == 2`）仍走 `draw_smart_angle_dim` 的“两条模型 LINE”旧路径：`entity.space == Model`
通过后 `is_model_source_layer` 对副本层返回 false，两条副本 LINE 仍被 `drawsmartdim.not_in_view` 拒绝。

本轮让两选在**两条 LINE 都在同一个活动图纸复制视图层**且命中同一受支持 viewport 时复用既有
角度/平行距离逻辑，数值基于副本显示/投影后几何；两条模型 LINE 仍走第一视图 identity（逐字不变）；
模型+副本混合、两条不同复制层/不同视图拒绝零写入；两选仍只接受 LINE。无新命令 ID / payload /
schema / minor / i18n 键 / 插件 / 依赖。

### 读取到的事实

- `app_drawing_items.rs`：`is_dimension_copy_layer`（`VIEW_`/`SECTION_`/`DETAIL_` 前缀，ASCII
  大小写不敏感）与 `copy_layer_viewport(drawing, layout_row, selected) -> Option<SupportedView>`
  （所选层未冻结且该 viewport 唯一未冻结的复制几何层 = 所选层，仅 `ViewportState::Supported`）。
- `draw_smart_dim`：`refs.len() == 2` → `draw_smart_angle_dim`；`refs.len() > 2` 仍
  `drawsmartdim.one_entity`（消息保持原“two model LINEs for an angle”子串，旧测试断言不变）。
- `draw_smart_angle_dim` 旧流程：`first_supported_view` → 逐 ref 校验（doc/instance/missing/
  `space == Model` → `not_model` / `Line` 否则 `angle_lines` / 层可见且模型源层否则 `not_in_view`）
  → `viewport.model_to_paper` 两端点 → `inside`（`outside_view`）→ 纸面长度非退化（`degenerate`）
  → `plan_parallel_line_dimension(model_lines, viewport)`（平行→`draw_smart_parallel_dim`）否则
  `paper_angle(lines)` 写 arc+text。
- `parallel_dimension.rs`：对两条 3D 端点算平行/垂直距离 `distance = |cross(u1, b2-a1)|`，纸面尺寸线
  端点经传入 viewport `model_to_paper` 布置；诊断
  `measured distance {:.2} model units between two parallel lines`。
- `smart_dim_copy.rs` 旧测试 8：Paper 行单选 → `not_model`；两条 `VIEW_FRONT` 副本 LINE（X 长 100、
  Z 长 20）→ 原 `not_in_view`。
- `smart_dim_angle.rs`：两线模型角度/平行/退化/隐藏层/混合 non-LINE/paper 行/选择拒绝断言。
- i18n `drawing.item.smart_dimension.hint`：r244 末尾有“两线夹角仍须选择两条模型 LINE”（zh）/
  “the two-line angle still requires two model LINEs”（en），其余子句被 `ui-copy-clean-batch4.test.ts`
  正则断言逐字匹配。

## 2. 实现（`crates/cad-app/src/app_drawing_items.rs`）

`draw_smart_angle_dim` 改为两阶段：

1. **逐 ref 校验与分类**（顺序保持 doc → instance/sub_element → missing → 分类 → space → 几何类型
   → 层可见性）：
   - `copy_layer: Option<LayerId>`：实体层存在且 `is_dimension_copy_layer(name) &&
     !is_model_source_layer(drawing, layer)`（与 r244 单实体副本分类相同）→ `Some(layer)`，否则 `None`。
   - 非副本（`copy_layer == None`）且 `entity.space != Model` → `drawsmartdim.not_model`（Paper 行旧拒绝保持）。
   - 非 `SemanticGeometry::Line` → `drawsmartdim.angle_lines`（错误码不变，消息改为
     “DRAWSMARTDIM needs two LINEs for an angle or parallel distance dimension: two model LINEs or
     two copies on the same view layer”）。
   - 层表 `visible == false` → `drawsmartdim.not_in_view`；模型行还要求 `is_model_source_layer`
     （旧拒绝保持），副本行跳过模型源层校验（仍要求层可见）。
2. **共享 viewport 判定**：
   - `(None, None)`：沿用 `first_supported_view(layout_row)`（在逐 ref 校验前仍先做 `drawing.no_view`
     检查，保持旧错误优先级）→ 两条模型 LINE 逐字旧行为。
   - `(Some(a), Some(b)) && a == b`：`copy_layer_viewport(&drawing, layout_row, a)`；命中用该
     viewport，未命中（层被所有 viewport 冻结/歧义/无受支持 viewport）→ `drawsmartdim.not_in_view`
     （“the copy layer is not displayed by a single supported viewport”）。
   - 其余（模型+副本、两条不同副本层）→ `drawsmartdim.not_in_view`（“mixed model and copy geometry,
     or copies from different views, are not dimensioned together”），不写入。
3. **投影与测量**（复用既有逻辑，`rows` 逐条 `viewport.model_to_paper`）：
   - `inside` 用所选 viewport 的 `paper_bounds`，越界 → `outside_view`；
   - 纸面长度非有限/≤1e-9 → `degenerate`；
   - `plan_parallel_line_dimension(model_lines[0], model_lines[1], viewport)`：对副本端点
     （`DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW` 副本为压平后的二维模型坐标）算平行性/垂直距离；
     平行 → 既有 `draw_smart_parallel_dim`（4 实体、诊断 `measured distance ...`）；
     否则 `paper_angle(lines)` 按纸面坐标写 ARC + `{:.2}°` TEXT（2 实体、诊断
     `measured angle {:.2} degrees`）。
   - 事务/撤销/对象/诊断 code（`drawing.smart_dimension`）与旧路径相同；任何 `Err` 之前不创建
     candidate、不 apply，零写入。

值语义：
- 角度：`viewport.model_to_paper` 后的纸面直线夹角（视口统一缩放，正交仿射保持平行/夹角；模型线仍按
  第一视图 identity 的纸面坐标，与旧行为一致）。
- 平行距离：副本几何（投影后、z=0）的垂直距离；模型线仍为真实 3D 模型距离（旧行为）。
- 两选仍只接受 LINE；非 LINE（含副本上的 CIRCLE/ARC/ELLIPSE）→ `drawsmartdim.angle_lines`。

## 3. 文案与文档

- `crates/cad-ui-core/i18n/{zh-CN,en}.json` 的 `drawing.item.smart_dimension.hint` 末尾句改为：
  同一视图图层上的两条副本 LINE 也按该 viewport 写夹角/平行距离（数值取副本几何），模型+副本混合或
  不同视图图层被拒绝。原有全部正则断言子串逐字保留；键数不变 11097。
- `AGENTS.md` DRAWSMARTDIM 段补充两线副本支持与混合/不同视图拒绝。
- 本文件（NOT RUN）。`docs/compatibility.md`/`docs/mechanical-command-target.md` 由主控写。
- 无新命令 ID/schema/minor/i18n 键/插件/依赖；无前端代码改动。

## 4. 测试

### 旧测试同步（逐个 旧→新）

| 测试文件 | 测试 | 旧断言 | 新断言 |
|---|---|---|---|
| `crates/cad-app/src/tests/drawing/smart_dim_copy.rs` | `paper_rows_and_two_copy_lines_keep_the_existing_refusals` → 重命名 `paper_rows_keep_the_existing_refusals_and_two_copy_lines_are_dimensioned` | Paper 行 → `drawsmartdim.not_model` 零写入；两条 `VIEW_FRONT` 副本 LINE（X 100 + Z 20）→ `drawsmartdim.not_in_view` 零写入 | Paper 行断言逐字保留（`not_model`，零写入）；两条 `VIEW_FRONT` 副本 LINE（前视图中 X 水平 + Z 竖直 → 90°）→ 成功：2 objects（arc+text）、revision+1、entity_count+2、纸面文本 `90.00°`、诊断 `drawing.smart_dimension` 且消息含 `measured angle 90.00 degrees`、写出实体在 viewport[1] 内、Undo 恢复 entity_count。`assert_inside_viewport` 增加 `Arc` 采样（中心 + 弧上 9 点） |

未改动的旧断言：`smart_dim_angle.rs` 全部（两线模型角度/平行/退化/隐藏层/混合 non-LINE 的
`drawsmartdim.angle_lines` 仅断言错误码；paper 行 `not_model`；`refs.len()>2` 消息仍含
`two model LINEs for an angle`）、`smart_dim_parallel.rs`、`smart_dim.rs`、
`smart_dim_ellipse.rs`、`model_items_after_view.rs`、`sheet_view_region.rs`；i18n 正则断言原句保留、
未修改旧断言。

### 新增测试（`crates/cad-app/src/tests/drawing/smart_dim_copy_angle.rs`，已注册 `tests/drawing/mod.rs`）

| 测试 | fixture / 断言 |
|---|---|
| `two_front_copy_lines_use_the_front_viewport_for_angle` | `model_lines()`（X 100、Y 60、Z 20）；MAKEDRAWING + DRAWVIEW FRONT；选 `VIEW_FRONT` 副本 `(-50,10)-(50,10)` 与 `(0,0)-(0,20)` → 2 objects、revision+1、entity_count+2、文本 `90.00°`、诊断含 `measured angle 90.00 degrees`、ARC 圆心 = viewport[1].model_to_paper((0,10,0)) 且半径 12、写出实体落在 viewport[1]、Undo 恢复 |
| `two_front_parallel_copy_lines_use_the_front_viewport` | 两条模型 X 线 z=10 与 z=30；FRONT 副本为 y=10 与 y=30 两条水平线（距离 20）→ 4 objects、revision+1、entity_count+4、文本 `20.00`、诊断含 `measured distance 20.00 model units between two parallel lines`、viewport[1] 内、Undo 恢复 |
| `mixed_model_and_copy_lines_are_refused` | 模型 X 线 + `VIEW_FRONT` X 副本，正反两种选择顺序 → `drawsmartdim.not_in_view` 且消息含 `mixed model and copy geometry`，revision/entity_count 不变（零写入） |
| `two_copy_lines_from_different_view_layers_are_refused` | `VIEW_TOP` X 副本 + `VIEW_FRONT` X 副本 → `drawsmartdim.not_in_view` 且消息含 `copies from different views`，零写入 |
| `two_detail_copy_lines_use_the_detail_viewport_for_angle` | `detail_model()` 小方框两条边 (70,35)-(80,35) 与 (80,35)-(80,45)；DETAILVIEW 后选 `DETAIL_*` 层两条副本 → 2 objects、文本 `90.00°`、诊断 `measured angle 90.00 degrees`、viewport[1] 内、Undo 恢复 |

说明：角度/平行数值、对象数、文本与坐标均按源码公式手工推导（如 FRONT 投影 `(x,y,z)→(x,z)`、
FRONT viewport fit 比例 `min(117/100,130/20)*0.9`、平行距离 `|30-10|=20`），需主控实际运行确认。

## 5. 行数

- `crates/cad-app/src/app_drawing_items.rs`：898 行（≤1000）。
- `crates/cad-app/src/tests/drawing/smart_dim_copy.rs`：745 行（≤1000）。
- `crates/cad-app/src/tests/drawing/smart_dim_copy_angle.rs`：新建 443 行（≤1000）。
- `crates/cad-app/src/tests/drawing/mod.rs`：703 行（≤1000）。
- 未触碰 998/999/989/992/954/859 边缘文件。

## 6. 主控验证命令（NOT RUN，待主控运行）

```bash
cargo test -p cad-app --lib smart_dim --locked
cargo test -p cad-app --lib drawing --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-architecture.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 7. 风险点 / 证据边界

- 本轮 lane **NOT RUN**：全部断言、坐标、文本与对象数均按源码手工推导，需主控运行确认。
- 只读源码确认的借用：`default_viewport` 在判定前即 `first_supported_view(layout_row).map(|(transform, _)| transform)`
  取走拥有所有权的 `Box<ViewportTransform>`（不保留对 `layout_row` 的借用），副本分支也只取
  `copy_layer_viewport(...).map(|(transform, _)| transform)`；`layout_row` 最后使用于 viewport 判定，
  之后才 `let mut candidate = drawing;`。另外 `struct LineRow` 定义在函数体内，若主控 clippy 报
  items_after_statements 可移到模块级；本次未运行 clippy，存在需微调的可能。
- 校验顺序变化：旧实现逐 ref 交替做“基础校验 + 投影”；新实现先对两条 ref 做基础校验（doc/instance/
  missing/space/LINE/层可见），再判定共用 viewport，最后投影两条。若第一条 ref 越界而第二条 ref
  类型/可见性非法，错误码从旧 `outside_view` 变为后排校验的错误码；现有旧测试两条 ref 均合法或
  同样非法，不受影响；新矩阵亦按此顺序设计。
- 模型+副本混合与不同副本层均用既有 `drawsmartdim.not_in_view`（消息区分），不新增错误码；若产品
  需要独立码需后续调整并同步测试。
- `copy_layer_viewport` 规则继承 r244：若 viewport 中存在多个未冻结复制几何层（例如用户手建
  `VIEW_CUSTOM`），两条副本选择同样因歧义被拒绝（保守）。
- 值语义：角度取纸面坐标经 viewport 缩放后的夹角（统一缩放不改变角度）；平行距离取副本压平坐标的
  垂直距离（ISO 等投影副本长度为投影缩短值，例如 X 方向 ISO 副本直线长度 `100*sqrt(2/3)`）。
  模型线仍为真实模型尺寸/距离（旧行为）。
- 两选仍只接受 LINE；副本 CIRCLE/ARC/ELLIPSE 两选（如一条 LINE + 一条副本 CIRCLE）→ `angle_lines`。
- 未运行 cargo/npm/门禁/截图；无渲染/像素/真实 GPU 证据。

## 主控验证（2026-12-29）

- `cargo fmt --all -- --check` 通过（lane 已 rustfmt）；`cargo check -p cad-app --all-targets --locked` 通过。
- `cargo test -p cad-app --lib smart_dim` 57 passed；`--lib drawing` 2772 passed；`cad-app --lib` 5438 / 3 ignored；`cad-ui-core --lib` 1612 / 1 ignored；10-crate clippy（-D warnings）、fmt、`npm test` 6761 passed、门禁（i18n 11097、file-size 7494、architecture 42）通过。
- 未修改测试断言以放宽；旧测试同步按 r246 实现：`smart_dim_copy.rs` 两条 `VIEW_FRONT` 副本由 `not_in_view` 改为角度成功（`90.00°` 2 objects、Undo），Paper 行保持 `not_model`。
