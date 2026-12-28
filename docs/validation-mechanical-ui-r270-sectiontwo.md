# 机械设计域能力复刻第 270 轮 lane 记录（`sectiontwo`，2026-12-28）

分支 `solidworks/r270-sectiontwo`（基于 main `24664d393`，含前 269 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo test / cargo build /
cargo check / clippy / npm test / npm run build / tsc / 门禁 / 截图命令，所有验证均为 NOT RUN**，
由主控在工作树运行后回填结果。（实现编辑时仅用 `rustfmt` 格式化被改动的 Rust 文件。）

## 1. 目标与实现

`SECTIONVIEW` 原先在 `layout.viewports.len() > 1` 时按 `drawing.section_limit`
（"this build places one extra view per sheet; a projected side view already exists"）拒绝。
本轮允许它与一个已存在的投影侧视图共存：A4 图纸 base 顶视图 + 1 个投影侧视图 + 1 个剖视图，
共 3 个 viewport，右列上下分带；仍每张图纸最多一个剖视图；已有 3 个及以上 viewport
（如 `DRAWVIEW STANDARD` 三视图）继续按 `drawing.section_limit` 拒绝，文案按新事实改为
"this build places a section view beside at most one projected view"。仅 0/1 个已有 viewport 的
旧路径（`MAKEDRAWING` 后单顶视图）几何/布局/诊断/旧测试逐字保持。

无新命令 ID / schema / `.ymodel` minor / i18n / 前端 / 插件 / 依赖改动。

### 1.1 布局、bands 与冻结

- `app_drawing_section.rs` 797 → **897** 行：
  - 上限：`layout.viewports.len() > 2` → `drawing.section_limit`，文案
    `"this build places a section view beside at most one projected view"`；
    `drawing.section_exists` 检查保持不变（`has_section` 查该 sheet 是否有 viewport 未冻结
    任一 `SECTION_*` 层）。
  - 计算 `section_band_top` / `second_top`（`layout.viewports.len() == 2` 时用
    `crate::app_drawing_sheet::detail_band_split(region)`，A4 `(lower_max_y, upper_min_y) =
    (120, 128)`；否则 `section_band_top = max_y`、`second_top = None`）。
  - `viewports[0]`（父顶视图）：保持旧行为，clip 左带 `(min_x,min_y)-(left_max,max_y)`、
    `fit_transform(model_min, model_max, 左带)`、`layer_overrides.insert(section_layer, true)`；
    `mark_layer` 不加入其 overrides（切切线/箭头/A 标签仅父视图可见）。
  - 2 个已有 viewport 时，`viewports[1]`（既有侧视/第二视图）改为右上带：
    用 `own_layers`（`layer_overrides` 未冻结的层，即该 viewport 自身可见层）收集实体，再用
    `viewport_bounds`（LINE/POLYLINE/CIRCLE/ARC/POINT 的 bounds，等同 `DETAILVIEW` 的
    `bounds_of`）以 `fit_transform(min, max, (right_min, second_top), (max_x, max_y))`
    重 fit 并设 clip；无自身层/无 bounds 时保持原 clip/transform；其原有
    `layer_overrides` 全部保留，并追加 `section_layer=true`、`mark_layer=true`（冻结新剖面层
    与切标层，仅自身复制层可见）。
  - 新剖视 viewport 追加到右下带：clip `(right_min, min_y)-(max_x, section_band_top)`；
    `section_transform = fit_transform(horizontal/vertical, right-bottom band)`，再
    `scale_detail_transform(..., view_scale, view_center)`，`view_center` 为右下带中心
    `((right_min+max_x)*0.5, (min_y+section_band_top)*0.5)`（A4 `(218.5, 90)`）；`SCALE`
    剖面线间距逻辑不变；`section_overrides` 仍冻结所有已有层 + `mark_layer`，仅
    `SECTION_<id>` 未冻结。
  - 2-view 路径的 `SECTION A-A` 标签随剖视带移动：`(left_max + 14.0, section_band_top + 3.0)`；
    A4 为 `(164, 123)`，位于右列两带之间的 gutter（剖视带上沿上方 3 mm），不遮挡侧视图与
    剖面图元。1-view 路径 `section_band_top == max_y`，标签仍为 `(left_max + 14.0, max_y + 3.0)`
    （A4 `(164, 193)`）逐字不变。
  - 1-view 路径：`section_band_top == max_y`、`second_top == None`，clip/transform/标签/诊断/
    事务/undo 均与旧实现逐字一致。
  - 新增本文件私有 helper `own_layers` 与 `viewport_bounds`（未拆新模块，
    `app_drawing_section.rs` 897 ≤ 1000；未触碰 `app_drawing_detail.rs` 998 行）。
