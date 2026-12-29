# Round 302 — `DRAWVIEW ... HIDDEN` 扩展到轴测方向

状态：**NOT RUN**（本 lane 仅编辑文件；未运行 cargo test/check/build、npm test/build/tsc、截图）。

主控验证命令：

```bash
cargo test -p cad-app --lib hidden_axonometric --locked
cargo test -p cad-app --lib view_hidden --locked
cargo test -p cad-app --lib hidden_view_rotation --locked
cargo test -p cad-app --lib drawview --locked
cargo test -p cad-app --lib make2d --locked
cargo check -p cad-app --all-targets --locked
# 10-crate clippy + fmt
cargo fmt --all -- --check
cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings
# 前端（本轮改了 argument-bom 注释与测试矩阵）
(cd apps/desktop-ui && npm test && npm run build)
# 门禁
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
python3 scripts/check-i18n.py
```

## 实现摘要

### (A) `ViewAxes` 任意正交帧

- `crates/cad-app/src/app_make2d/geom.rs`：`ViewAxes` 新增
  `direction: [f64; 3]`（模型→视者的单位方向，也是 depth 梯度/`projection_rotation`
  的 depth 行）。`from_direction` 六个旧方向同时写入 `direction = viewer * axis`
  （与旧 `view_dir()` 逐位相同）；`view_dir()` 直接返回 `direction`；`depth(p)` 改为
  `dot(direction, p)`；`project(p)` 保持 `[dot(u,p), dot(v,p)]`。
- 新 `ViewAxes::from_view_rotation(direction)`：只对 `ISO`/`DIMETRIC`/`TRIMETRIC`
  取 `app_drawing_view_rotation::projection_rotation(direction)` 的矩阵行
  `u = row0`、`v = row1`、`direction = row2`；`from_rows(u, v, sight)` 可构造任意
  正交帧。轴测帧的 `axis`/`viewer` 是占位（HLR 只用 `u`/`v`/`direction`），
  `coordinate`/`cut_depth`/`world_point` 仍只用于旧轴对齐 MAKE2D section 路径，
  旧六方向行为不变（`MAKE2D` 仍只接受六方向，`from_direction("ISOMETRIC")` 仍 None）。
- 投影对齐：`project(p)` 与 `depth(p)` 分别等于普通 `DRAWVIEW` 的
  `transform_geometry(projection_rotation(p))` 的 x/y 与 z（paper 坐标 + depth）。

### (B) HLR / DRAWVIEW 白名单

- `crates/cad-app/src/app_drawing_view_hlr.rs`：
  - `HIDDEN_DIRECTIONS` 扩为
    `FRONT/RIGHT/LEFT/BACK/BOTTOM/ISO/DIMETRIC/TRIMETRIC`（8 个）；
    `is_hidden_direction` 判断白名单。
  - 新 `hidden_axes(direction)`：五个正交方向用 `ViewAxes::from_direction`，轴测方向用
    `ViewAxes::from_view_rotation`；`generate_hidden_lines` 改用它。`collect_filtered`
    的 silhouette `view_dir()` 因此对轴测方向使用真实视线。
  - `hidden_argument_error` 只对 `STANDARD + HIDDEN` 返回
    `drawing.view_hidden`；`hidden_orthographic_only` 更名为
    `hidden_standard_refusal`，错误码不变，文案列出 8 个支持方向。
  - `app_drawing_view.rs` 的 STANDARD 分支调用新名字；顺序保持：STANDARD +
    HIDDEN 先 `drawing.view_hidden`，STANDARD 无 HIDDEN + ROTATE（含 0）仍
    `drawing.view_rotate`；未知方向仍 `drawing.view_unsupported`。
  - `iso`/`dimetric`/`trimetric` HIDDEN 复用既有 first/more 流程：命名
    `VIEW_<dir>`/`VIEW_HIDDEN_<dir>`、配对 viewport overrides、DASHED 行、
    预算、空/退化拒绝、r301 两层合并中心旋转 + refit、分带追加、4 侧/5 viewport
    上限、配对选择（`app_drawing_view_owner` 按 `VIEW_`/`VIEW_HIDDEN_` 名称匹配，
    不限定方向名）、快照/重开/undo/redo。
- 无新命令 ID/i18n/schema/minor/依赖/后端其它；普通（无 HIDDEN）ISO/DIMETRIC/
  TRIMETRIC 路径未改。

## 文件/行数（编辑后，单文件 rustfmt --edition 2021）

