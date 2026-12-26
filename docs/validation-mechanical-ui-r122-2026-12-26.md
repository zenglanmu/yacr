# 机械设计域 UI / 能力复刻第 122 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复并验收。本轮交付：

1. **`GEOMCONSTRAINT TANGENT` 支持 LINE + ELLIPSE**（`.ymodel` **minor 94**；
   DXF/DWG ellipse 节点真实映射）（`3f6bf7af9`）。
2. **`MATE PARALLEL` 支持圆柱/圆锥轴线**（`MATEFLIP` 反向）（`fe0d106f4`）。
3. **`HOLE THREAD` 公制细牙 6 规格**（M6x0.75、M8x1、M10x1.25、M12x1.25、M16x1.5、M20x1.5）
   （`e3c8b1011`）。
4. **`HOLE FACE` 孔圆适配用精确点到曲线距离**（Line/Circle/Arc 边）（`db85abbd8`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `3f6bf7af9` | **TANGENT LINE–ELLIPSE**（lane `tangentellipse`，34 文件）：选择 1 LINE + 1 CIRCLE/ARC/ELLIPSE（顺序任意；行 line-first、kind tangent、`value=Some(±1)` side；重复施加刷新 side；非法 value `constraint.tangent_side`）；椭圆几何复用 `ellipse_support`（XY 平行、major 在 XY、a/b>1e-9、ratio>0、部分椭圆按支撑椭圆；倾斜/退化 `constraint.tangent_entities` 消息含 ELLIPSE）；求解器 `Constraint::TangentEllipse { a, b, center, e1, e2, major, minor, side: Option<f64> }`：`u=unit(b−a)`、`n=(−u.y,u.x)`、`signed=dot(n,center−a)`、`h=sqrt((A·n·e1)²+(B·n·e2)²)`、`side_eff=side.unwrap_or(signed<0→−1 否则 +1)`、残差 `signed − side_eff·h`（椭圆常量、仅写回 line 端点；`InvalidEllipse`/`InvalidTangentSide`/`Degenerate`）；映射/写回/undo/conflict 零写入/DELCONSTRAINT/重开；**minor 94**：`FORMAT_MINOR_TANGENT_ELLIPSE=94`、`FORMAT_MINOR=94`、`document_minor` 最先判 94→93→…；读门禁 minor<94 带 tangent-on-ellipse `unsupported_minor`；`has_tangent_ellipse_constraint` 新 `tangent_ellipse_tier.rs`（tangent 行任一 id 的 shard class `cad:Ellipse`）；既有 8 个 minor 测试 FORMAT_MINOR 断言同步 94 + archive；新 `tangent_ellipse_minor.rs` 8 项；connector：`ACTANGENTCONSTRAINT` 真实映射 LINE+CIRCLE/ARC/ELLIPSE（acadrust 0.6.9 `AssocConstraintNodeData::Ellipse` 读写均有实现；导出 `one_line_one_ellipse`；side 不写字段、导入 None；ELLIPSE+CIRCLE drop `export.constraint.geometry_mismatch`）；i18n 4 处 TANGENT hint 补 ELLIPSE（`mechanical-copy-clean.test.ts` 同步）；测试 solver 5 + `constraint_roundtrip_tangent_ellipse.rs` 9 + connector 3。 |
| `fe0d106f4` | **MATE PARALLEL 轴线**（lane `parallelaxis`，14 文件）：`sub_element_delta` Axis/Axis 分支允许 Parallel（`target = flipped ? −first_direction : first_direction`；`rotation_between(second_direction, target)` 绕 second_anchor 仅旋转无平移；Concentric 分支不动）；稳态用 `mate.flipped`（恒等收敛）；新 `mate_parallel.rs::require_parallel_pair`：Face+Face / Edge+Edge / Axis+Axis（圆柱/圆锥任意顺序），其它 → 新码 `assembly.mate.parallel_reference: a parallel mate needs two planar face references, two linear edge references, or two cylindrical/conical axis face references`（替换 Parallel 旧 `concentric_reference`/`reference_mix` 拒绝；仓库内 3 处旧断言同步）；`MATEFLIP` 白名单已有 `(Parallel,_)` → 反平行；整组件 Parallel 不变；`draw.kind.mateflip.hint` 两目录补轴线平行反向；无 schema/minor；新 `assembly_parallel_axis.rs` 7 项（圆柱–圆柱仅旋转+锚点不变+undo+稳态；圆柱–圆锥/圆锥–圆柱/圆锥–圆锥；翻转/再翻/undo 保留 flag；保存重开反平行；8 组混搭拒绝零写入；Face/Edge 与整组件回归）；`app_assembly.rs` 996 行、新测试 998 行、`assembly_sphere_concentric.rs` 1000 行。 |
| `e3c8b1011` | **细牙规格**（lane `threadextra`，16 文件）：`METRIC_THREADS` 9→15（交织顺序）：粗牙 9 项保留；新增 `M6x0.75` 6/0.75/5.2、`M8x1` 8/1.0/7.0、`M10x1.25` 10/1.25/8.8、`M12x1.25` 12/1.25/10.8、`M16x1.5` 16/1.5/14.5、`M20x1.5` 20/1.5/18.5；名称规范 `M`+数字+小写 `x`+螺距（输入大小写不敏感：`M8X1`/`m8x1`→`M8x1`）；语法/`hole.thread` 错误消息列全部 15 名；宿主同一底孔校验（`hole.thread_standard: M8x1 needs the 7.00 tap-drill hole diameter, got 5.00`）；前端 `hole.ts`/`argument-hole-grammar.ts` 改大写比较（修小写 `x` 名称匹配）、`HolePanel` select 自动含 6 新项；i18n `hole.hint` 改“粗牙或细牙”并列 15 名；测试 `hole_thread_fine_arguments.rs` 4 + `hole_thread_fine.rs` 4（每规格底孔成功/半径 nominal/2/诊断、错底孔零写入、顺序、POINT/CBORE、未列名）+ `hole_thread_arguments.rs` 消息同步 + `mechanical-hole.test.ts` 表/解析/hint 同步。 |
| `db85abbd8` | **精确适配距离**（lane `holefacefit`，7 文件）：新 `app_hole/face_distance.rs`（215 行）：`FaceFrame`、`exact_distance_to_loop`（Line 线段距离；Circle `|(|p−c|)−r|`；Arc 复用 `arc_angles`/`curve_direction_sign` 的 2D 扫角：范围内径向、范围外到两端点取小、圆心→r）、`sampled_distance_to_loop`、`loop_clearance`（Exact 失败整环回退采样）；`face_region.rs`（837 行）`FaceRegion` 增 `clearances`、`ensure_radius_fits` 改查 clearance（r 仍 max(主孔/2, CBORE/2, CSINK 口径/2)），**中心材料归属（外环内/内环外）与环拓扑（简单性/分类）仍采样多边形**；`face_area.rs` `curve_direction_sign` 提 `pub(super)`；失败消息/诊断/事务/undo 不变；无 payload/语法/前端/schema/minor；新 `hole_face_fit.rs` 7 项（外圆 r=5 孔 4.995 精确接受/采样 64 边形 5·cos(π/64)=4.993977… 会拒、孔 5.005 精确拒；内圆环 r=10 圆心 (20,20)−9·(cos(π/64),sin(π/64))，孔心取中值半径 d_exact≈1.198899 < r < d_sampled≈1.210944 → 精确拒绝而采样会接受；半圆/下弧/反向弧/端点/圆心/双半圆=整圆/直线环/Unsupported 回退单测）；`hole_face_exact.rs` 仅头注释；既有 hole_face 全回归。 |
| `d066ecc8f` | 主控修复：`hole_thread_fine.rs` 错底孔列表误含正确钻径 `("7","M8x1")`（M8x1 底孔即 7.0 → 成功）→ 移除该条；`hole_face_fit.rs` 浮点推断歧义（`dx`/`dy` 显式 `f64`）；`face_region.rs` clippy `explicit_auto_deref`（`*loop_` → `loop_`）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r122-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r122-parallelaxis.md`、
`docs/validation-mechanical-ui-r122-tangentellipse.md`、
`docs/validation-mechanical-ui-r122-threadextra.md`、
`docs/validation-mechanical-ui-r122-holefacefit.md`。

## 2. 本轮用户可见变化

- 草图“相切”关系支持“直线 + 椭圆”（切在直线当前侧，重开保留侧）；`.ymodel` 抬到 minor 94。
- 装配“平行”配合支持两个圆柱/圆锥面的轴线平行（只转不移动，位置自由）；`MATEFLIP` 反向。
- 孔螺纹新增 6 个公制细牙规格（M6x0.75 ~ M20x1.5）；Hole 面板标准螺纹下拉自动含这些规格；
  底孔不符会有明确拒绝。
- `HOLE FACE` 检查孔圆是否放得进面时，到直线/圆/弧边界的距离改用精确曲线距离（不再被 64 弦
  采样保守误拒；也会在采样会放行的极小重叠处正确拒绝）。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-constraint -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-connector-acadrust --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4962 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1522 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 52 passed
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo test -p cad-app --test assembly_parallel_axis --locked      PASS 7 passed
cargo test -p cad-app --lib assembly --locked                     PASS 62 passed
cargo test -p cad-app --test assembly_concentric_mate --locked    PASS 5 passed
cargo test -p cad-app --test assembly_cone_concentric --locked    PASS 6 passed
cargo test -p cad-app --test assembly_sphere_concentric --locked  PASS 8 passed
cargo test -p cad-app --test assembly_face_mate --locked          PASS 7 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 25 passed
cargo test -p cad-ui-core hole_thread_fine_arguments --locked     PASS 4 passed
cargo test -p cad-ui-core hole_thread_arguments --locked          PASS 7 passed
cargo test -p cad-app --lib hole_thread_fine --locked             PASS 4 passed
cargo test -p cad-app --lib hole_thread_standard --locked         PASS 6 passed
cargo test -p cad-constraint tangent_ellipse_tests --locked       PASS 5 passed
cargo test -p cad-app --test constraint_roundtrip tangent_ellipse --locked PASS 9 passed
cargo test -p cad-app --test constraint_roundtrip tangent --locked PASS 23 passed
cargo test -p cad-store-zip --test tangent_ellipse_minor --locked PASS 8 passed
cargo test -p cad-store-zip --test symmetric_radials_minor --locked PASS 13 passed
cargo test -p cad-store-zip --test archive --locked               PASS 18 passed
cargo test -p cad-connector-acadrust tangent_on_an_ellipse --locked PASS 1 passed
cargo test -p cad-domain constraint --locked                      PASS 18 passed
cargo test -p cad-app --lib hole_face_fit --locked                PASS 7 passed
cargo test -p cad-app --lib hole_face_exact --locked              PASS 10 passed
cargo test -p cad-app --lib hole_face --locked                    PASS 63 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6517 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10994 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7285 files, limit 1000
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
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r122-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r122-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r122-fine-thread.png/.log`（probe `probe-r122-fine-thread.js`，`/tmp/sw26-r94-a.ymodel`） | typed（`cad_command` 原始调用，逐条读 `cad_status.error`）：`HOLE FACE 5 12 THREAD M8x1.5` → `HOLE FACE 5 12 THREAD m8x1` → `HOLE FACE 7 12 THREAD M8X1` | 未知细牙 `M8x1.5` → `hole.thread: HOLE THREAD takes a positive finite nominal diameter or a standard metric thread M3, M4, M5, M6, M6x0.75, M8, M8x1, M10, M10x1.25, M12, M12x1.25, M16, M16x1.5, M20 or M20x1.5; got M8x1.5`；小写 `m8x1` 直径 5 → `hole.thread_standard: M8x1 needs the 7.00 tap-drill hole diameter, got 5.00`（语法接受、规范名、底孔校验生效）；`M8X1` 直径 7 → 语法/底孔通过、执行报 `hole.face_selection`（需选择面）。 |

