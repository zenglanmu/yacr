# 机械设计域 UI / 能力复刻第 120 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复并验收。本轮交付：

1. **`MATE DISTANCE <value>` 支持两平面面**（2 子元素距离配合；`MATEFLIP` 翻另一侧）
   （`f82f00b87`）。
2. **`HOLE ... THREAD M3..M20` 公制粗牙标准**（底孔校验；Hole 面板标准螺纹选择）
   （`b6b4cbf97`）。
3. **`GEOMCONSTRAINT SYMMETRIC` 支持两 LINE 关于轴 LINE**（`.ymodel` **minor 92**）
   （`c5f0d8729`）。
4. **`HOLE FACE` 单环自交校验**（`hole.face_loops`）（`feccc3538`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `f82f00b87` | **面–面距离配合**（lane `facedistance`，9 文件）：`apply_mate` 子元素 Distance 仅当两 ref 均为 `MateRef::Face` 才允许，否则新码 `assembly.mate.distance_reference: a distance mate needs two planar face references when applied to sub-elements`（整组件 Distance 不变；`distance_origin_only` 不再使用）；`sub_element_delta` Face–Face `Distance`：value finite ≥0；法向对齐 `−first_normal`（同 Coincident face 旋转）；`signed=dot(a2−a1,n1)`；当前侧 `side=signed<−1e-12→−1 否则 1`；`flipped=false` → `target=side*value`（当前侧）、`flipped=true` → `−side*value`（另一侧；0 距离无侧 → MATEFLIP 拒）；平移 `T(n1*(target−signed))` 同 Coincident face 合成顺序；稳态：2 子元素 Distance one-shot（`solved_mate_entities` 强制 `flipped=false` 当前侧，`transform_is_noop.rs`）；`mate_flip.rs::flipped_mate_delta` 增 `Distance if sub_elements.len()==2`（value>0、解析两 ref → `sub_element_delta(...,true)`、non-noop 检查）；`MATEFLIP` 预校验经 `side_flip` 零写入；无 schema/minor；新 `assembly_distance_face.rs` 7 项（+侧、−侧、翻转往返 + undo flag 保留 + 诊断、0 距离 flip 拒零写入、面+边/边+边/轴+面/面+轴拒、3 子元素/负值既有码、保存重开保持 −5 侧）。 |
| `b6b4cbf97` | **公制粗牙螺纹标准**（lane `threadstandard`，21 文件）：标准表（唯一来源 `app_hole/thread.rs` `METRIC_THREADS`；TS `hole.ts` 镜像）：M3 0.5/2.5、M4 0.7/3.3、M5 0.8/4.2、M6 1.0/5.0、M8 1.25/6.8、M10 1.5/8.5、M12 1.75/10.2、M16 2.0/14.0、M20 2.5/17.5（公称/螺距/底孔）；语法 `THREAD` 值可数值（旧）或标准名（大小写不敏感规范大写）→ `thread_nominal=Some(公称)`、`thread_standard=Some("M6")`；未知 token → `hole.thread: HOLE THREAD takes a positive finite nominal diameter or a standard metric thread M3, M4, M5, M6, M8, M10, M12, M16 or M20; got <text>`；`HoleInput.Thread_standard` additive 字段（`HoleInput` 去 Copy 改 Clone；`app_hole.rs` 调用点小改）；宿主校验（`app_hole/thread.rs` 切削前零写入、顺序：解析标准名 → 底孔 `(diameter−tap_drill).abs() <= 1e-6` 否则 `hole.thread_standard: M6 needs the 5.00 tap-drill hole diameter, got 4.50`（在 `hole.thread_diameter` 之前）→ 既有校验）；数值 THREAD 无底孔校验；构造圆/诊断/事务不变；前端：`hole.ts` `METRIC_THREADS`/`metricThread`（标准名底孔本地校验、规范化）、`HolePanel` 新 `<select>`“标准螺纹”（自定义 + M3..M20；选中设直径=底孔、螺纹=标准名；选空清 thread；invalid key 区分 `hole.thread_standard_invalid`；thread 输入改 `type=text`）、`argument-hole-grammar.ts` 允许标准 token；i18n 新增 `hole.standard_thread_label`/`hole.standard_thread_custom`/`hole.thread_standard_invalid` + hint 更新；测试 `hole_thread_standard.rs`（注册，420 行，6 项）+ `hole_thread_arguments` 7 + `mechanical-hole.test.ts` 同步；`HoleInput` 字段更新：`hole.rs`/`hole_face.rs`/`hole_point.rs`/`hole_point_z.rs`/`hole_thread.rs` 补/同步。 |
| `c5f0d8729` | **SYMMETRIC 两线关于轴**（lane `symmetriclines`，28 文件）：`midpoint_symmetric.rs`：三 LINE 归一化 `[line1, line2, axis]`（选择顺序：第一、二为被对称线、第三为轴）；两点+线形式保留；其它 → `constraint.symmetric_entities`（消息同时列两种形式）；`selection_lines.rs`：三线映射为**两条**既有 `Constraint::SymmetricAboutLine`（start↔start、end↔end；无新求解器变体）；轴线端点也参与求解变量（自由轴时最小范数解可能同时移动三条线；FIX 线+轴精确镜像）；写回 LINE 端点/undo/幂等/重开/DELCONSTRAINT/冲突零写入/Viewer；**minor 92**：`FORMAT_MINOR=92`、`FORMAT_MINOR_SYMMETRIC_LINES=92`、`document_minor` 最先判 symmetric-on-lines→92→pierce-ellipse 91→tangent side 90→pierce 89→fix 88→midpoint/symmetric 87→tangent 86；读门禁 minor<92 带三线 symmetric → `unsupported_minor`（在 pierce-ellipse gate 之前）；`DocumentSnapshot::has_symmetric_lines_constraint()` 新 `snapshot/symmetric_lines_tier.rs`（3 个 id 对应 shard 元素全 `cad:Line`）；既有 6 个 minor 测试 FORMAT_MINOR 断言同步 92 + archive_two_writes；新 `symmetric_lines_minor.rs` 11 项；connector：`ACSYMMETRICCONSTRAINT` 导入接受 2 Point+1 Line 或 3 Line（source 顺序；其它 unresolved）、导出 `three_lines`（geometry nodes），DXF+DWG 往返 `[1,2,3]` + 两线+点 geometry_mismatch drop 测试；i18n 两条 hint 补“两线关于第三条轴”（`mechanical-copy-clean.test.ts` 同步）；测试 solver `symmetric_lines_tests.rs` 3 项 + 新 `constraint_roundtrip_symmetric_lines.rs` 7 项。 |
| `feccc3538` | **单环自交校验**（lane `holeloops2`，4 文件）：`face_region.rs`（745 行）新增 `adjacent_edges_overlap`/`ring_is_simple`/`validate_ring_simplicity`；顺序：采样/非有限 → 逐环零面积 `hole.face_bounds` → 逐环简单性 `hole.face_loops`（reason `the outer loop self-intersects`/`an inner loop self-intersects`）→ 跨环拓扑（既有 reasons）→ 面积/形心/孔圆 `hole.face_bounds`；非相邻边相交（端点接触/T 形/共线重叠）非法；相邻边只允许共享顶点（重叠/折返/零长边非法；直线延续 180° 无重叠允许）；零面积对称蝴蝶结仍 `hole.face_bounds`（既有退化顺序），真非零面积蝴蝶结 → `hole.face_loops`；新 `hole_face_selfintersect.rs` 9 项（非零面积蝴蝶结外环、零面积对称蝴蝶结 face_bounds、自交内环、折返外环（夹具顺序调整使 `plane_face` 法向有效）、重复顶点非相邻边端点接触、双内环成功回归、同心环带/U 形凹面 face_bounds、Circle 64 弦与双 Arc 采样环成功；全部零写入断言）；旧 `hole_face_loops.rs`/`hole_face_region.rs` 未改并保持通过。 |
| `555aaf746` | 主控修复：`hole_face_selfintersect.rs` 折返环夹具以 (10,4) 起头（`plane_face` 用前三点求法向，原起点前三点共线致法向退化 → 选择阶段报 `hole.face_selection`）；`hole_thread_standard.rs` 未知名用例 `refusal_text(error)` 移动两次 → 先 `let text = refusal_text(error)` 再用；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r120-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r120-facedistance.md`、
`docs/validation-mechanical-ui-r120-threadstandard.md`、
`docs/validation-mechanical-ui-r120-symmetriclines.md`、
`docs/validation-mechanical-ui-r120-holeloops2.md`。

## 2. 本轮用户可见变化

- 两个平面之间可用 `MATE DISTANCE <值>` 做距离配合（法向反平行对齐、沿第一面法向当前侧
  偏移）；`MATEFLIP` 翻到另一侧。
- 孔螺纹支持标准公制粗牙规格：`THREAD M6` 等 9 个规格（M3..M20），会自动校验底孔直径；
  Hole 面板新增“标准螺纹”下拉（选择即填底孔直径与螺纹名）。
- 草图对称关系支持“两条线关于一条轴”的对称（每条线两端点分别对称）；`.ymodel` 抬到
  minor 92。
- `HOLE FACE` 拒绝单环自交/折返的边界（`hole.face_loops`），不再把坏面当有效面。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-ui-core -p cad-app -p cad-host --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4940 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1518 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 43 passed
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo test -p cad-app --test assembly_distance_face --locked      PASS 7 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
cargo test -p cad-app --test assembly_face_mate --locked          PASS 7 passed
cargo test -p cad-app --lib assembly --locked                     PASS 61 passed
cargo test -p cad-app --lib hole_thread_standard --locked         PASS 6 passed
cargo test -p cad-app --lib hole_thread --locked                  PASS 12 passed
cargo test -p cad-app --lib hole_face_selfintersect --locked      PASS 9 passed
cargo test -p cad-app --lib hole_face --locked                    PASS 46 passed
cargo test -p cad-app --lib hole_point --locked                   PASS 13 passed
cargo test -p cad-app --lib hole --locked                         PASS 136 passed
cargo test -p cad-app --lib construction --locked                 PASS 42 passed
cargo test -p cad-ui-core hole_thread_arguments --locked          PASS 7 passed
cargo test -p cad-ui-core hole_arguments --locked                 PASS 9 passed
cargo test -p cad-constraint symmetric_lines_tests --locked       PASS 3 passed
cargo test -p cad-app --test constraint_roundtrip symmetric_lines --locked PASS 7 passed
cargo test -p cad-store-zip --test symmetric_lines_minor --locked PASS 11 passed
cargo test -p cad-store-zip --test pierce_ellipse_minor --locked  PASS 10 passed
cargo test -p cad-store-zip --test archive --locked               PASS 18 passed
cargo test -p cad-connector-acadrust symmetric_lines --locked     PASS 1 passed
cargo test -p cad-domain constraint --locked                      PASS 18 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6506 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10992 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7264 files, limit 1000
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
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r120-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r120-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r120-thread-grammar.png/.log`（probe `probe-r120-hole-thread-standard.js`，`/tmp/sw26-r94-a.ymodel`） | typed（`cad_command` 原始调用）：`HOLE FACE 5 12 THREAD M7` → `HOLE FACE 5 12 THREAD m6` → `HOLE 10 10 5 12 THREAD 6` → `HOLE 10 10 5 12 THREAD M6`，每条后读 `cad_status.error` | 未知标准 `M7` → `hole.thread: HOLE THREAD takes a positive finite nominal diameter or a standard metric thread M3, M4, M5, M6, M8, M10, M12, M16 or M20; got M7`；小写 `m6` → 语法通过、执行报 `hole.face_selection`（需选择面）；数值 `THREAD 6` → `hole.selection_required`；显式 `THREAD M6` → `hole.selection_required`（语法通过）。 |