| 文件 | 行数 | 变更 |
|---|---:|---|
| `crates/cad-app/src/app_make2d/geom.rs` | 555 | `ViewAxes.direction`、`from_view_rotation`/`from_rows`、`view_dir`/`depth` 任意方向支持 |
| `crates/cad-app/src/app_drawing_view_hlr.rs` | 932 | 8 方向白名单、`hidden_axes`、STANDARD 拒绝命名/文案；轴测 HLR 复用 |
| `crates/cad-app/src/app_drawing_view.rs` | 962 | HIDDEN 文档更新；STANDARD 调用 `hidden_standard_refusal` |
| `crates/cad-app/src/app_drawing_view_hlr_rotation.rs` | 46 | 文档从 orthographic 改为 projected（代码未改） |
| `crates/cad-app/src/app_drawing_view_owner.rs` | 113 | 文档从 orthographic 改为 projected（代码未改） |
| `crates/cad-app/src/app_make2d/tests.rs` | 147 | 新单元测试：轴测 u/v/depth/project 对齐 + 旧 from_direction 回归 |
| `crates/cad-app/src/tests/drawing/view_hidden.rs` | 754 | 旧 ISO/DIMETRIC/TRIMETRIC + HIDDEN 拒绝改成功；STANDARD/未知保留 |
| `crates/cad-app/src/tests/drawing/hidden_view_rotation.rs` | 996 | 旧拒绝列表移除 ISO/DIMETRIC/TRIMETRIC（只保留 STANDARD） |
| `crates/cad-app/src/tests/drawing/hidden_axonometric.rs` | 905 | 新 host 测试（10 项） |
| `crates/cad-app/src/tests/drawing/hidden_view_selection_helpers.rs` | 655 | 追加轴测 HIDDEN 测试 helper（首个 layout/配对 bounds/投影 bounds/rotation/配对平行线等） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 817 | 注册 `hidden_axonometric` |
| `crates/cad-ui-core/src/session/drawing_arguments/drawtitle_argument.rs` | 926 | `DRAWVIEW` 文档注释更新（解析器未改） |
| `crates/cad-ui-core/src/session/tests/tests_commands/command_vocabulary/command_normalization_covers_every_variant.rs` | 755 | 旧 ISO/DIMETRIC/TRIMETRIC HIDDEN 拒绝改接受（STANDARD 仍拒绝） |
| `apps/desktop-ui/src/commands/argument-bom-grammar.ts` | 688 | 注释同步 HIDDEN 支持方向（解析代码未改） |
| `apps/desktop-ui/test/argument-bom.test.ts` | 586 | accepted 矩阵新增 ISO/DIMETRIC/TRIMETRIC HIDDEN |
| `AGENTS.md` | — | DRAWVIEW HIDDEN 句更新为 8 方向 + `from_view_rotation` + STANDARD 拒绝 |
| `docs/validation-mechanical-ui-r302-hiddenaxonometric.md` | — | 本文件（NOT RUN） |

## 旧测试同步（逐个旧 → 新）

1. `view_hidden.rs::hidden_scale_changes_only_the_new_side_viewport_and_rotate_is_accepted`
   - 旧：`for direction in ["STANDARD", "ISO", "DIMETRIC", "TRIMETRIC"]` 都调用
     `run_hidden` 并断言 `drawing.view_hidden` + `assert_zero_write`。
   - 新：STANDARD 单独保留旧拒绝（同 app，`assert_zero_write`）；未知 SIDE 保留
     `drawing.view_unsupported` + 零写入；ISO/DIMETRIC/TRIMETRIC 各用新 app 调用
     HIDDEN 成功，断言诊断 `drawing.view_hidden_created`、消息含
     `DRAWVIEW <dir> HIDDEN`、`VIEW_<dir>`/`VIEW_HIDDEN_<dir>` 存在、2 个 viewport。
   - 该测试其余旧断言（SCALE 2 只缩侧视口、FRONT HIDDEN ROTATE 90/0 记录）
     未放宽。
2. `hidden_view_rotation.rs::hidden_rotate_refusals_and_invalid_angles_leave_no_write`
   - 旧：`for direction in ["STANDARD", "ISO", "DIMETRIC", "TRIMETRIC"]` ×
     `rotate in [None, Some(30.0)]` 全部 `drawing.view_hidden` 零写入。
   - 新：只遍历 `rotate`，方向固定 `"STANDARD"`；旧断言/零写入/无记录保留。
     轴测 HIDDEN ROTATE 成功由新 `hidden_axonometric` 测试覆盖。
