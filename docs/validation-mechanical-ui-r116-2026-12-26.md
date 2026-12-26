# 机械设计域 UI / 能力复刻第 116 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复并验收。本轮交付：

1. **TANGENT 约束持久化 side**（行 `value` ±1；`.ymodel` **minor 90**）（`478e0799e`）。
2. **`HOLE FACE` 面积形心 + 孔圆完全在面内校验**（新码 `hole.face_bounds`）（`a1af05808`）。
3. **`LAYOUTMERGE` 维护 `SHEET n/N`** + **Drawing 托盘图纸格式按钮**（`46ba7e061`）。
4. **`DETAILVIEW RECT x1 y1 x2 y2`** 矩形局部视图（`3a223ad7d`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `478e0799e` | **TANGENT side**（lane `tangentside`，25 文件）：域 `ConstraintRow` 的 tangent `value` 允许 `Some(±1.0)` 或 `None`（0/2/NaN → `constraint.value`；旧 None 兼容）；`cad-constraint` `Constraint::Tangent.side: Option<f64>`（`Some(s)` → 有符号残差 `signed − s·r`；`None` → 由当前几何推导 `signed<0 → −1` 否则 `+1`，旧行为）；新 `crates/cad-constraint/src/tangent_side_tests.rs`（`tests.rs` 972 行接近 1000 拆出）；应用层 `tangent.rs`/`sketch_constraint.rs`/`selection_lines.rs`：创建时按当前几何存入 side（`ConstraintRelation.value = Some(±1)`、行 value 同），`relation_constraints` value→side（非法值 `constraint.tangent_side`，None 透传），重复施加同一 pair 刷新 side（替换旧关系，只留一条，测试钉住）；**minor 90**：`FORMAT_MINOR_TANGENT_SIDE=90`、`FORMAT_MINOR` 89→90；`DocumentSnapshot::has_tangent_side()` 新 `crates/cad-db/src/snapshot/tangent_side_tier.rs`；`document_minor` 最先判 side→90、再 89/88/87/86；读门禁 minor<90 含带 value tangent 行 → `unsupported_minor`；`minor.rs`/`format_minor_plain.rs`/链断言同步；新 `crates/cad-store-zip/tests/tangent_side_minor.rs` 9 项；既有 minor 测试 FORMAT_MINOR 断言同步（tangent/constraint_more/fix/pierce/archive）；connector：导入仍 value None、导出按 entities/几何（不写 side、不把 ±1 当半径/距离），新带 side 导出再导入为 None 测试；前端/语法不变；新 `constraint_roundtrip/constraint_roundtrip_tangent_side.rs` 并注册；风险（已写文档）：半径无正号约束，存储 side 与当前几何相反且无半径驱动时最小范数解可能取负半径 → 写回 `constraint.radius_invalid`；`install_snapshot` 只校验可解不写回几何（既有）。 |
| `a1af05808` | **HOLE FACE 面积形心 + 面内校验**（lane `holeface`，5 文件）：`crates/cad-app/src/app_hole.rs`（804 行）FACE 中心改面积形心，删除旧边界取样平均 `face_centroid`；新 `app_hole/face_region.rs`（490 行）：每环采样成闭合点列（Line 端点；Circle 64 段；Arc `ceil(64·sweep/2π)` 段；仅 Unsupported 环 → 既有 `hole.face_empty`，混合 → `hole.face_bounds`），投影到面平面，shoelace 有符号面积/形心；`|A|` 最大环为外环、其余为内环：`C=(A_out·C_out−ΣA_in·C_in)/(A_out−ΣA_in)`、`A_i=|signed area|`（绕向无关；零/退化/非有限面积 → `hole.face_bounds`）；孔半径 `r = max(主孔径/2, CBORE 径/2, CSINK 口径/2)`；中心须在外环内且所有内环外（奇偶），到所有环所有边距离 ≥ `r−1e-9`；不符 → **新码 `hole.face_bounds: the hole (radius {r:.2}) does not fit inside the face boundary`**，在内核/事务前拒绝零写入；其余几何/选项/调用序列/写入/undo/outcome/诊断逐字沿用；`HOLE POINT` 等不变；新 `crates/cad-app/src/tests/drawing/hole_face_region.rs` 9 项（矩形回归；L 形面积形心 (5/3,5/3) vs 旧平均 (2,2)；偏置内孔环带成功（中心 7703/391）；孔 r=15 撞内环拒绝；r=25 越外环拒绝；同心内环使形心落在内环 → 拒绝；U 形凹面形心在材料外拒绝；CBORE/CSINK 最大半径（r=0.6 拒绝 / CBORE 0.4 成功 / CSINK mouth 0.6 拒绝）；共线零面积/混合环拒绝；拒绝均断言 revision/undo/实体/内核调用零变化）；既有 `hole_face.rs`/`hole_face_features.rs` 未改并保持通过。 |
| `46ba7e061` | **LAYOUTMERGE 页码维护 + 图纸格式按钮**（lane `sheetformatpolish`）：`crates/cad-app/src/app_layout/layout_command.rs`（649 行）Merge 分支：读源码确认合并移动源 paper 实体并删源 layout（N→N−1）；先在 scratch clone 上以同批次形状执行合并（同 transaction、不发布、不进 history），调 `renumber_sheet_titles(&probe, remaining_layouts)` 得到重编号，再折进真实一次 `apply_drawing_changes_with_blocks_display_layers_and_layouts`：被改写 TEXT 若为被移动行则合成一条 entity change（避免同实体改两次 Invariant），否则额外 change；一次 revision/一个 ChangeSet/一个 undo 记录（label 仍 `layoutmerge`）；undo 补丁：移动行 before=源空间旧文本/after=目标空间新文本、额外重编号 TEXT 追加 before/after；`layout_patches` 仍只源删除；诊断/objects 不变（`moved_count`=objects.len()）；边界：合并后同锚点两套标题只有 id 最小的一条重编号（`field_entity` 按 EntityId 升序取第一锚点 TEXT），另一条保留旧页码；自定义/缺锚点照 helper；新 `crates/cad-app/src/tests/drawing/layout_merge_numbers.rs` 6 项 + 注册（2→1 `SHEET 1/1`；3 张第 3 并入第 1 → `1/2`+`2/2`；第 1 并第 2 第一锚点边界；自定义标题；无标题栏跳过/陈旧页码更正；same_layout 拒绝零写入 + undo/redo）；既有 `layout_commands` 44 项保持。前端：`apps/desktop-ui/src/domains/drawing/SheetList.tsx` 新增“图纸格式”行（5 个 `.drawing-sheet-format__button` A4..A0，aria `drawing.sheet.format_action` 带 `{format}`，`disabled={activeSheet===null}`，点击 `run('SHEETFORMAT <fmt>')` 单 invoke 漏斗，不本地乐观改状态；`shownHostError` 前缀由 `layout.` 扩为 `layout.`/`drawing.`）；`style.css` 4 条机械作用域规则；i18n `drawing.sheet.format`（图纸格式/Sheet format）与 `drawing.sheet.format_action`（将活动图纸改为 {format}/Change the active sheet to {format}）；新 `apps/desktop-ui/test/sheet-format-tray.test.ts` 4 项。 |
| `3a223ad7d` | **DETAILVIEW RECT**（lane `detailrect`，14 文件）：语法 `DETAILVIEW RECT x1 y1 x2 y2`（RECT 大小写不敏感、恰 4 个有限数；缺/多/非数/NaN/inf → `drawing.detail_argument: DETAILVIEW RECT takes four finite model values (x1 y1 x2 y2); got <text>`；圆形解析/文案逐字不变；`DETAILVIEW 1 2 3 4 5` 仍拒绝）；payload `DetailViewInput` 改枚举 `Circle { center, radius }` / `Rect { min, max }`（`CommandPayload::DetailView` 变体名/`command_payload.rs` 行数不变；全部构造点同步；错 payload 文案 `DETAILVIEW takes a DetailViewInput circle or rect payload`）；校验 `drawing.detail_rect`（非有限、宽/高 ≤1e-9、`x1>=x2`/`y1>=y2`；不要求落模型 bounds，照圆形；整体在外 → `detail_empty`；沿用 `drawing.no_sheet`/`no_view`/`detail_limit`）；裁剪 Liang–Barsky 轴对齐矩形（同圆形策略只处理 Model 空间 LINE+POLYLINE，逐段不合并；丢弃 POINT/CIRCLE/ARC；退化段在内保留 (0,1)、在外 None）；写出 `DETAIL_<id>` 层 4 条闭合边界 LINE（`(x1,y1)-(x2,y1)-(x2,y2)-(x1,y2)`，Model，draw_order 8000+index，接在裁剪副本后）+ `DETAIL A`（Paper/layer0，位置沿用圆形固定锚点 A4=(164,52)）+ 裁剪副本 + `DETAILMARK_<n>` 层 4 条矩形标记 LINE（9600..9603）+ 父视图 `A` 标签（9610，矩形右上角投影后沿 45° 外移 2 mm；圆形原 45° 圆周点规则不变）；viewport 带逻辑/`detail_band_split`/跨图纸冻结/一事务一步撤销/`outcome.objects`/诊断 `drawing.detail_created`（矩形消息以 `DETAILVIEW RECT:` 开头，圆形逐字不变）；i18n `drawing.detail_panel.hint` 两目录补 RECT 语法；新 `detail_rect.rs` 6 项 + `detail_arguments.rs` 3 项；既有 detail/detail_view/multisheet/sheet_view_region 测试同步。 |
| `feb40b456` | 主控 clippy 修复：`detail_rect.rs` 手写区间判断改 `RangeInclusive::contains`；`hole_face_region.rs` `plane_face(0, *cycle)` → `plane_face(0, cycle)`（explicit_auto_deref）。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r116-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r116-tangentside.md`、
`docs/validation-mechanical-ui-r116-holeface.md`、
`docs/validation-mechanical-ui-r116-sheetformatpolish.md`、
`docs/validation-mechanical-ui-r116-detailrect.md`。

## 2. 本轮用户可见变化

- 草图相切关系记住“在哪一侧”：以后其它尺寸/约束变动时尽量保持在相切那一侧（旧文档仍按当前
  几何推导）；重开保留该侧。`.ymodel` 抬到 minor 90。
- `HOLE FACE` 的孔心改成面的**面积形心**（凹面/带孔面不再偏出材料），并把孔圆完全落在面内当
  作硬性校验：放不下的孔给出明确拒绝且不修改实体。
- 合并图纸（`LAYOUTMERGE`）后剩余图纸的 `SHEET n/N` 自动重排；Drawing 托盘的图纸区多了
  “图纸格式”按钮行（A4…A0），点击即把活动图纸换幅面。
- 局部视图支持矩形边界：`DETAILVIEW RECT x1 y1 x2 y2`，父视图上有对应矩形标记与“A”标签。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-constraint -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-connector-acadrust -p cad-host --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4887 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1504 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo test -p cad-app --lib layout_merge_numbers --locked         PASS 6 passed
cargo test -p cad-app --lib layout_commands --locked              PASS 44 passed
cargo test -p cad-app --lib sheet_numbers --locked                PASS 8 passed
cargo test -p cad-app --lib layoutmerge --locked                  PASS 8 passed
cargo test -p cad-app --lib hole_face_region --locked             PASS 9 passed
cargo test -p cad-app --lib hole_face --locked                    PASS 26 passed
cargo test -p cad-app --lib hole_point --locked                   PASS 5 passed
cargo test -p cad-app --lib detail_rect --locked                  PASS 6 passed
cargo test -p cad-app --lib detail --locked                       PASS 14 passed
cargo test -p cad-ui-core detail_arguments --locked               PASS 3 passed
cargo test -p cad-app --test drawing_detail_view --locked         PASS 1 passed
cargo test -p cad-domain constraint --locked                      PASS 18 passed
cargo test -p cad-constraint --lib --locked                       PASS 34 passed
cargo test -p cad-store-zip --test tangent_side_minor --locked    PASS 9 passed
cargo test -p cad-store-zip --test tangent_constraint_minor --locked PASS 5 passed
cargo test -p cad-store-zip --test constraint_more_minor --locked PASS 8 passed
cargo test -p cad-store-zip --test fix_constraint_minor --locked  PASS 7 passed
cargo test -p cad-store-zip --test pierce_constraint_minor --locked PASS 8 passed
cargo test -p cad-store-zip minor --locked                        PASS（1+2+1+3 passed）
cargo test -p cad-store-zip --test archive --locked               PASS 18 passed
cargo test -p cad-app --test constraint_roundtrip --locked       PASS 53 passed
cargo test -p cad-connector-acadrust constraints --locked        PASS 6 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6484 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10974 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7228 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-tauri-capabilities.py                       PASS（静态文本检查）
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 事件由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r116-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r116-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r116-sheetformat-tray.png/.log`（probe `probe-r116-sheetformat-tray.js`，`/tmp/sw26-r94-a.ymodel`） | typed `MAKEDRAWING` → 点托盘管理器 `drawing.sheets` → 读 `.drawing-sheet-format` 行 → 点“将活动图纸改为 A3” → 读 `cad_status` | `sheetsTab=true`、`formatRow=true`、`label="图纸格式"`；buttons `[{label:"将活动图纸改为 A4",text:"A4",disabled:false}… A3/A2/A1/A0 同]`；`a3=true`；点击后 `statusError=null`、`errors=[]`。 |

