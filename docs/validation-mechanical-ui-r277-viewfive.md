# 机械设计域能力复刻第 277 轮：`DRAWVIEW` 投影侧视图上限 3 → 4（lane `viewfive`，2026-12-29）

**验证状态：NOT RUN。** 本 lane 只编辑文件，未运行任何 `cargo test` / `cargo build` / `cargo check`、
`cargo clippy` / `cargo fmt`、`npm test` / `npm run build` / `tsc` 或截图；下列测试与门禁结果由主控在合并后运行并记录。

分支：`solidworks/r277-viewfive`；基线：`main` `a1d6f7a2a`（含前 276 轮）。

## 1. 改动文件

| 文件 | 变化 |
|---|---|
| `crates/cad-app/src/app_drawing_sheet/frame.rs` | 374→**417 行**：`projected_view_clips` 增加 `views > 4`（5-view）分支（右列三等分带）；旧 `views <= 3` 与 `views == 4` 路径逐字保留；A4 单测新增 4-view/5-view 精确带断言 |
| `crates/cad-app/src/app_drawing_view_more.rs` | 359→**360 行**：`MAX_VIEWPORTS` 4→**5**；超限文案改为 `"this build supports at most four projected side views per sheet"`；模块/函数 doc 更新（top + 4 side） |
| `crates/cad-app/src/tests/drawing/drawview_multiple.rs` | 599→**646 行**：旧断言同步，见 §4 |
| `crates/cad-app/src/tests/drawing/drawview_five.rs` | 新文件 **687 行**：5-view 契约测试矩阵，见 §3 |
| `crates/cad-app/src/tests/drawing/mod.rs` | 752→**756 行**：注册 `mod drawview_five;`，更新 `drawview_multiple` 注释 |
| `AGENTS.md` | DRAWVIEW 句更新：最多 4 个侧视图 / top+4 side=5 viewport；5-view 右列三带坐标/策略；旧 2/3/4 带不变；第 5 侧 `drawing.view_limit` 新文案；追加重 fit / 第四侧 ROTATE/SCALE；SECTION/DETAIL/STANDARD 限制不变 |
| `docs/validation-mechanical-ui-r277-viewfive.md` | 本文件（NOT RUN） |

未改：`app_drawing_view.rs`（947 行保持，首调/STANDARD 分支未动）、`app_drawing_sheet.rs` re-export、
`command_payload*`、i18n、前端、插件、依赖、`.ymodel` minor、schema。无新命令 ID。

## 2. 5-view 布局与限制

- **旧路径逐字不变**：`projected_view_clips` 的 `views <= 3` 与 `views == 4` 路径完全保持旧代码（`views <= 3` 直接返回 `standard_view_clips`；`views == 4` 仍按右列中点 ± A4 8 mm gutter 的一半划分）。
  A4：2 view 首调左列 `((30,60)-(150,190))` + 右整高 `((160,60)-(277,190))`；3 view `top (30,118)-(150,190) / front (30,60)-(150,110) / 右整高`；4 view 右列上带 `(160,129)-(277,190)`、下带 `(160,60)-(277,121)`。
- **5-view 右列三带**：取 `right = ((160,60)-(277,190))`（A4），`height = max_y - min_y`，`gutter = height * A4_STANDARD_GAP / A4_REGION.1`（A4 = 8 mm，随图纸高度缩放），`band = (height - 2*gutter)/3`（A4 = 38 mm）。
  返回顺序 `[top, front, side2, side3, side4]`：
  - side2（第 2 个侧视图，右列上带）：A4 `(160,152)-(277,190)`
  - side3（第 3 个侧视图，右列中带）：A4 `(160,106)-(277,144)`
  - side4（第 4 个侧视图，右列下带）：A4 `(160,60)-(277,98)`
  - 左列 top `(30,118)-(150,190)`、front `(30,60)-(150,110)` 保持旧值。
  三带高 38 mm、相邻 gutter 8 mm，全部在 A4 图纸内且不重叠。