未能验证：
- `HOLE` 标准螺纹成功切削/面板下拉的真实 GUI 操作（Hole 面板默认不在左侧管理器可见集合，
  需“管理器页签”对话框启用）；Rust `hole_thread_standard` 6 + 前端 `mechanical-hole.test.ts` 覆盖。
- 面–面距离配合、SYMMETRIC 三线、HOLE FACE 单环自交的真实 GUI 选择/求解/渲染（Rust：
  `assembly_distance_face` 7、`constraint_roundtrip` 67（含 symmetric_lines 7）、
  `hole_face_selfintersect` 9、`symmetric_lines_minor` 11 等；未做 UI 选择探针）。
- DXF/DWG `ACSYMMETRICCONSTRAINT` 三线真实文件夹具（连接器共享夹具往返；未跑外部真实 DWG）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Decals 仅为显式未提供页；Lights 仍仅两真实光源；装配 MATE TANGENT 仍只支持
   平面–圆柱 / 圆柱–圆柱 / 平面–球 / 球–球（球–轴、圆锥相切未做）；镜像零部件无派生零件/镜像
   实例标记。
2. 草图：圆角/倒角仅两条 LINE（无多段线拐点/保留原线）；构造线不能作 LOFT 轴；`DRAWSMARTDIM`
   不支持 SPLINE/小轴直径/旋转视图；FIX 以当前几何为准；MIDPOINT 仅点-线；SYMMETRIC 仅
   两点+线 或 两线+轴（无直线/圆关于点的对称）；PIERCE 的 ARC 用支撑圆、ELLIPSE 用支撑椭圆。
