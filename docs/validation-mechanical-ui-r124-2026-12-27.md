# 机械设计域 UI / 能力复刻第 124 轮验收（2026-12-27）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复并验收。本轮交付：

1. **`LOFT CLOSED`** 闭合放样（≥3 截面，首尾截面也相连、无端盖）（`c08625c61`）。
2. **`GEOMCONSTRAINT PIERCE` 的 ARC 按弧段**（不再支撑整圆；`.ymodel` **minor 96**）
   （`21c52343d`）。
3. **`HOLE FACE` 孔心材料归属精确点-环内**（Line/Circle/Arc 射线奇偶）（`1fff8a56f`）。
4. **配合面板翻转序号按宿主行 `id`**（修 r121 的 1024 行截断偏移边界）（`bf9af7f5a`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `c08625c61` | **LOFT CLOSED**（lane `loftclosed`，20 文件）：`LOFT` 可选 `CLOSED`（大小写不敏感，恰一 token；否则 `loft.argument: LOFT takes CLOSED or no argument; got {text}`）；`ARGUMENT_SELECTORS` +`LOFT`、新 `session/loft_arguments.rs`、`argument_command.rs` 分派、`session/mod.rs`；`CommandPayload::Loft(bool)`（`command_payload.rs` 997 行：压缩 `OffsetOptions` doc）；前端新 `argument-loft-grammar.ts` + `argument-commands.ts` 行（991 行）+ 三份 `Object.keys(ARGUMENT_COMMANDS)` 快照（243→244）；`loft_solid(sections, closed)`：侧带抽 `push_side_band`，闭合追加 `(n−1,0)` 侧带并**省略两端端盖**，开放路径面/三角/顶点顺序逐字不变；`loft_selected_profiles` 读 payload，`loft.closed_sections`（≥3 截面，先 `loft.profile_count`）；`loft.applied` 闭合追加说明；一事务/一步撤销；无 schema/minor；i18n `draw.kind.loft.hint` 两目录补 `LOFT CLOSED`/`loft.closed_sections`（`mechanical-copy-clean` 同步）；测试 `loft_closed.rs` 6 项（3 正方形 = 12 面（开放 10）、3 圆 = 144 面、扭转 20 面 + `loft.approx_side`、2 截面 + CLOSED `loft.closed_sections` 零写入、裸 LOFT 回归、开放对比）+ `loft_arguments.rs` 3 项 + 前端 `loft-closed-argument.test.ts` 3 项。 |
| `21c52343d` | **PIERCE ARC 弧段**（lane `piercearc`，多文件）：求解器新 `Constraint::PointOnArc { point, center, radius, start, sweep }` 残差 2 `p − q`（q = 弧段最近点：`v=p−c`、`dist=|v|`；`dist≤1e-12` → `q=c+r·dir(start+sweep/2)`；否则 `φ=atan2(v.y,v.x)`、`δ=wrap(φ−start)`；sweep≥0 `δ≤sweep`、sweep<0 `wrap(start−φ)≤|sweep|`、整圈 2π；范围内 `q=c+r·(v/dist)`，范围外取两弧端点较近者；非有限 → 新 `SolveError::InvalidArc`；弧常量、中心/半径变量；边界连续不可微）；映射 LINE→PointOnLine、CIRCLE→PointOnCircle、**ARC→PointOnArc**、ELLIPSE→PointOnEllipse（角度提取复用 r123 `arc_start_sweep`）；`pierce.rs` 无写回逻辑改动；**minor 96**：`FORMAT_MINOR_PIERCE_ARC=96`、`FORMAT_MINOR=96`、`document_minor` 最先判 96→95→…；读门禁新 `read/pierce_arc_gate.rs`（midpoint gate 前拒 `minor<96` 带 pierce-on-arc；`max_entry_bytes.rs` 990 行）；`has_pierce_arc_constraint()` 新 `snapshot/pierce_arc_tier.rs`（pierce 行任一 id class `cad:Arc`）；既有 10 个 minor 测试 FORMAT_MINOR 断言 95→96 + archive；新 `pierce_arc_minor.rs` 8 项；旧 roundtrip `pierce` 的 ARC 用例改弧段语义 + 断言；新 `constraint_roundtrip_pierce_arc.rs` 8 项（弧内径向、半圆外落端点（旧支撑圆会落 (−4.472,−2.236)）、FIX 弧内/外、整圈、幂等、undo、FIX 点+FIX 弧冲突零写入、DELCONSTRAINT）；connector：r123 `Geometry::Arc` 已有 → PIERCE ARC 用真实 ARC 节点（无源码改），新 `tests_export_constraints_pierce_arc.rs`（DXF 文本含 `ACCONSTRAINEDARC` 无 `ACCONSTRAINEDCIRCLE`、DWG 往返、ARC start/sweep 保留）；solver `pierce_arc_tests.rs` 7 项；旧文档语义变化已文档化。 |
| `1fff8a56f` | **HOLE FACE 孔心精确点-环内**（lane `holefaceinside`，8 文件）：新 `app_hole/face_inside.rs` `exact_point_strictly_inside_loop(loop, frame, point) -> Option<bool>`（2D 转换复用 `face_distance::{map_point,map_radius,exact_distance_to_loop}`、`arc_angles`/`frame_from`/`curve_direction_sign`；精确距离 ≤1e-9 → 边界 `Some(false)`；奇偶射线：5 个固定候选方向 `[0.0,0.1234567,0.371,0.613,0.947]` 依次试无退化方向；Line 半开规则；整圆两交点；Arc 两候选角 + `u∈[0,1)` 半开（u≈1 排除）；`Unsupported`/倾斜圆/退化/全退化 → `None` 回退采样）；`face_region.rs` `FaceRegion` 增 `center_inside: Vec<bool>`，`ensure_radius_fits` 改用它；`face_distance.rs` `map_point`/`map_radius` 提 `pub(crate)`；**环分类/简单性/采样/面积形心/边界距离保持**；无 schema/minor；新 `hole_face_inside.rs` 7 项（整圆 sliver 精确 true vs 采样 false、半圆退化射线、双弧整圆、反向绕向、Unsupported/倾斜/零半径/空环 → None、e2e 成功内圆环孔心、e2e 同心圆环中心在内环内拒绝）。 |
| `bf9af7f5a` | **配合面板翻转序号按行 id**（lane `matesindexfix`，4 文件，仅前端）：新 `assembly/mate-index.ts`（50 行）`mateSessionIndex(row, position)`：`row.id` 为非负安全整数（数值或全数字字符串）→ `id + 1`；否则兜底 `position + 1`；`MateList.tsx` map 内 `const index = mateSessionIndex(row, idx)`，按钮 `MATEFLIP ${index}`、aria `{ index }`；依据宿主 `mechanical.rs` 投影 `id = index as u64`（0-based 会话序号；tree parser 仅保留数值非负安全整数 id）；`DELMATE` 选择式删除未改；`assembly-mates-flip.test.ts` 123→157 行（helper 行为 + 源码断言同步）。 |
| `2afb5a72b` | 主控修复：`face_inside.rs` `dy.abs() < radius` / `>= radius` 半径 `&f64` 比较 → `*radius`（编译错）；`tests_export_constraints_pierce_arc.rs` 私有 `fn request` 经 crate 根 glob 导入与 `tests/mod.rs` 的 `fn request` 冲突（E0618）→ 改名 `arc_request`；`constraint_roundtrip_pierce_arc.rs` 两处 `assert_eq!(arc_of(...), fixed_arc)` 因求解器对 FIX 弧中心的 1e-16 级舍入失败 → 新 `assert_arc_close` 容差比较；`face_region.rs` 移除已不用的 `FaceRegion.center` 字段（dead_code）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r124-2026-12-27/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r124-loftclosed.md`、
`docs/validation-mechanical-ui-r124-piercearc.md`、
`docs/validation-mechanical-ui-r124-holefaceinside.md`、
`docs/validation-mechanical-ui-r124-matesindexfix.md`。

## 2. 本轮用户可见变化

- `LOFT CLOSED`：三个及以上闭合轮廓首尾相接的闭合放样实体（无端盖）。
- 草图“穿透”关系落在圆弧上时，点现在位于**圆弧段**上（弧外的点落到最近弧端点），不再
  落到支撑整圆上；旧文档 minor 89/95 的此类行在新读取器按新语义求解，新写出抬 minor 96。
- `HOLE FACE` 判断孔心是否在材料内改用精确曲线奇偶（圆弧/圆的面不再被多边形采样误判）。
- 配合面板逐行“翻转”按钮用宿主会话序号（截断/过滤时不会错位）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-constraint -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-connector-acadrust --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4976 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1532 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 63 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 711 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo test -p cad-app --lib loft_closed --locked                  PASS 6 passed
cargo test -p cad-app --lib loft --locked                         PASS 18 passed
cargo test -p cad-ui-core loft_arguments --locked                 PASS 3 passed
cargo test -p cad-ui-core the_snapunit_grammar --locked           PASS 1 passed
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked PASS 15 passed
cargo test -p cad-constraint pierce_arc_tests --locked            PASS 7 passed
cargo test -p cad-store-zip --test pierce_arc_minor --locked      PASS 8 passed
cargo test -p cad-store-zip --test archive --locked               PASS 18 passed
cargo test -p cad-app --test constraint_roundtrip pierce --locked PASS 22 passed
cargo test -p cad-connector-acadrust pierce_arc --locked          PASS 1 passed
cargo test -p cad-domain constraint --locked                      PASS 18 passed
cargo test -p cad-app --lib hole_face_inside --locked             PASS 7 passed
cargo test -p cad-app --lib hole_face --locked                    PASS 70 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6527 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10999 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7310 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-tauri-capabilities.py                       PASS（静态文本检查）
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。本轮开始前清理了
`target/debug/incremental`（释放约 52 GB；非代码改动）。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 事件由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r124-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r124-2026-12-27/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r124-loft-closed.png/.log`（probe `probe-r124-loft-closed.js`，`/tmp/sw26-r94-a.ymodel`） | typed（`cad_command` 原始调用，逐条读 `cad_status.error`）：`LOFT OPEN` → `LOFT CLOSED X` → `LOFT CLOSED`（无选择）→ `loft closed`（小写） | `LOFT OPEN` → `loft.argument: LOFT takes CLOSED or no argument; got LOFT OPEN`；`LOFT CLOSED X` → 同型 `loft.argument`；`LOFT CLOSED` → `loft.profile_count: LOFT needs at least two closed profiles, got 0`（参数语法通过、进入执行；先选择数检查）；`loft closed` 同错误（CLOSED 大小写不敏感）。 |