- `AGENTS.md`：SECTIONVIEW 段更新为 0/1 已有 viewport 旧布局不变；2 个已有 viewport 时
  与第二视图共用右列（已存在视图重 fit 到右上带、剖视右下带，共 3 个 viewport）；最多一个剖视图，
  已有 3+ viewport（如 `DRAWVIEW STANDARD`）按 `drawing.section_limit` 新文案拒绝；
  VIEWSCALE 围绕新剖视带中心；父视图可见 `CUTMARK_<id>`，第二已有 viewport 与剖视 viewport
  冻结 `CUTMARK_<id>`，剖视 viewport 仅 `SECTION_<id>` 未冻结；DRAWVIEW 段的
  "`SECTIONVIEW`/`DETAILVIEW` 的 viewport 限制不变" 更新为 `DETAILVIEW` 不变、`SECTIONVIEW`
  允许与一个已存在投影视图共存。

### 1.2 文件改动与行数

| 文件 | 行数 | 改动 |
|---|---:|---|
| `crates/cad-app/src/app_drawing_section.rs` | 797 → **897** | 上限 `>2` 与新文案；`section_band_top`/`second_top`；右上带重 fit `viewports[1]`；右下带 section transform/VIEWSCALE center/clip；2-view 标签位置；overrides 冻结；helper `own_layers`/`viewport_bounds`；模块文档 |
| `crates/cad-app/src/tests/drawing/section_beside_view.rs` | 新增 **642** | 2-view 布局/bands/override/标签/几何/旧路径回归/undo/选项/拒绝 共 5 项测试 |
| `crates/cad-app/src/tests/drawing/section.rs` | 487 | 旧测试 `sectionview_refuses_a_second_section_or_a_side_view_sheet` 同步为新事实 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 740 → **743** | 注册 `mod section_beside_view;` |
| `AGENTS.md` | 1 段 | SECTIONVIEW + DRAWVIEW 句同步 |
| `docs/validation-mechanical-ui-r270-sectiontwo.md` | 本文件 | lane 记录（NOT RUN） |

未触碰 `app_drawing_detail.rs`（998）、`max_entry_bytes.rs`（998）、`argument-commands.ts`（999）、
`mechanical-hole.test.ts`（998）、`help-center.test.ts`（989）等边缘文件；未触碰
`docs/compatibility.md` / `docs/mechanical-command-target.md`（由主控写）。

### 1.3 旧测试同步（旧 → 新，逐个）

| 文件 / 测试 | 旧 | 新 |
|---|---|---|
| `crates/cad-app/src/tests/drawing/section.rs::sectionview_refuses_a_second_section_or_a_side_view_sheet` | 名 `..._or_a_side_view_sheet`；`MAKEDRAWING` → `DRAWVIEW FRONT` → `SECTIONVIEW` 期望 `drawing.section_limit`（旧文案） | 名 `sectionview_refuses_a_second_section_or_a_three_view_sheet`；`MAKEDRAWING` → `DRAWVIEW STANDARD`（3 viewport）→ `SECTIONVIEW` 期望 `drawing.section_limit`，并精确断言新文案含 `this build places a section view beside at most one projected view`；`drawing.section_exists` 断言保持 |

其余旧 1-view 路径测试（`section.rs` 其余用例、`section_hatch_angle.rs`、
`section_hatch_scale.rs`、`section_hatch_cap.rs`、`section_view_scale.rs`、`sheet_view_region.rs`
的 A3/A4 布局断言、集成测试 `tests/drawing_section_view.rs`）未改动，设计上逐字保持通过。

### 1.4 新测试矩阵（`section_beside_view.rs`，5 项）

1. `sectionview_after_a_side_view_shares_the_right_column_in_three_bands`
   - `MAKEDRAWING` → `DRAWVIEW FRONT` → `SECTIONVIEW [0,30]-[100,30]`；
   - 3 个 viewport，A4 clip 精确：v0 `(30,60)-(150,190)`、v1 `(160,128)-(277,190)`、
     v2 `(160,60)-(277,120)`；
   - v1 由 VIEW_FRONT 自身 bounds `(0,0)-(100,40)` 重 fit：scale `0.9*min(117/100,62/40)=1.053`，
     模型 bounds 经 inverse 映射到右上带中心 `(218.5,159)` 的精确纸面 box；
   - v2 scale `0.9*min(117/100,60/40)=1.053`，右下带中心 `(218.5,90)` 映到模型 `(50,20)`；
   - SECTION_ 层模型空间行数 8..=44、bounds `(0,0)-(100,40)`（外轮廓+剖面线）；
   - 标签 `(164,123)`，x 在右列内、y 在 120..128 gutter（剖视带上沿上方，不落入侧视带）；
   - CUTMARK_ 层 7 行（切切线 + 4 箭腿 + 2 个 A 标签）；
   - overrides：v0 冻结 SECTION_、不冻结 mark/VIEW_TOP、冻结 VIEW_FRONT；v1 保留旧 overrides
     全部键值并追加冻结 SECTION_/mark、自身 VIEW_FRONT 未冻结、VIEW_TOP 冻结；v2 冻结所有
     其它层（含 mark）且仅 SECTION_<id> 一个层未冻结。