未能验证：
- LINE–ELLIPSE 相切、PARALLEL 轴线、细牙孔切削、HOLE FACE 精确适配的真实 GUI 选择/求解/渲染
  （Rust：`constraint_roundtrip` 84（含 tangent_ellipse 9）、`tangent_ellipse_minor` 8、
  `assembly_parallel_axis` 7、`hole_thread_fine` 4、`hole_face_fit` 7、connector 往返等；未做
  UI 选择探针）。
- DXF/DWG `ACTANGENTCONSTRAINT` + ellipse 真实文件夹具（连接器共享夹具往返；未跑外部真实 DWG）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Decals 仅为显式未提供页；Lights 仍仅两真实光源；装配 MATE TANGENT 仍只支持
   平面–圆柱 / 圆柱–圆柱 / 平面–球 / 球–球（球–轴、圆锥相切未做）；镜像零部件无派生零件/镜像
   实例标记。
2. 草图：圆角/倒角仅两条 LINE；构造线不能作 LOFT 轴；`DRAWSMARTDIM` 不支持 SPLINE/小轴直径/
   旋转视图；FIX 以当前几何为准；MIDPOINT 仅点-线；SYMMETRIC 仅 点+点+线 / 线+线+轴 /
   圆或弧+轴；PIERCE 的 ARC 用支撑圆、ELLIPSE 用支撑椭圆；TANGENT 椭圆固定、仅直线可动。
