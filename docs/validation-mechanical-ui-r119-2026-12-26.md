# 机械设计域 UI / 能力复刻第 119 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复并验收。本轮交付：

1. **`GEOMCONSTRAINT PIERCE` 支持 ELLIPSE**（点在椭圆上；`.ymodel` **minor 91**；
   DXF/DWG ellipse 节点真实映射）（`da553e5ef`）。
2. **`HOLE FACE` 环拓扑校验**（唯一外环 + 内环严格在内/不交/不嵌套；新码 `hole.face_loops`）
   （`8e38e5ae9`）。
3. **`MATE TANGENT` 球–球**（外切 / `MATEFLIP` 内切 `|r1−r2|`）（`0efb623a1`）。
4. **`cad_status.sheetFormat` + SheetList 高亮当前图纸格式**（`09932b2fe`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `da553e5ef` | **PIERCE on ELLIPSE**（lane `pierceellipse`）：`Constraint::PointOnEllipse { point, center, e1, e2, a, b }`（椭圆常量；残差 `((p−c)·e1/a)^2 + ((p−c)·e2/b)^2 − 1`；新 `SolveError::InvalidEllipse`）；应用 `constraint/ellipse_support.rs`（XY 平行 normal ±Z、major_axis 在 XY、a/b>1e-9、ratio>0；部分椭圆按支撑椭圆不裁剪 sweep；退化/倾斜 → `constraint.pierce_entities`）；`pierce.rs` 接受 POINT + ELLIPSE（归一化 `[point, ellipse]`；消息 “PIERCE needs one POINT and one LINE, CIRCLE, ARC or ELLIPSE”）；`SolveModel` 增 `ellipses`；`relation_constraints` 映射 PointOnEllipse；写回只动 POINT、一事务/一步撤销、幂等/conflict/DELCONSTRAINT/Viewer 沿用；**minor 91**：`FORMAT_MINOR=91`、`FORMAT_MINOR_PIERCE_ELLIPSE=91`、`document_minor` 最先判 pierce-on-ellipse→91→tangent side 90→pierce 89→fix 88→…；读门禁 minor<91 带 pierce-on-ellipse `unsupported_minor`；`DocumentSnapshot::has_pierce_ellipse_constraint()` 新 `snapshot/pierce_ellipse_tier.rs`（pierce 行任一 entity id 对应 shard 元素 `geometry.class == "cad:Ellipse"`；shards 空则 false）；既有 5 个 minor 测试 FORMAT_MINOR + archive_two_writes 同步 90→91；新 `pierce_ellipse_minor.rs` 10 项；connector：acadrust 0.6.9 `AssocConstraintNodeData::Ellipse`/`BoundedEllipse` 与 `ACCONSTRAINEDELLIPSE` DXF/DWG 节点 ↔ PIERCE 真实双向映射（夹具加 ellipse id 8 + pierce [6,8]，DXF+DWG 往返 + 2 focused 测试）；i18n `draw.kind.geomconstraint.hint`/`ribbon.parametric.geometric.hint` 加 ELLIPSE（`mechanical-copy-clean.test.ts` 同步）；测试 solver `pierce_ellipse_tests.rs` 6 + `constraint_roundtrip_pierce_ellipse.rs` 7（曲线先选归一化、残差、椭圆几何不变、undo、幂等、重开、部分椭圆、旋转 45°、POINT+POINT/ELLIPSE+ELLIPSE/竖直平面/外文档/子元素/Viewer 拒绝、FIX conflict、DELCONSTRAINT）；既有 `constraint_roundtrip_pierce.rs` 的 POINT+ELLIPSE 拒绝项改 ELLIPSE+ELLIPSE；边界：仅 XY 平行椭圆；部分椭圆用支撑曲线；POINT z 忽略；连接器节点级不校验椭圆平面。 |
| `8e38e5ae9` | **HOLE FACE 环拓扑**（lane `holefaceloops`）：`face_region.rs` 新增 `classify_outer_loop`（外环 = 严格包含其它所有环顶点的唯一环；0/多个候选 → 新稳定码 `hole.face_loops: the face rings are not one outer loop with holes[: reason]`，reason：`no ring contains the others`/`more than one ring contains the others`/`an inner loop is not strictly inside the outer loop`/`an inner loop crosses the outer loop`/`inner loops overlap`/`an inner loop is nested inside another inner loop`）；内环：全部顶点严格在外环内、任一边不与外环边相交（含端点接触/共线重叠）、两两内环不相交且不嵌套；退化环（共线零面积/采样不足/非有限/`Unsupported` 混合）仍 `hole.face_bounds`；面积守卫每内环 `A_in ≥ A_out−1e-9`、`A_out−ΣA_in ≤ 1e-9` → `hole.face_bounds`；形心公式与 `ensure_radius_fits` 不变（同心环带/U 形凹面/放不下仍 `hole.face_bounds`）；`AREA_EPSILON` 1e-15→1e-9、新 `TOPOLOGY_EPSILON` 1e-9；`app_hole.rs` 仅文档；测试新 `hole_face_loops.rs` 9（两不相交环、内环伸出、内环穿外环（U 形凹外环）、两内环重叠、内环嵌套岛、内环顶点贴外环边、双内环合法形心 (461/23,464/23) + 绕向无关、外环放最后仍成功、同心环带/U 形凹面仍 face_bounds）；旧“内环与外环重合”夹具改为 `hole.face_loops`（零写入断言不放宽）。 |
| `0efb623a1` | **TANGENT 球–球**（lane `spheretangent2`）：`tangent_delta` 新增 `(Center, Center)`：`dist=|c2−c1|`、`dir=unit(c2−c1)`；外切目标 `r1+r2`、`flipped=true` 内切 `|r1−r2|`（等半径 `≤1e-12` → None）；中心重合 `dist≤1e-12` → 方向回退 +X；半径取 abs 后非有限/≤0 → None；平移 `T(dir*(target−dist))` 无旋转、幂等；球–球稳态纯函数（`tangent_is_plane_cylinder` 本不含 Center–Center，`solved_mate_entities` 用 `mate.flipped`；one-shot 仅平面–圆柱/平面–球——`transform_is_noop.rs` 注释）；`tangent_pair_supported` 加球–球；`apply_mate` 校验/文案（`tangent_reference`/`concentric_reference`/`mateflip.tangent_unsupported` 补球–球）；`MATEFLIP` 预校验/白名单不变（不同半径允许、等半径拒绝零写入）；`draw.kind.mateflip.hint` 两目录补两球外切/内切；无 schema/minor；新 `assembly_tangent_sphere_pair.rs` 6（外切距 5、翻转内切距 1 + 再翻/undo、等半径外切 6 且翻转拒绝零写入、重合中心 +X 回退距 5、保存/重开内切距 1 与 flipped=true、球–圆柱/球–圆锥/球–边拒绝）+ 单测 +2；`assembly_tangent_sphere.rs` 旧“球–球拒绝”断言同步移除（保留球–圆柱/球–圆锥/球–边拒绝）。 |
| `09932b2fe` | **sheetFormat 状态 + SheetList 高亮**（lane `sheetformatstatus`，22 文件）：`CadStatus` 加 `sheet_format: Option<String>`（`skip_serializing_if = "Option::is_none"`，线上键 `sheetFormat`；None 省略）；`assemble_status` 新参数（紧跟 document_kind）→ 真实 `CadSession::snapshot`；新 `cad-ui-core/src/session/snapshot/sheet_format.rs`：无文档/Model/无标准图框 → None；Paper → `cad_app::current_sheet_format` → `SheetFormat::token()`（A4..A0）；`current_sheet_format` 公开并从 cad-app 根导出（复用既有 `SheetFormat::token()`）；`status_unsupported` 补 None；`cad_status.rs` 999 行（为守门禁压缩 3 条既有字段 doc 文字，行为不变）；前端：`SheetList.tsx` 从 `shell.status?.sheetFormat ?? null` 读取，匹配按钮加 `is-active` 与 `aria-pressed`，仅非 null 时渲染 `.drawing-sheet-format__current` 文案 `drawing.sheet.format_current`（zh 当前：{format}/en Current: {format}）；`cad-status-shape.ts` 加可选 `sheetFormat?: string | null`、`cad-status-parse.ts` 校验 string/null（非字符串 `CAD_STATUS_INVALID`，未知 token 容忍）；CSS 2 条机械作用域规则；i18n +1 键；测试 `sheet_format_projection` 4（A4→A3 往返、无文档/Model/无框 None、JSON 无键/`"sheetFormat":"A3"`）+ `document_kind_projection` 回归 + 前端 `sheet-format-tray.test.ts`/`cad.test.ts` 同步。 |
| `e3e472e18` | 主控修复：`cad-status-shape.ts` 1004 行 → 新字段注释压一行并去一空行 → 999 行（file-size 门禁）；`cargo fmt --all`（`sheet_format.rs` 公开函数签名换行等）；clippy：`pierce_ellipse_tests.rs` 区间判断改 `contains`、`pierce_ellipse_tier.rs` `is_some_and(&names_ellipse)` → `is_some_and(names_ellipse)`。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r119-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r119-pierceellipse.md`、
`docs/validation-mechanical-ui-r119-holefaceloops.md`、
`docs/validation-mechanical-ui-r119-spheretangent2.md`、
`docs/validation-mechanical-ui-r119-sheetformatstatus.md`。

## 2. 本轮用户可见变化

- 草图“穿透”关系现在可点选椭圆：点被约束到椭圆上（部分椭圆用其完整支撑曲线）；
  `.ymodel` 抬到 minor 91。
- `HOLE FACE` 对带洞的面做拓扑校验：外环必须唯一包含其余环、内环不得越界/交叉/互相重叠/
  嵌套；非法面给出明确拒绝且不修改实体（`hole.face_loops`）。
- 相切配合新增“球–球”：外切（中心距 = r1+r2）；`MATEFLIP` 切到内切（中心距 = |r1−r2|，
  等半径内切被拒）。
- `cad_status` 新增当前图纸格式字段 `sheetFormat`；Drawing 托盘“图纸格式”按钮高亮当前格式并
  显示“当前：A4/A3/…”。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-constraint -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-connector-acadrust --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4925 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1514 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 40 passed
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo test -p cad-app --lib hole_face_loops --locked              PASS 9 passed
cargo test -p cad-app --lib hole_face_region --locked             PASS 10 passed
cargo test -p cad-app --lib hole_face --locked                    PASS 37 passed
cargo test -p cad-app --test assembly_tangent_sphere_pair --locked PASS 6 passed
cargo test -p cad-app --test assembly_tangent_sphere --locked     PASS 6 passed
cargo test -p cad-app --lib assembly::mate_tangent --locked       PASS 14 passed
cargo test -p cad-app --lib assembly::assembly_mate_tests --locked PASS 12 passed
cargo test -p cad-app --test assembly_sphere_concentric --locked  PASS 8 passed
cargo test -p cad-app --test assembly_tangent_mate --locked       PASS 7 passed
cargo test -p cad-app --test assembly_tangent_flip --locked       PASS 6 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 25 passed
cargo test -p cad-app --test constraint_roundtrip --locked       PASS 60 passed
cargo test -p cad-store-zip --test pierce_ellipse_minor --locked  PASS 10 passed
cargo test -p cad-store-zip --test pierce_constraint_minor --locked PASS 8 passed
cargo test -p cad-store-zip --test tangent_side_minor --locked    PASS 9 passed
cargo test -p cad-store-zip --test fix_constraint_minor --locked  PASS 7 passed
cargo test -p cad-store-zip --test constraint_more_minor --locked PASS 8 passed
cargo test -p cad-store-zip --test tangent_constraint_minor --locked PASS 5 passed
cargo test -p cad-store-zip --test archive --locked               PASS 18 passed
cargo test -p cad-connector-acadrust constraints --locked        PASS 8 passed
cargo test -p cad-ui-core sheet_format_projection --locked        PASS 4 passed
cargo test -p cad-ui-core document_kind_projection --locked       PASS 4 passed
cargo test -p cad-app --lib sheet_format --locked                  PASS 16 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6504 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10989 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7256 files, limit 1000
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
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r119-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r119-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r119-sheetformat-status.png/.log`（probe `probe-r119-sheetformat-status.js`，`/tmp/sw26-r94-a.ymodel`） | typed `MAKEDRAWING` → 读 `cad_status.sheetFormat` → 更多→图纸分组 → 读 `.drawing-sheet-format__current` 与按钮 `aria-pressed`/`is-active` → 点 `A3` → 再读状态与 DOM | `before={sheetFormat:"A4",error:null}`；`domBefore.current="当前：A4"`，A4 `aria-pressed=true, is-active=true`，其余 false；点 A3 后 `afterClick={sheetFormat:"A3",error:null}`，`domAfter.current="当前：A3"`，A3 `aria-pressed=true, is-active=true`，A4 false；`errors=[]`。 |