未能验证：
- `LOFT CLOSED` 实际闭合放样实体（≥3 截面）在真实 GUI 的选择/生成/渲染（Rust：`loft_closed`
  6、`loft` 18、`loft_arguments` 3、前端 `loft-closed-argument.test.ts`；未做 UI 选择探针）。
- PIERCE 圆弧段、HOLE FACE 精确点-环的真实 GUI 选择/求解/渲染（Rust：`pierce_arc_tests` 7、
  `constraint_roundtrip_pierce_arc` 8、`pierce_arc_minor` 8、connector 往返、`hole_face_inside` 7、
  `hole_face` 70；未做 UI 选择探针）。
- 配合面板在 1024 行截断树下的真实点击（前端 helper + 源码断言；未做含 >1024 行的 UI 探针）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Decals 仅为显式未提供页；Lights 仍仅两真实光源；装配 MATE TANGENT 仍只支持
   平面–圆柱 / 圆柱–圆柱 / 平面–球 / 球–球 / 球–圆柱（圆锥相切未做）；镜像零部件无派生
   零件/镜像实例标记。
2. 草图：圆角/倒角仅两条 LINE；构造线不能作 LOFT 轴；`DRAWSMARTDIM` 不支持 SPLINE/小轴直径/
   旋转视图；FIX 以当前几何为准；MIDPOINT 仅点-线/点-弧（非圆）；SYMMETRIC 仅 3 种形式；
   PIERCE 的 ELLIPSE 仍用支撑椭圆（ARC 已按弧段）；TANGENT 椭圆固定、仅直线可动。
