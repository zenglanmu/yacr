# 机械设计域 UI / 能力复刻第 121 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复并验收。本轮交付：

1. **`MATEFLIP [<index>]`**（按 1-based 会话序号翻转指定配合；裸命令仍翻最后）+
   **配合面板逐行“翻转”按钮**（`fabaa1c2e` / `6ea8884f0`）。
2. **`GEOMCONSTRAINT SYMMETRIC` 支持两 CIRCLE/ARC 关于轴 LINE**（`.ymodel` **minor 93**）
   （`c2f58b417`）。
3. **`HOLE FACE` 精确面积/形心**（Line/Circle/Arc 环 Green 定理闭式积分）（`51431e1ec`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `fabaa1c2e` | **MATEFLIP 索引**（lane `mateflipindex`，16 文件）：`CommandPayload::MateFlip(u32)`（1-based；裸命令仍 None）；`command_payload.rs` 仍 1000 行（压缩 `MLeaderEdit` doc 3→1 行 + 新 doc/变体 2 行）；`ARGUMENT_SELECTORS` +`"MATEFLIP"`（307→308）；`session/assembly_arguments.rs` 新 `parse_mateflip_argument`（单十进制正整数 1..=u32）与 `mateflip_argument`；`argument_command` 分派；`flip_last_mate`：`None` → 最后一条（空会话 `mateflip.no_mate`）；`MateFlip(n)` → n−1（越界/0 → 新码 `mateflip.unknown_mate: MATEFLIP has no mate {n} (the session has {total} mate(s))` 零写入）；非 None/MateFlip payload → `mateflip.invalid_payload: MATEFLIP takes no payload or one mate number`（替换旧 `mateflip.takes_no_argument`）；带索引诊断 `MATEFLIP set mate {n} of {total} (…) to flipped={} (…)`（裸命令文案逐字不变）；白名单/预校验/求解/一事务一步 undo 沿用；`command_id/ids.rs` 仅 doc；前端 `argument-commands.ts`（969 行）加 `MATEFLIP` 行 + 三份 `Object.keys(ARGUMENT_COMMANDS)` 快照（241→242）；测试 `assembly_mateflip_index.rs` 6（指定/裸、0/越界/非数、不可翻转 kind、预校验路径、无 mate）+ `tests_mate.rs`/`the_snapunit_grammar`/`assembly_arguments` 同步；`assembly_roundtrip_mate_flip_and_lock_rotation.rs` 旧 `takes_no_argument` 断言 → `invalid_payload`。 |
| `6ea8884f0` | **配合面板逐行翻转**（lane `mateflippanel`，6 文件，仅前端）：`MateList.tsx`（197 行）每行在 select/meta 后、delete 前加 `button.assembly-mates__flip-button`（文案 `assembly.mates.flip`（翻转/Flip），`aria-label={t('assembly.mates.flip_row', { index: idx + 1 })}`（翻转第 {index} 个配合/Flip mate {index}））；点击 `apply(`MATEFLIP ${idx + 1}`)` 经既有单 `invoke('cad_command')` 漏斗；不按 kind 隐藏（宿主权威拒绝原文经 `role=alert`）；无 disabled（与既有删除按钮一致）；不本地改状态；`style.css` 透明按钮共享规则 + 2 条最小规则；i18n 2 新键；新 `assembly-mates-flip.test.ts` 123 行；列表位置 = 会话顺序（宿主 `mechanical.rs` 按 `session.assembly_mates` 顺序投影 `id=index` 0-based；边界：树投影 1024 行截断时尾部行位置可能偏移，已文档化）。 |
| `c2f58b417` | **SYMMETRIC 两圆/弧关于轴**（lane `symmetricarcs`，32 文件）：选择顺序 `[radial1, radial2, axis]`（前两必须 CIRCLE/ARC 可混合、第三必须轴 LINE；其它顺序/组合 → `constraint.symmetric_entities`（消息列三种形式）；既有两点+线、两线+轴 不变）；求解器新 `Constraint::SymmetricRadials { c1,c2,r1,r2,a,b }`（3 残差 `cross(u,mid−a)`、`dot(u,c2−c1)`、`r1−r2`；u=unit 轴；退化轴 `Degenerate`；索引越界既有错误）；映射（圆心/半径索引取 `SelectedRadial.center/radius`、轴取 `SelectedLine.start/end`）；写回圆心与半径、一事务/一撤销、conflict 零写入、DELCONSTRAINT、重开 residual≈0；**minor 93**：`FORMAT_MINOR_SYMMETRIC_RADIALS=93`、`FORMAT_MINOR=93`、`document_minor` 最先判 93→92→91→…；读门禁 minor<93 带 radial symmetric → `unsupported_minor`；`DocumentSnapshot::has_symmetric_radials_constraint()` 新 `snapshot/symmetric_radials_tier.rs`（symmetric 行任一 id 的 shard class 为 `cad:Circle` 或 `cad:Arc`）；既有 7 个 minor 测试 FORMAT_MINOR 断言同步 93 + archive；新 `symmetric_radials_minor.rs` 13 项；connector：`ACSYMMETRICCONSTRAINT` 导入 2 Circle（ARC 源节点亦 Circle）+1 Line 归一化 `[radial1,radial2,axis]`（其它 unresolved）、导出 `two_radials_one_line`（CIRCLE/ARC 各自 geometry node + LINE）；DXF+DWG 往返（整圆/圆+弧/弧+弧）；i18n 两处 hint 补两圆/弧（`mechanical-copy-clean.test.ts` 同步）；测试 solver `symmetric_radials_tests.rs` 4 + 新 `constraint_roundtrip_symmetric_radials.rs` 8（圆+圆/弧+圆/弧+弧、FIX 镜像、undo、重开、幂等、拒绝、conflict、Viewer、DELCONSTRAINT）。 |
| `51431e1ec` | **HOLE FACE 精确面积/形心**（lane `holefaceexact`，6 文件）：新 `app_hole/face_area.rs`（286 行）Green 定理闭式积分：`A=0.5∮(x dy−y dx)`、`Mx=0.5∮x² dy`、`My=−0.5∮y² dx`、`C=(Mx/A,My/A)`（带符号比值绕向无关；A_abs）；Line 边梯形公式、Circle/Arc 边用 center/radius/θ0/Δθ 闭式（整圆 ±2π；角度复用采样同一 `arc_angles`）；`face_region.rs`（807 行）改用精确环面积/形心（退化阈值/面积守卫/形心扣减/Kong 中心由精确形心决定）；**拓扑（简单性/包含/外环）与孔圆适配 `ensure_radius_fits` 仍用采样多边形（保守）**；含 `Unsupported` 曲边环整体回退采样（helper 可达；端到端混合 Unsupported 仍 `hole.face_bounds`）；`app_hole.rs` 仅 `pub(crate) mod face_region` + doc；测试 `hole_face_exact.rs` 10（helper 单测：直线/整圆/反法向/反射 placement/半圆/跑道/回退；端到端孔中心 + undo：内圆环精确 Cx≈21.437247 vs 采样≈21.434608、半圆 Cy=20/(3π)、整圆、跑道）；数值对比见验证文档；既有 `hole_face_region`/`loops`/`selfintersect` 保持通过（直线环与 shoelace 代数一致；圆环同心形心不变）。 |
| `a466ad497` | 主控修复：`hole_face_exact.rs` `for (axis, index) in …enumerate()` 解构顺序写反（`&&str` 索引 `[f64]` 编译错）→ `for (index, axis)`；内圆环夹具中心 x=8 半径 8 使 64 边形最左点落在 x=0 外环边上（严格包含失败 → `hole.face_loops`）→ 中心移到 x=10 并更新精确/采样期望（差异仍 2.6e-3）；clippy `question_mark`（`face_area.rs` 4 处 let-else → `?`）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r121-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r121-mateflipindex.md`、
`docs/validation-mechanical-ui-r121-mateflippanel.md`、
`docs/validation-mechanical-ui-r121-symmetricarcs.md`、
`docs/validation-mechanical-ui-r121-holefaceexact.md`。

## 2. 本轮用户可见变化

- `MATEFLIP <序号>` 可翻转指定（按会话顺序 1-based）配合，裸 `MATEFLIP` 仍翻最后；装配
  “配合”面板每行多一个“翻转”按钮。
- 草图对称关系支持“两个圆/圆弧关于一条轴”的对称（圆心镜像 + 半径相等）；`.ymodel` 抬到
  minor 93。
- `HOLE FACE` 对由直线/圆/弧围成的面用精确面积与形心（不再用 64 弦多边形近似）；不对称曲边
  面上的孔位因此更准确。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-constraint -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-connector-acadrust --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4950 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1518 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 47 passed
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo test -p cad-app --test assembly_mateflip_index --locked     PASS 6 passed
cargo test -p cad-app --test assembly_mate_flip_more --locked     PASS 10 passed
cargo test -p cad-app --test assembly_face_mate --locked          PASS 7 passed
cargo test -p cad-ui-core mateflip --locked                       PASS 1 passed
cargo test -p cad-ui-core the_snapunit_grammar --locked           PASS 1 passed
cargo test -p cad-ui-core assembly_arguments --locked             PASS 9 passed
cargo test -p cad-constraint symmetric_radials_tests --locked     PASS 4 passed
cargo test -p cad-app --test constraint_roundtrip symmetric_radials --locked PASS 8 passed
cargo test -p cad-store-zip --test symmetric_radials_minor --locked PASS 13 passed
cargo test -p cad-store-zip --test symmetric_lines_minor --locked PASS 11 passed
cargo test -p cad-store-zip --test pierce_ellipse_minor --locked  PASS 10 passed
cargo test -p cad-store-zip --test archive --locked               PASS 18 passed
cargo test -p cad-connector-acadrust symmetric_radials --locked   PASS 1 passed
cargo test -p cad-domain constraint --locked                      PASS 18 passed
cargo test -p cad-app --lib hole_face_exact --locked              PASS 10 passed
cargo test -p cad-app --lib hole_face_region --locked             PASS 10 passed
cargo test -p cad-app --lib hole_face_loops --locked              PASS 9 passed
cargo test -p cad-app --lib hole_face_selfintersect --locked      PASS 9 passed
cargo test -p cad-app --lib hole_face --locked                    PASS 56 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6516 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10994 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7274 files, limit 1000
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
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r121-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r121-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r121-mateflip-index.png/.log`（probe `probe-r121-mateflip-index.js`，`/tmp/sw26-r94-a.ymodel`，无配合的零件文档） | typed（`cad_command` 原始调用，逐条读 `cad_status.error`）：`MATEFLIP` → `MATEFLIP 0` → `MATEFLIP 1` → `MATEFLIP abc` → `MATEFLIP`（重置）→ `MATEFLIP 1 2` | `bare="mateflip.no_mate: there is no session mate to flip"`；`MATEFLIP 1` → `mateflip.unknown_mate: MATEFLIP has no mate 1 (the session has 0 mate(s))`（新索引参数被宿主接受并范围校验）；`MATEFLIP 0` / `abc` / `1 2` 后错误与基线相同（前端本地语法在派发前拒绝，未触及宿主）；Rust parser 测试覆盖宿主层参数错误。 |