3. 孔：THREAD 仅装饰构造圆（非真实螺纹几何、FACE 顶面固定 XY、层 0）；仅 9 个公制粗牙规格
   （无细牙/英制/自定义螺距，标准名只校验底孔直径）；`HOLE POINT` 的 z 规则只在严格体内生效；
   FACE 环拓扑/简单性基于采样多边形。
4. 图纸：`SHEETFORMAT` 仅活动图纸、只换模板线与文本锚点，视图/视口坐标不迁移、多标准框并存取
   首匹配；设计表无 Design Table 文件；`DRAWTITLE` 依赖底边图框；EXTRUDECUT 无 UI 参数栏；
   Design Table、Markup/Layout 页签未实现；树选项仅“滚动到选中项”一个选项；`DETAILVIEW` 边界
   仅圆/轴对齐矩形/简单多边形。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持
**31/100**；能力计数 117 → 121）；`.ymodel` minor 91 → **92**（symmetric lines tier）。
行为变更：`MATE DISTANCE` 子元素改为仅接受两平面面（否则 `assembly.mate.distance_reference`）；
`HOLE THREAD` 接受标准名并校验底孔；`SYMMETRIC` 新增三线形式（旧点+点+线不变）；
`HOLE FACE` 单环自交改报 `hole.face_loops`。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/
`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