未能验证：
- TANGENT side 持久化、`HOLE FACE` 面积形心/面内拒绝、`DETAILVIEW RECT`、`LAYOUTMERGE` 重编号
  的真实 GUI 选择/渲染（Rust：`constraint_roundtrip` 53、`hole_face_region` 9、`detail_rect` 6、
  `layout_merge_numbers` 6 等；未做 UI 选择探针）。
- `SHEETFORMAT` 按钮点击后的幅面像素（探针只证明按钮存在、可点、命令被接受无错误；幅面几何
  由 Rust `sheet_format` 15 项与 r115 探针覆盖）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Decals 仅为显式未提供页；Lights 仍仅两真实光源；装配 MATE TANGENT 仍只圆柱面
   （圆锥相切未做）；同心不支持球面；镜像零部件无派生零件/镜像实例标记。
2. 草图：圆角/倒角仅两条 LINE（无多段线拐点/保留原线）；构造线不能作 LOFT 轴；`DRAWSMARTDIM`
   不支持 SPLINE/小轴直径/旋转视图；FIX 以当前几何为准；MIDPOINT/SYMMETRIC 仅点-线/两点-线；
   PIERCE 的 ARC 用支撑圆。
3. 孔：无线程/标准孔规格；`HOLE POINT` 忽略点 z；FACE 的曲边环按采样多边形（弦高近似）、
   外环取 |A| 最大环不校验嵌套/重叠；孔不校验 3D 体内 z 方向。
4. 图纸：`SHEETFORMAT` 仅活动图纸、只换边框/标题栏线（视图框线/视图坐标不迁移）、多标准框并存
   取首匹配；设计表无 Design Table 文件；`DRAWTITLE` 依赖底边图框；EXTRUDECUT 无 UI 参数栏；
   Design Table、Markup/Layout 页签未实现；树选项仅“滚动到选中项”一个选项；`DETAILVIEW` 仅
   轴对齐矩形/圆（无旋转矩形、草图边界、圆角）。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持
**31/100**；能力计数 100 → 105，100 点刻度已在第 115 轮达到并继续累计）；`.ymodel` minor
89 → **90**（tangent side value）。行为变更：`HOLE FACE` 改面积形心并新增 `hole.face_bounds`
零写入拒绝（旧“取样平均、不校验在面内”描述被取代）；`LAYOUTMERGE` 现在同批/同 undo 重编号
剩余图纸 `SHEET n/N`；`GEOMCONSTRAINT TANGENT` 现在写入 side，重复施加刷新 side。插件
`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`）
仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