未能验证：
- 配合面板逐行“翻转”按钮在真实会话多配合下的点击（前端源码断言 `assembly-mates-flip.test.ts`；
  未做含配合的 UI 探针；索引语义 1-based 与宿主 `session.assembly_mates` 顺序的对齐由代码读证
  + 宿主 `assembly_mateflip_index.rs` 测试覆盖）。
- SYMMETRIC 两圆/弧、HOLE FACE 精确形心孔位的真实 GUI 选择/求解/渲染（Rust：
  `constraint_roundtrip` 75（含 symmetric_radials 8）、`symmetric_radials_minor` 13、
  `hole_face_exact` 10、connector 往返等；未做 UI 选择探针）。
- DXF/DWG `ACSYMMETRICCONSTRAINT` 圆/弧真实文件夹具（连接器共享夹具往返；未跑外部真实 DWG）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Decals 仅为显式未提供页；Lights 仍仅两真实光源；装配 MATE TANGENT 仍只支持
   平面–圆柱 / 圆柱–圆柱 / 平面–球 / 球–球（球–轴、圆锥相切未做）；MATE PARALLEL 仍只
   面/边（未支持两轴线平行）；镜像零部件无派生零件/镜像实例标记。
2. 草图：圆角/倒角仅两条 LINE（无多段线拐点/保留原线）；构造线不能作 LOFT 轴；`DRAWSMARTDIM`
   不支持 SPLINE/小轴直径/旋转视图；FIX 以当前几何为准；MIDPOINT 仅点-线；SYMMETRIC 仅
   两点+线 / 两线+轴 / 两圆或弧+轴（选择顺序严格：前两为被对称实体、第三为轴）；PIERCE 的
   ARC 用支撑圆、ELLIPSE 用支撑椭圆。