3. 孔：THREAD 仅装饰构造圆；15 个公制粗牙/细牙规格；`HOLE POINT` 的 z 规则只在严格体内生效；
   FACE 的环分类/简单性仍采样（面积/形心/边界距离/中心材料归属已精确）。
4. 图纸：`SHEETFORMAT` 仅活动图纸、只换模板线与文本锚点，视图/视口坐标不迁移、多标准框并存取
   首匹配；设计表仅**导出** CSV（无导入、无 Design Table 文件/Excel 互操作）；`DRAWTITLE` 依赖
   底边图框；EXTRUDECUT 无 UI 参数栏；Design Table、Markup/Layout 页签未实现；树选项仅“滚动到
   选中项”一个选项；`DETAILVIEW` 边界仅圆/轴对齐矩形/简单多边形；闭合放样仅命令行入口（无
   ribbon/托盘按钮）。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持
**32/100**；能力计数 133 → **136**）；`.ymodel` minor 95 → **96**（pierce arc tier）。行为变更：
`LOFT` 接受可选 `CLOSED`；PIERCE 的 ARC 按弧段语义；`HOLE FACE` 中心材料归属精确化（sliver 处
结果变化）；配合面板翻转序号按行 id。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/
`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`）仍未推送，推送前必须先在 `yacr-ai-agent`
远端发布。