3. 孔：THREAD 仅装饰构造圆；15 个公制粗牙/细牙规格（无自定义螺距/英制）；`HOLE POINT` 的 z
   规则只在严格体内生效；FACE 的拓扑（简单性/分类）与中心材料归属仍基于采样多边形（面积/
   形心/边界距离已精确）。
4. 图纸：`SHEETFORMAT` 仅活动图纸、只换模板线与文本锚点，视图/视口坐标不迁移、多标准框并存取
   首匹配；设计表无 Design Table 文件；`DRAWTITLE` 依赖底边图框；EXTRUDECUT 无 UI 参数栏；
   Design Table、Markup/Layout 页签未实现；树选项仅“滚动到选中项”一个选项；`DETAILVIEW` 边界
   仅圆/轴对齐矩形/简单多边形；配合树投影 1024 行截断时面板 index 可能偏移。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持
**31/100**；能力计数 125 → 129）；`.ymodel` minor 93 → **94**（tangent ellipse tier）。
行为变更：`TANGENT` 新增 LINE+ELLIPSE（TANGENT 消息含 ELLIPSE）；`MATE PARALLEL` 新增轴线
（新码 `assembly.mate.parallel_reference` 替换 Parallel 旧拒绝码）；`HOLE THREAD` 新增 6 个细牙
名（`hole.thread` 消息列 15 名）；`HOLE FACE` 适配距离改用精确曲线距离。`plugins/ai-agent`
本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`）仍未推送，推送前必须先在
`yacr-ai-agent` 远端发布。