3. 孔：THREAD 仅装饰构造圆；9 个公制粗牙规格；`HOLE POINT` 的 z 规则只在严格体内生效；
   FACE 的拓扑/简单性/孔圆适配仍基于采样多边形（面积/形心已精确）。
4. 图纸：`SHEETFORMAT` 仅活动图纸、只换模板线与文本锚点，视图/视口坐标不迁移、多标准框并存取
   首匹配；设计表无 Design Table 文件；`DRAWTITLE` 依赖底边图框；EXTRUDECUT 无 UI 参数栏；
   Design Table、Markup/Layout 页签未实现；树选项仅“滚动到选中项”一个选项；`DETAILVIEW` 边界
   仅圆/轴对齐矩形/简单多边形；配合树投影 1024 行截断时面板行 index 可能偏移。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持
**31/100**；能力计数 121 → 125）；`.ymodel` minor 92 → **93**（symmetric radials tier）。
行为变更：`MATEFLIP` 接受可选 1-based 序号（裸命令不变；旧“takes no argument”错误码改为
`mateflip.invalid_payload`）；`SYMMETRIC` 新增两圆/弧+轴形式（选择顺序严格）；`HOLE FACE`
曲边环面积/形心改为精确值（孔中心可能变化；拓扑/适配仍采样）。`plugins/ai-agent` 本地提交
（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`）仍未推送，推送前必须先在
`yacr-ai-agent` 远端发布。