- **上限**：`draw_view_more` 先查同方向重复（`drawing.view_exists`），再查 `layout.viewports.len() >= 5` → `drawing.view_limit`，文案 `"this build supports at most four projected side views per sheet"`，拒绝零写入。
  `DRAWVIEW STANDARD` 仍为 `viewports.len() >= 2` 时旧 `drawing.view_limit`（"this build supports one projected side view per sheet"）；`SECTIONVIEW` 仍 `> 2` → `drawing.section_limit`；`DETAILVIEW` 仍 `>= 3` → `drawing.detail_limit`；`is_projected_view_layout` 条件未改（含 `SECTION_`/`DETAIL_` viewport 的布局照旧 `drawing.view_limit` 拒绝追加）。
- **追加重 fit**：`draw_view_more` 对既有每个 viewport 用 `refit_existing_viewport` 按原 `SCALE` 重 fit 到新 band（`clips = projected_view_clips(region, len+1)`）；新 viewport 用本次 `SCALE`；`ROTATE` 只旋转新 `VIEW_<direction>` 复制层并按旋转后包围盒 fit 其 viewport，记录 keyed `(document, layout, layer)`。
- **layer_overrides**：每个 viewport 只让自己对应的 `VIEW_TOP`/`VIEW_<direction>` 未冻结，其余复制层（含后续新增层）与模型层冻结；新 viewport 冻结全部既有层。

## 3. 测试矩阵（`drawview_five.rs`，6 项）

1. `five_projected_views_use_three_right_column_bands`：`FRONT` 首调（2 view、旧文案/4 objects、2 带）→ `RIGHT`（3 view）→ `ISO`（4 view 旧带）→ `BACK`（5 view）；断言 5 带精确/在图纸内/两两不重叠/38 mm 带+8 mm gutter、`VIEW_TOP` 唯一且计数不变、四侧层各唯一且非空、返回 objects 与层实体一致、每 viewport 只自身复制层未冻结（其余 4 复制层+模型层冻结）、首调/追加诊断文案与旧 2/3/4 带逐字。
2. `fifth_side_view_is_refused_with_new_limit_and_writes_nothing`：5 view 后 `LEFT` → `drawing.view_limit` + 新四侧文案（且不含旧三侧文案）、revision 不变、无 `VIEW_LEFT`、viewports 仍 5。
3. `repeated_directions_stay_view_exists_across_five_views`：4 view 重复 `RIGHT`、5 view 重复 `ISO` 均 `drawing.view_exists`、零写入、`VIEW_TOP` 计数不变（重复检查先于上限检查）。
4. `fourth_side_view_scale_and_rotate_fit_the_three_band_column`：`FRONT 1`/`RIGHT SCALE 2`/`ISO 1`/`BACK SCALE 2 ROTATE 90`；断言旋转后 `VIEW_BACK` 两条线段精确坐标、viewports[4] fit = 旋转后包围盒 `(-10,-40)-(10,60)` @2.0、`drawing_view_rotations` 记录 `(90, (0,10))` 且仅 1 条、既有 `VIEW_TOP/FRONT/RIGHT/ISO` 按原 scale 重 fit 到新带（`RIGHT` 保持 2x）。
5. `undo_unwinds_five_views_one_step_at_a_time`：5→4→3→2→1，每步恢复旧 4/3/2/1 带、移除对应复制层、`VIEW_TOP` 副本保留，最后无 `VIEW_*`。
6. `limits_after_five_views_and_standard_keep_old_refusals`：5 view 后 `STANDARD` → 旧 `drawing.view_limit`（"supports one projected side view"）；`SECTIONVIEW` → `drawing.section_limit`；`DETAILVIEW` → `drawing.detail_limit`；revision 不变、无 `SECTION_`/`DETAIL_` 层、viewports 仍 5。

`frame.rs` 单测 `a4_region_and_band_splits_keep_the_historical_values` 新增 4-view 与 5-view 带精确断言。

## 4. 旧测试同步（逐个旧 → 新）