3. `cad-ui-core` 的
   `drawview_hidden_argument_is_orthographic_only_and_at_most_once`
   → 重命名 `drawview_hidden_argument_is_projected_and_at_most_once`：
   - 旧：ISO/DIMETRIC/TRIMETRIC HIDDEN 在拒绝列表断言 `drawing.view_hidden`。
   - 新：三条移入接受列表（断言不含 `drawing.view_argument`/`drawing.view_hidden`，
     到达 `drawing.no_sheet`/`drawing.no_view` 图纸门禁）；另加
     `TRIMETRIC HIDDEN SCALE 2`、`ISO HIDDEN ROTATE 45`；
     STANDARD HIDDEN 仍断言 `drawing.view_hidden`；重复/畸形 HIDDEN 断言不变。
4. `apps/desktop-ui/test/argument-bom.test.ts` 的 DRAWVIEW accepted 矩阵：
   - 旧：只有 FRONT/RIGHT/STANDARD HIDDEN 行。
   - 新：新增 `DRAWVIEW ISO HIDDEN`、`DRAWVIEW DIMETRIC SCALE 2 HIDDEN`、
     `DRAWVIEW TRIMETRIC HIDDEN ROTATE 45`；refused 矩阵未改（解析器本就接受
     HIDDEN token，未设方向白名单）。
5. `AGENTS.md`：DRAWVIEW HIDDEN 句旧“仅五正交 + STANDARD/ISO/DIMETRIC/TRIMETRIC
   拒绝”改为“五正交 + ISO/DIMETRIC/TRIMETRIC 支持；STANDARD 仍拒绝”，并补
   `ViewAxes::from_view_rotation`/`projection_rotation` u/v/depth 行说明。
6. 未改任何普通（无 HIDDEN）ISO/DIMETRIC/TRIMETRIC 旧测试、矩阵/投影/诊断断言；
   `STANDARD` 拒绝与未知方向拒绝均保留。

## 新测试矩阵

### `hidden_axonometric.rs`（10 项）

1. `iso_hidden_creates_paired_layers_dashed_linetype_and_flat_rows`：ISO HIDDEN
   层名/行数>0（≥13 段）/DASHED 行 pattern/cycle/hidden 层 linetype/visible
   Continuous、层/space/type_key/revision/draw_order（visible 1000+i、hidden 900+i）、
   z=0、两 viewport overrides、VIEW_TOP 与普通 ISO DRAWVIEW 逐行几何/顺序一致；
   一步 undo 移除三层与 DASHED，redo 恢复。
2. `axonometric_hidden_geometry_matches_plain_drawview_projection`：ISO/DIMETRIC/
   TRIMETRIC 单线 fixture，HIDDEN 可见层一条 run 与普通 DRAWVIEW 的
   `VIEW_<dir>` LINE 端点一致，侧视口 fit 矩阵 4×4 与 clip 一致；无三角形时
   hidden 层为空；诊断含方向。
3. `axonometric_hidden_box_bounds_follow_the_projected_corners`：三方向盒体
   visible/hidden 均非空；合并两层 bounds 等于八个盒角按 `projected` 投影后的
   包围盒。
4. `iso_hidden_scale_and_rotate_transform_both_layers_and_refit`：ISO HIDDEN
   ROTATE 30 两层每行实体与按合并包围盒中心旋转的 `transform_geometry` 逐行相等、
   记录键为 VIEW_ISO（hidden 无记录）、SCALE 2 不改几何且侧视口 fit 对角减半、
   VIEW_TOP 不变；合并中心与投影 fixture 中心 close。
5. `axonometric_hidden_appends_with_plain_and_hidden_views`：(a) 普通 ISO 后追加
   FRONT HIDDEN：旧 VIEW_ISO 逐行不变、3 viewport 与 3-view clips/全部冻结关系；
   (b) FRONT HIDDEN 后追加 ISO HIDDEN：旧两层逐行不变、3 viewport、各 viewport
   override 关系正确。
6. `four_side_views_with_axonometric_hidden_and_the_fifth_is_refused`：FRONT/RIGHT/
   ISO/BACK 四个 HIDDEN 侧视图共 5 viewport；BOTTOM HIDDEN 按
   `drawing.view_limit`、重复 ISO 按 `drawing.view_exists` 拒绝且零写入。