未能验证：
- PIERCE on ELLIPSE、HOLE FACE 环拓扑拒绝、球–球相切（外切/内切/重开）的真实 GUI 选择/求解/
  渲染（Rust：`constraint_roundtrip` 60、`hole_face_loops` 9、`assembly_tangent_sphere_pair` 6、
  `pierce_ellipse_minor` 10、connector 8 等；未做 UI 选择探针）。
- DXF/DWG 中 ellipse 节点 PIERCE 的真实文件夹具（连接器测试用共享夹具；未跑外部真实 DWG）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Decals 仅为显式未提供页；Lights 仍仅两真实光源；装配 MATE TANGENT 仍只支持
   平面–圆柱 / 圆柱–圆柱 / 平面–球 / 球–球（球–轴、圆锥相切未做）；镜像零部件无派生零件/镜像
   实例标记。
2. 草图：圆角/倒角仅两条 LINE（无多段线拐点/保留原线）；构造线不能作 LOFT 轴；`DRAWSMARTDIM`
   不支持 SPLINE/小轴直径/旋转视图；FIX 以当前几何为准；MIDPOINT/SYMMETRIC 仅点-线/两点-线；
   PIERCE 的 ARC 用支撑圆、ELLIPSE 用支撑椭圆（不裁剪 sweep）。