1. `crates/cad-app/src/tests/drawing/drawview_multiple.rs` 模块注释：旧 “up to three side views (`top + 3`) / a fourth side view is `drawing.view_limit`” → 新 “up to four side views (`top + 4`) / a fifth side view is `drawing.view_limit`”。
2. 同文件 `second_and_third_side_views_share_the_sheet_without_duplicating_top`：
   - 旧：追加 `LEFT` 被拒，断言 `drawing.view_limit` 文案含 `"at most three projected side views per sheet"`，viewports 仍 4。
   - 新：`LEFT` 作为第 4 个侧视图成功（`drawing.view_created` 含 `VIEW_LEFT`），断言 5 个 viewport 与 5-view 三带精确坐标；再用 `BOTTOM`（第 5 个侧视图）断言 `drawing.view_limit` + `"at most four projected side views per sheet"` 且零写入；`STANDARD` 仍 `drawing.view_limit`；viewports 断言 4→5。
   - 旧撤销序列（ISO/RIGHT/FRONT）前新增一步 `undo LEFT`（5→4，无 `VIEW_LEFT`、保留 `VIEW_ISO`），后续 3/2/1 断言不变。
   - 前半段 4-view 旧带、layer_overrides、重复方向 `view_exists`、首调/追加计数断言逐字未改。
3. `crates/cad-app/src/tests/drawing/detail.rs`（`detailview_refuses_bad_circles_empty_areas_and_a_fourth_view` 中 `DRAWVIEW FRONT` 在含 `DETAIL_` viewport 布局上仍 `drawing.view_limit`）：无改动（`is_projected_view_layout` 与旧限制条件不变，断言继续成立）。
4. 其他 `view_limit` / `drawing.view_limit` 测试：经 `grep` 确认仅 `drawview_multiple.rs`（已同步）与 `detail.rs`（无需改）；无其他旧三侧文案引用。

## 5. 主控验证命令（本 lane 全部 NOT RUN）

```bash
cargo test -p cad-app --lib drawview
cargo test -p cad-app --lib model_items
cargo test -p cad-app --lib frame
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-architecture.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 6. 证据边界与风险点

- 本 lane 未运行任何命令，以上均 **NOT RUN**；5-view 坐标由代码算术推导（A4 `height=130`、`gutter=8`、`band=38`），需主控用 `cargo test -p cad-app --lib drawview` 实测确认。
- 风险点：
  1. `drawview_five.rs` 中 `layer_bounds` 假设夹具仅 LINE 副本；若 clippy/rustc 报借用或未用导入需微调。
  2. `drawview_multiple.rs` 修改后撤销序列多一步 `undo LEFT`，需确认 MAKEDRAWING/首调撤销计数与断言一致。
  3. 5-view 三带坐标是 A4 精确值；非 A4（A3 等）按 `gutter`/`band` 等比例缩放，未新增非 A4 精确断言（沿用旧 A3 测试仅断言两带/详情带）。
  4. `is_projected_view_layout` 未改；含 SECTION/DETAIL viewport 的布局继续按旧 `drawing.view_limit`（"supports one projected side view"）拒绝追加，`detail.rs` 旧测试应保持通过。
  5. 文件行数：`drawview_five.rs` 687 行、`drawview_multiple.rs` 646 行、`frame.rs` 417 行、`app_drawing_view_more.rs` 360 行、`mod.rs` 756 行，均 ≤1000；`app_drawing_view.rs` 未改（947）。
- 无 `docs/compatibility.md` / `docs/mechanical-command-target.md` 改动（由主控写）。

## 主控验证修正（2026-12-29）

- 主控修复 `drawview_five.rs`：旋转线段断言改为端点顺序无关的容差比较（旋转+90 后 LINE 端点顺序为 (0,60)→(0,-40) 与 (10,10)→(-10,10)）；undo 5 视图回到 1 视图时 `VIEW_FIRST FRONT` 撤销会移除 `VIEW_TOP` 层，`VIEW_TOP` 副本断言仅在 `removed != "VIEW_FRONT"` 时执行（末态无 `VIEW_*` 已单独断言）；`cargo fmt --all`。
- 主控验证：`cad-app --lib drawview` 81 passed、`cad-app --lib model_items` 63、`cad-app --lib` 5596 / 3 ignored、`cad-ui-core --lib` 1657 / 1 ignored、10-crate clippy、fmt、门禁（i18n 11123、file-size 7559、architecture 42）通过。