7. `standard_hidden_still_refused_and_unknown_keeps_unsupported`：STANDARD HIDDEN
   （带/不带 ROTATE 30）仍 `drawing.view_hidden` + 零写入 + 无记录；SIDE HIDDEN
   仍 `drawing.view_unsupported` + 零写入。
8. `iso_hidden_empty_and_budget_refusals_write_nothing`：仅 Point 源 ISO HIDDEN
   `drawing.view_empty`；沿 ISO 视线方向 `(0,0,0)-(10,10,10)` 的退化线投影为一点也
   按 `drawing.view_empty` 拒绝；2001 条 LINE ISO HIDDEN `drawing.view_hlr_budget`
   （含 `2001 edge segments`）；三者均零写入。
9. `axonometric_hidden_pair_selection_maps_to_iso_viewport_and_rotation`：
   DRAWMODELITEMS 选中 VIEW_ISO/VIEW_HIDDEN_ISO/两层多选均 4 行线性尺寸、
   `14.14`、纸面位置经 ISO 投影 + 侧视口、一步撤销；DRAWSMARTDIM 选中任一层
   LINE 4 行、文本为副本长度、位于视口；CENTERLINE 跨层平行线对写 1 条
   layer0/Paper/805/z0 LINE；ISO HIDDEN ROTATE 90 选中 hidden 层副本时
   DRAWMODELITEMS 按可见层记录（90°, fixture 中心）先旋转再经视口映射。
10. `iso_hidden_view_survives_snapshot_and_reinstall`：HostController MAKEDRAWING +
    ISO HIDDEN ROTATE 90；快照/install 后两层行数、DASHED 引用、2 viewport
    冻结关系、可见层键旋转记录与源一致。

### `app_make2d/tests.rs`（1 项）

- `axonometric_view_axes_match_the_projection_rotation_rows`：三轴测方向的
  u/v/direction 等于 `projection_rotation.matrix` 行 0/1/2、行单位且两两正交、
  三个样本点的 `project`/`depth` 等于 `rotation.apply_point` 的 x/y/z；
  `from_view_rotation("FRONT"/"TOP")` 仍 None；旧 FRONT `from_direction` 的
  view_dir/project/depth 回归。

## 风险点

- 本 lane **NOT RUN**：未编译、未跑测试/clippy/fmt 门禁/前端构建；所有预期
  （尤其轴测 HLR 行数/合并 bounds/视角选择文本与 inside clip、旋转记录中心
  `fixture_center` 与 HLR bounds 的 close、4 侧分带 clips、快照安装后记录）需
  主控实跑确认。
- HLR 使用显示三角化采样与 `MAX_SAMPLES=1024`；测试用简单线/盒体使投影边界
  精确到端点，但曲线/复杂体仍受既有采样精度限制。
- `ViewAxes::from_rows` 不校验正交性/单位性（调用方 `from_view_rotation` 取
  已验证的 `projection_rotation` 行）；轴测帧 `axis`/`viewer` 为占位，禁止
  用于 MAKE2D section 的 `coordinate`/`cut_depth`/`world_point`。
- 测试 helper 移入 `hidden_view_selection_helpers.rs` 后该文件 655 行（<1000）；
  `hidden_view_rotation.rs` 996 行仍贴近上限，后续勿在其中追加断言。
- `app_drawing_view_hlr.rs` 932 仍低于 1000；`app_make2d/geom.rs` 555。
- 历史 r298/r301 验证文档中的“ISO/DIMETRIC/TRIMETRIC HIDDEN 拒绝”描述是当时
  事实，未改；`docs/compatibility.md`/`docs/mechanical-command-target.md` 由主控
  更新。

## 主控验证（2026-12-29）

- 主控修复：`parallel_pair` helper 增加沿共同方向投影重叠检查（CENTERLINE 需要重叠投影否则 `centerline.no_overlap`）；重开快照 viewport[0] 的 VIEW_ISO 冻结断言纠正为 frozen；clippy 未使用变量；`cargo fmt --all`。
- 主控验证：`cad-app --lib hidden_axonometric` 10 passed、`--lib view_hidden` 8、`--lib hidden_view_rotation` 14、`--lib drawview` 85、`--lib make2d` 10、`cad-ui-core --lib command_normalization` 17、`cad-app --lib` 5749 / 3 ignored、`cad-ui-core --lib` 1667 / 1 ignored、10-crate clippy、fmt、`npm test` 6853 / 0 failed、`npm run build` OK、门禁（i18n 11127、file-size 7611、architecture 42、file-naming、command-docs 0 mismatches）全部通过；本轮无截图。