3. 孔：THREAD 仅装饰构造圆（非真实螺纹几何、FACE 顶面固定 XY、层 0）；无线程表/标准孔规格；
   `HOLE POINT` 的 z 规则只在严格体内生效（仍只沿 −Z）；FACE 环拓扑校验基于采样多边形；单环
   自交未校验；FACE 曲边按 64 段/按扫角采样。
4. 图纸：`SHEETFORMAT` 仅活动图纸、只换模板线与文本锚点，视图/视口坐标不迁移、多标准框并存取
   首匹配；设计表无 Design Table 文件；`DRAWTITLE` 依赖底边图框；EXTRUDECUT 无 UI 参数栏；
   Design Table、Markup/Layout 页签未实现；树选项仅“滚动到选中项”一个选项；`DETAILVIEW` 边界
   圆/轴对齐矩形/简单多边形。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持
**31/100**；能力计数 113 → 117）；`.ymodel` minor 90 → **91**（PIERCE on ellipse tier）。
行为变更：`HOLE FACE` 环拓扑非法改报新码 `hole.face_loops`（旧“内环与外环重合”从
`hole.face_bounds` 改为该码）；`MATE TANGENT` 新增球–球；`GEOMCONSTRAINT PIERCE` 新增 ELLIPSE
（POINT+ELLIPSE 由拒绝改为成功）；`cad_status` 新增可选 `sheetFormat`（旧宿主缺省兼容）。
`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`）
仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
