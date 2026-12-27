# 验证记录：机械设计域第 206 轮 — `DRAWMODELITEMS` 扩展 CIRCLE/ARC/ELLIPSE（lane `drawmodelitemscurves`）

分支：`solidworks/r206-drawmodelitemscurves`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r206-drawmodelitemscurves`，基于 main `e46589a3a`，
含第 205 轮全部工作）。

**本 lane 的 `cargo test`、`cargo check`、`cargo build`、`cargo clippy`、`cargo fmt --all -- --check`、
`npm test`、`npm run build`、门禁脚本与截图全部 NOT RUN**：只编辑了源码、测试与文档，所有验证由主控
统一运行。运行事实全部 **NOT VERIFIED**。本 lane 未改依赖/patch、schema/minor、命令 ID/i18n/前端/
插件；无新增诊断码（复用 `drawitem.cap`/`drawitem.nothing`/`drawing.model_items`）。

## 1. 本 lane 文件

| 文件 | 内容 |
|---|---|
| `crates/cad-app/src/app_drawing_items.rs`（997 → 748 行） | 移除 `draw_model_items` 及其私有 plan/`DIM_OFFSET`/`rounded`/`push_paper_line`/`MODEL_ITEM_CAP`；保留 `normal_faces_view`，把 `SupportedView`/`first_supported_view` 提升为 `pub(crate)` 供新模块复用；模块文档改为 `DRAWSMARTDIM` + 共享 helper；`DRAWSMARTDIM`/角度尺寸/平行尺寸代码未改 |
| `crates/cad-app/src/app_drawing_items_model.rs`（新增，509 行） | `DRAWMODELITEMS` 原 LINE 实现迁入并按模型实体顺序扩展到 CIRCLE（直径）、ARC（半径）、全 ELLIPSE（长轴直径）；复用 `DRAWSMARTDIM` 的校验/规划/尺寸实体 helper；同几何去重、共享 `MODEL_ITEM_CAP` |
| `crates/cad-app/src/lib.rs`（610 → 611 行） | 注册 `mod app_drawing_items_model;` |
| `crates/cad-app/src/command_id/ids.rs`（998 → 999 行） | 仅 `DrawModelItems` 文档注释：LINE/CIRCLE/ARC/ELLIPSE 与各类型尺寸 |
| `crates/cad-app/src/tests/drawing/mod.rs`（+3 行） | 注册 `mod model_items_curves;` |
| `crates/cad-app/src/tests/drawing/model_items_curves.rs`（新增，882 行） | 10 个契约测试（§4）；fixture 复制自 `model_items.rs`/`smart_dim.rs`，含 `MAKEDRAWING` 拟合视图与固定 0..100 手工视图两种 |
| `crates/cad-app/src/tests/drawing/model_items.rs`（137 行，**未改**） | 旧纯 LINE 回归测试保持原样（无整句消息断言，无需同步） |
| `crates/cad-app/src/tests/drawing/sheet_view_region.rs`（**未改**） | A3 用例（4 条线 × 4 实体 = 16、numeric 文本 5）在纯 LINE 路径下逐位保持，无需同步 |
| `crates/cad-cli-tools/tests/drawing_model_items.rs`（**未改**） | 公共 host controller 纯 LINE 用例保持（16 对象、numeric 文本 4、undo） |
| `AGENTS.md` | `DRAWMODELITEMS` 句更新为 LINE/CIRCLE/ARC/ELLIPSE 按类型写尺寸、同几何去重、同 `DRAWSMARTDIM` 投影/实体规则、>64 条/项 `drawitem.cap`、静态不关联 |
| `docs/compatibility.md` | 同步 `DRAWMODELITEMS` 能力描述（同上） |
| `docs/validation-mechanical-ui-r206-drawmodelitemscurves.md`（新增） | 本记录 |

## 2. 实现（先读实际源码后编辑）

### 2.1 抽取与旧 LINE 保持（`app_drawing_items_model.rs`）

- 原 `draw_model_items` 整体迁入新模块的 `impl Application`（Rust 允许跨模块 `impl`；调用点
  `app_drawing/drawing_create/drawing_command.rs:98` 不变）。`first_supported_view` 与
  `normal_faces_view` 仍留在 `app_drawing_items.rs`（`pub(crate)`）。
- 纯 LINE 路径逐步保持：
  - 前置错误 `drawing.no_sheet` / `drawing.no_view`、payload 校验、活动图纸/首个受支持视图/
    可见图层/`frozen` 过滤、`inside(paper_bounds ±1e-9)`、距离 `>1e-9`、端点按 paper 坐标字典序
    归一化后 `rounded(×1e6)` 去重、`plans.len() >= 64` 拒绝均在原位置；
  - 尺寸实体仍为 1 条尺寸线 + 2 条端标记 + 1 条 `{distance:.2}` 文本，`DIM_OFFSET=6` 法向偏移，
    `on_sheet` 双端点检查失败时翻到反侧，仍不行则跳过；
  - `push_paper_line`/文本沿用 `100 + entities.len()` 的 draw-order 序列；新实体 id 由
    `allocate_entity_id()` 按同一顺序分配；
  - 单事务 `"draw model items"`、单步 `DrawingUndoRecord { label: "draw model items" }`、
    `apply_drawing_changes_with_blocks_display_layers_and_layouts` 参数与 `publish_candidate` 不变；
  - 纯 LINE 成功诊断逐字保持（§3.1）；`count` 由 `entities.len()/4` 改为累计实际写入的尺寸数
    `written`，纯 LINE 每条尺寸仍写 4 实体所以数值相等。
- `saw_curve` 标记：只在实体通过 model-space/可见层/冻结过滤且几何为 CIRCLE/ARC/ELLIPSE 后置
  `true`（在退化/视图外校验之前）。因此：
  - 纯 LINE 模型（模型或可见层内没有曲线实体）仍走全部旧文案；
  - 存在可见曲线实体（即使它因退化/视图外被跳过）时使用几何措辞。
- 模型实体遍历顺序保持 `drawing.entities()`（`cad-db` 中按 `EntityId` 升序的 `BTreeMap`），
  plans 是 `enum ModelItem`，混合模型按模型实体序写尺寸。**未做** `VIEW_*`/`SECTION_*`/
  `DETAIL_*` 等复制层排除：与旧 `draw_model_items` 相同，只过滤 model space + 可见层 + 非冻结；
  若复制层在模型空间可见并投影进活动视图，同样参与本轮过滤/去重（既有行为，本轮不改）。

### 2.2 各类型投影、判定、去重与实体生成（与 `DRAWSMARTDIM` 同规则）

| 类型 | 校验/投影（逐项照抄 `DRAWSMARTDIM` 对应分支） | 视图内判定 | 去重键（`rounded = round(v×1e6)`） | 生成实体 |
|---|---|---|---|---|
| LINE | 模型距离有限且 `>1e-9`；`model_to_paper(start/end)` | 两端点 `inside` | `Line(ax,ay,bx,by)`（paper 端点按字典序归一化） | 尺寸线 + 2 端标记 + `"{distance:.2}"` 文本（原路径） |
| CIRCLE | 中心三分量有限；`radius` 有限且 `>1e-9`；`diameter=2r` 有限且 `>0`；`normal_faces_view`（单位法向平行 ±Z）；paper 中心 = `model_to_paper(center)`；radius point = `model_to_paper(center + (radius,0,0))`；paper 半径 = 中心到 radius point 的 paper 距离，有限且 `>1e-9` | paper 中心 `inside`（与 `DRAWSMARTDIM` 相同，**不**额外要求圆周或 radius point 在视图内） | `Circle(cx,cy,paper_radius)`（paper 中心 + paper 半径） | `diameter_dimension_entities(candidate, layout, paper_center, paper_radius, diameter)`：45° rim→rim+(4,4) 引线 + `"Ø{diameter:.2}"` 文本 |
| ARC | 中心三分量有限；`radius` 有限且 `>1e-9`；`start`/`sweep` 有限且 `|sweep|>1e-12`；`mid_angle=start+sweep/2` 有限；`normal_faces_view`；paper 中心 `inside`；`mid = arc_point(center, normal, radius, mid_angle)`；`paper_mid = model_to_paper(mid)`；paper 半径 = 中心到 `paper_mid` 的距离，有限且 `>1e-9` | paper 中心与 paper 弧中点均 `inside` | `Arc(cx,cy,mid_x,mid_y,start,sweep)`（paper 中心 + paper 弧中点 + 模型 start/sweep；包含 paper 中点以区分 ±Z 镜像弧） | `radius_dimension_entities(candidate, layout, (paper_mid.x,paper_mid.y), radius)`：`paper_mid`→`+(4,4)` 引线 + `"R{radius:.2}"` 文本 |
| ELLIPSE | 直接调用 `plan_ellipse_major_dimension(center, normal, major_axis, ratio, start, sweep, viewport)`：中心有限/长半轴有限且 `>1e-9`/`2·|major|` 有限/`ratio ∈ (0,1]`/start·sweep 有限/整圈判定 `|sweep| >= TAU-1e-9`/`normal_faces_view`/paper 中心与 ± 长轴端点 `inside`；`Err`（任意 `drawsmartdim.*` 码）直接跳过该实体 | planner 要求 paper 中心与 ± 长轴端点 `inside` | `Ellipse(cx,cy,major_x,major_y,diameter,ratio)`（paper 中心 + paper 正长轴端点 + 直径 + ratio） | `ellipse_major_dimension_entities(candidate, layout, &planned)`：paper 长轴端点→沿 paper 长轴方向外 4 mm 引线 + `"Ø{diameter:.2}"` 文本（helper 返回的 `DRAWSMARTDIM` 消息丢弃） |

- 非有限/退化/离面/视图外曲线静默跳过（与旧 LINE 跳过退化/视图外一致），不产生诊断；若最终
  `plans` 为空返回 `drawitem.nothing`，若全部 LINE 因 `on_sheet` 无法放置且无曲线可写也返回
  `drawitem.nothing`（均零写入；`drawitem.cap` 亦在任何写入前返回）。
- 曲线尺寸实体直接从 helper 取得（`Vec<DbEntity>`，2 条：引线 LINE + 值 TEXT），几何/文本/锚点
  与 `DRAWSMARTDIM` 单条选中时完全一致。helper 内部按自身局部 vec 把 draw_order 写成 100/101；
  新模块用 `push_rebased` 把它们重排到 `100 + entities.len()` 的运行序列（第一条曲线且此前无
  LINE 时仍是 100/101；混合/多条时全局单调，不重复）。`DRAWSMARTDIM` 本身未改。
- 曲线不检查引线/文本是否落在图纸纸张边界内（`DRAWSMARTDIM` 也未检查；LINE 保留既有
  `on_sheet` 偏移回退），多个曲线 leader/text 若重叠不处理（同 `DRAWSMARTDIM` 固定 anchor）。

## 3. 消息/诊断变化（旧 → 新）与旧测试同步

| 场景 | 旧消息/行为 | 新消息/行为 |
|---|---|---|
| 成功，纯 LINE 模型 | `DRAWMODELITEMS: wrote {count} linear dimension(s) on layout {n} from the visible model lines (static annotations; associative model items are NOT IMPLEMENTED)` | **逐字保持**（`count` 仍等于写入的尺寸数；诊断 code 仍 `drawing.model_items`） |
| 成功，含可见曲线实体 | — | `DRAWMODELITEMS: wrote {count} dimension(s) on layout {n} from the visible model geometry (static annotations; associative model items are NOT IMPLEMENTED)` |
| `drawitem.cap`，此前未见可见曲线 | `the active view has more than 64 visible model lines; DRAWMODELITEMS refuses rather than silently truncating` | **逐字保持** |
| `drawitem.cap`，已见可见曲线 | — | `the active view has more than 64 visible model items; DRAWMODELITEMS refuses rather than silently truncating` |
| `drawitem.nothing`（空 plans），纯 LINE/无可见曲线 | `the active view has no visible model lines to dimension` | **逐字保持** |
| `drawitem.nothing`（空 plans），已见可见曲线 | — | `the active view has no visible model geometry to dimension` |
| `drawitem.nothing`（无法放置），纯 LINE | `no visible model line could be placed on the sheet` | **逐字保持** |
| `drawitem.nothing`（无法放置），已见可见曲线 | — | `no visible model geometry could be placed on the sheet` |
| 其它前置拒绝 | `drawing.no_sheet`/`drawing.no_view` 原文 | 不变 |

旧测试核对：`tests/drawing/model_items.rs`、`tests/drawing/sheet_view_region.rs`、
`cad-cli-tools/tests/drawing_model_items.rs` 均**没有**整句诊断/消息断言（只断言对象数、revision、
实体数、文本、error 码），因此本轮无需修改任何旧测试；新增
`pure_line_model_items_keep_the_linear_dimension_diagnostic_verbatim` 精确锁定旧成功文案。
`AGENTS.md`、`docs/compatibility.md` 与 `command_id/ids.rs` 注释已按新能力同步（i18n 第 4073 行
`drawing.item.model_items.hint` 仍写 LINE，按本轮约束“无 i18n”未改；见 §6 风险）。

## 4. 新测试（`crates/cad-app/src/tests/drawing/model_items_curves.rs`）

| # | 测试 | 断言摘要 |
|---|---|---|
| ① | `model_items_writes_a_diameter_dimension_for_a_visible_model_circle` | 单个模型 CIRCLE r=5 → 2 个对象（leader LINE 在 `rim=center+paper_radius*(√2/2,√2/2)`，TEXT 在 `rim+(4,4)`）、draw_order 100/101、layer 0/paper、文本 `Ø10.00`、无 `R5.00`、revision +1、entity_count +2、`drawing.model_items` 含 `wrote 1 dimension(s)` 与 `visible model geometry`；Undo 后实体数回原且文本消失 |
| ② | `model_items_writes_a_radius_dimension_for_a_visible_model_arc` | ARC r=8、start 0、sweep π/2、+Z → leader 从 paper 弧中点（π/4 方向）到 `+(4,4)`，文本 `R8.00`，无 `Ø16.00`，draw_order 100/101，Undo 恢复 |
| ③ | `model_items_writes_a_major_diameter_for_a_visible_model_ellipse` | 全 ELLIPSE major_axis=(10,0,0)、ratio 0.5、sweep TAU → leader 从 paper 正长轴端点沿 paper 长轴方向外 4 mm，文本 `Ø20.00`，draw_order 100/101，Undo 恢复 |
| ④ | `model_items_processes_mixed_line_circle_arc_and_ellipse_in_model_entity_order` | 模型 id 10 LINE(100 长)+11 CIRCLE r5+12 ARC r8+13 ELLIPSE major 10；10 个对象顺序 `[line,line,line,text("100.00"), line,text("Ø10.00"), line,text("R8.00"), line,text("Ø20.00")]`，draw_order 100..=109 连续，全部 layer 0/paper；revision +1；诊断 `wrote 4 dimension(s)` + `visible model geometry`；Undo 后 10 个对象全消失、entity_count 回原 |
| ⑤ | `model_items_deduplicates_identical_projected_curves_across_types` | 两两相同的 CIRCLE/ARC/ELLIPSE（不同 id）→ 6 个对象，文本恰为 `["Ø10.00","R8.00","Ø20.00"]`，诊断 `wrote 3 dimension(s)` |
| ⑥ | `model_items_skips_a_curve_whose_centre_is_outside_the_view_and_writes_nothing` | 固定 0..100 手工视图，CIRCLE 中心 (200,200) → `drawitem.nothing` 且含 `no visible model geometry to dimension`；revision/entity_count 不变（零写入） |
| ⑦ | `model_items_skips_off_plane_outside_and_degenerate_curves_but_keeps_the_line` | 固定 0..100 视图：合法 LINE + 离面 CIRCLE（法向 X）+ 零半径 ARC + 长轴端点出界的 ELLIPSE → 只写 LINE 的 4 对象，文本 `["10.00"]`，无 `Ø*`/`R*` 文本；诊断 `wrote 1 dimension(s)` |
| ⑧ | `model_items_skips_circles_on_hidden_and_frozen_layers` | 隐藏层（layer 1 `visible:false`）上的 CIRCLE 不生成，只写 layer 0 LINE（4 对象、文本 `100.00`、无 `Ø10.00`）；`LAYVPI` 冻结 viewport 0 的 layer "1" 后同样只写 LINE（4 对象） |
| ⑨ | `model_items_refuses_more_than_sixty_four_visible_curve_items_without_writing` | 65 个不同位置 CIRCLE → `drawitem.cap` 且含 `more than 64 visible model items`；revision/entity_count 均不变（零写入） |
| ⑩ | `pure_line_model_items_keep_the_linear_dimension_diagnostic_verbatim` | 两条 LINE（100/60）→ 8 对象；`drawing.model_items` 消息与旧纯 LINE 整句完全相等（`wrote 2 linear dimension(s) ... visible model lines ...`） |

（另：旧 `model_items.rs` 两条测试与 `sheet_view_region.rs` A3 用例保持原断言，作为纯 LINE 回归。）

## 5. 主控验证命令（本 lane 全部 NOT RUN，**NOT VERIFIED**）

```bash
cargo test -p cad-app --lib draw_model_items --locked
cargo test -p cad-app --lib model_items --locked
cargo test -p cad-app --lib drawitem --locked
cargo test -p cad-app --lib sheet_view_region --locked
cargo test -p cad-cli-tools --test drawing_model_items --locked
cargo check -p cad-app --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-i18n.py
```

## 6. 风险点（如实记录；主控运行失败时请按此定位，**不要放宽断言**）

1. **未运行**：所有断言与编译结果来自只读源码推导，全部 NOT VERIFIED。最大不确定性：新模块的
   导入/借用/`let-else` 语法、clippy 对混合匹配的细节、测试 fixture 中 `MAKEDRAWING` 拟合后的
   paper 坐标；如编译/测试失败请把输出发回本 lane 修正。
2. **`draw_order` 重排**：曲线 helper 返回 100/101，新模块重排到运行序列（混合用例断言 100..109）。
   若主控认为应保留 helper 原始 100/101 或按类型分带，请只调整 `push_rebased` 与用例 ④ 的
   expected 数组，几何/文本/引线断言不受影响。
3. **曲线错误被折叠为跳过**：`plan_ellipse_major_dimension` 的 `drawsmartdim.*` 错误仅用于跳过该
   实体，不向 `DRAWMODELITEMS` 返回；CIRCLE/ARC 复制了 `DRAWSMARTDIM` 的有限/退化/离面判定。
   若主控期望某个退化曲线导致整命令拒绝，这与“跳过不可标注实体”的 LINE 先例不一致，需要明确。
4. **曲线 leader/text 不检查 on_sheet**：沿用 `DRAWSMARTDIM` 固定 anchor；视图边缘的圆/弧/椭圆
   引线可能略超出纸张边界，且多个引线可能重叠。测试未覆盖重叠/贴边。
5. **复制图层未排除**：`DRAWMODELITEMS` 仍不调用 `is_model_source_layer`；可见的 `VIEW_*` 等模型
   空间副本可能被当作模型几何标注（旧 LINE 行为，本轮未改，已记录）。
6. **i18n hint 未同步**：`crates/cad-ui-core/i18n/{zh-CN,en}.json` 的
   `drawing.item.model_items.hint` 仍描述“每条可见模型 LINE”；按本轮“无 i18n”约束未改，需后续轮次
   或主控另行同步（测试文件未断言该 hint）。
7. **仅 Rust 契约层**：无 UI 截图、无真实 GPU/宿主运行；`DRAWMODELITEMS` 的 paper 实体/撤销/诊断
   均为 `cad-app` 单元测试范围，`cad-cli-tools` 公共 host controller 仍只跑旧纯 LINE 用例。