2. `sectionview_beside_a_side_view_is_still_one_section_and_three_views_are_refused`
   - 2-view 成功后再次 `SECTIONVIEW` → `drawing.section_exists`；
   - `DRAWVIEW STANDARD`（3 viewport）后 `SECTIONVIEW` → `drawing.section_limit` 且含新文案、
     不含旧文案 `one extra view per sheet`。
3. `sectionview_beside_a_side_view_keeps_angle_hatch_scale_and_viewscale`
   - 同一 2-view fixture：`ANGLE 30 SCALE 2` 与默认对比，SECTION_ 行几何变化；viewports[0]/[1]、
     v2 clip/transform、标签位置不变；
   - `ANGLE 30 SCALE 2` 下 `VIEWSCALE 2` 对比无 VIEWSCALE：SECTION_ 行与标签完全一致；
     v2 clip 不变；stored `model_to_paper` 矩阵线性部减半；围绕右下带中心 `(218.5,90)` 缩放，
     中心前后都映到模型 `(50,20)`；诊断 `drawing.section_created` 含 `hatch 30 deg, scale 2`。
4. `undo_restores_the_two_viewport_layout_after_a_section_beside_a_side_view`
   - `MAKEDRAWING` → `DRAWVIEW FRONT` 后快照；`SECTIONVIEW` 后 revision +1、viewports 3；
     一次 Undo 后 revision 恢复、viewports 长度 2 且两 viewport 的 clip/transform/overrides
     与快照完全相等，SECTION_/CUTMARK_ 层消失，实体数恢复。
5. `sectionview_without_a_side_view_keeps_the_historical_a4_bands`
   - 旧 1-view 路径回归：2 viewport，clip 为 `(30,60)-(150,190)` / `(160,60)-(277,190)`；
     v0 scale `1/(0.9*1.2)`、v1 scale `1/(0.9*1.17)`；v1 全右带中心 `(218.5,125)` 映到模型
     `(50,20)`；标签 `(164,193)`。

## 2. 主控验证命令（本轮 lane 全部 NOT RUN）

```bash
cargo test -p cad-app --lib section
cargo check -p cad-app --all-targets --locked
# clippy 10 crate（主控既定 10-crate 清单）
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

## 3. 风险点

- 上限按 viewport 数量（`>2`）判定，因此 2 个已有 viewport 不限于投影侧视图：若第二个是
  `DETAILVIEW` 的详情视口，`SECTIONVIEW` 也成功，并把第二视口按其自身可见层（`DETAIL_*`）
  重 fit 到右上带、剖视占右下带；这是按本轮指定条件（`>2` 拒绝）的直接结果。
- 既有第二 viewport 的重 fit 采用与 `DETAILVIEW` 相同的 `fit_transform`，不保留其原先
  `DRAWVIEW SCALE` 显式缩放因子（detail 的两视图分支亦如此）；无自身层/bounds 时保持原
  clip/transform（可能与新剖视带重叠），行为同 detail 策略。
- 2-view 路径的 `SECTION A-A` 标签位置改为 `(left_max+14, section_band_top+3)`（A4 为
  `(164,123)`，位于上下带 gutter 上方 3 mm）；1-view 路径标签保持 `(164,193)`。该位置是本 lane
  的设计选择（旧路径测试未覆盖 2-view 标签），主控如期望标签在带内其它位置可按需调整。
- `docs/compatibility.md` 第 89 行仍写旧的 "已有侧视图或 `STANDARD` 三视图组时按
  `drawing.section_limit` 拒绝" 与 "每张图纸最多一个额外视图"，由主控同步；
  `docs/validation-drawing-section-2026-11-29.md` 与 `docs/handoff-archive/2026-11.md` 为历史记录不改。
- 未把 `SECTIONVIEW` 后的图纸接入 `DRAWVIEW` 追加路径：`app_drawing_view_more` 的
  `is_projected_view_layout` 要求每个 viewport 唯一可见层是 `VIEW_*`；含剖视 viewport 的图纸
  追加 `DRAWVIEW` 仍按旧 `drawing.view_limit` 拒绝（既有行为，本轮未改）。

## 主控验证修正（2026-12-29）

- 新 `undo_restores_the_two_viewport_layout_after_a_section_beside_a_side_view` 期望 undo 后 revision 与 section 前相等，与既有 section 契约（命令 + undo 各 bump 一次 revision，见 `section_hatch_scale`）不符；改为 `Revision(revision.0 + 2)` 并保留一段说明。
- 主控验证：`cargo test -p cad-app --lib section` 108 passed、`cad-app --lib` 5541 / 3 ignored、`cad-ui-core --lib` 1637 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11115、file-size 7527、architecture 42）通过。
