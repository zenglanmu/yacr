# 机械设计域 UI / 能力复刻第 105 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复跨 lane 测试问题并验收。本轮交付：

1. **草图倒角 `SKETCHCHAMFER <distance> [<distance2>]`**（两相连 LINE 角点倒角：裁剪两线 + 新增
   倒角线；新命令 ID；Sketch 页签“草图倒角”行 + 新托盘面板）（`78ef7ff6b`）。
2. **`HOLE FACE <diameter> <depth|THROUGH>`** 沿选中平面面法向、在面形心处打孔；Hole 面板
   “使用选中的面法向”复选项（`89fb07c93`）。
3. **`MATE CONCENTRIC` 接受圆锥 B-Rep 面**（圆锥–圆锥/圆锥–圆柱；相切仍仅圆柱面）
   （`e4944d4bd`）。
4. **Customize 自定义页签命令上移/下移重排**（`8383cc746`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `78ef7ff6b` | **草图倒角**（lane `sketchchamfer`）：新 `CommandId::SketchChamfer`（Work-only）+ `CommandPayload::SketchChamfer(SketchChamferInput { first, second })`；新 `crates/cad-app/src/app_drawing/sketch_chamfer.rs`：选中恰好两条顶层模型空间 LINE（同 XY 平行平面、同 layer、共享角点、不共线；d1/d2 有限正且 `< |A−P|`/`< |B−P|`），`C1=P+dirA·d1`、`C2=P+dirB·d2`（d1 沿第一条选中线、d2 沿第二条，缺省 d2=d1；`session.selection.refs()` 保序）；两 LINE 的 P 端替换为 C1/C2，新增 `AcDbLine` C1–C2（同 layer、`SpaceId::Model`、`draw_order`=max+1、新 id）；一事务/一步撤销；`outcome.objects=[line1, line2, chamferLine]`；拒绝码 `sketchchamfer.{payload,argument,distance,selection,layer,plane,not_connected,collinear,too_large}`；Viewer `PermissionDenied`。语法 `SKETCHCHAMFER <distance> [<distance2>]`（`draw3_grammar` `parse_sketch_chamfer_argument`：1 或 2 个 `parse_positive_decimal`，否则 `sketchchamfer.argument`；`draw3_arguments`、`ARGUMENT_SELECTORS`、`COMMAND_TABLE`、`point_style`、golden 列表、`EXPECTED_COMMAND_COUNT` 366→367、command_vocabulary）。前端 `argument-commands.ts` 本地 parse、`catalog.ts`（`draw.kind.sketchchamfer`、icon chamfer）、`command-domains.ts`、`helpers-host-names-a.ts`；新 `sketch-chamfer.ts` + `SketchChamferPanel.tsx`（第一距离必填 + 可选第二距离，默认空、本地校验、单 `invoke('cad_command')`、宿主拒绝原文 `role=alert`、无文档禁用）；接线 `SHELL_ACTIONS.sketchChamfer`/`panel-actions`/tray 末尾 `sketch.chamfer`/`slots`/`tray-body`/`registry`/Sketch 的 `SKETCH_MODIFY` 新行 `mechanical.sketch_chamfer`；i18n 8 对键；计数同步：help **162** / candidates **128** / hidden **119**（explicit 34/backed 9/visible 43 不变）、`draw.kind` 标签 **883**（摘要 zh `b5e048ee…f66a58` / en `708e6e62…f9a90`）、`ARGUMENT_COMMANDS` 快照、tray 位置断言（insert 4-from-end、weldment 3-from-end、fillet 2-from-end、chamfer last）；`ids.rs`/`command_payload.rs` 保持 1000（压缩别处注释）；测试 `crates/cad-app/src/tests/drawing/sketch_chamfer.rs`（10）、`draw3_arguments` 7、`mechanical-sketch-chamfer.test.ts`。 |
| `89fb07c93` | **HOLE FACE**（lane `holeface`）：语法 `HOLE FACE <diameter> <depth|THROUGH>`（3 token，FACE 大小写不敏感；拒绝 CBORE/CSINK、缺参/多参/非数字 → `hole.invalid_payload`；非正数值 `hole.diameter`/`hole.depth`）；`HoleInput` 加 `center_from_face: bool`（全部构造点补齐）；`center_from_point && center_from_face` → `hole.invalid_payload`；面形式带 CBORE/CSINK → 稳定 `hole.face_feature`。宿主：选择必须为单个当前文档、无 instance 路径、模型空间精确 `Body3d` 的 `brep:face:<shell>/<face>` 平面面子元素 → 否则 `hole.face_selection`；非平面 → `hole.face_plane`；空边界 → `hole.face_empty`；外法向 = placement 后 normal（`reversed` 取反）归一化，向内 = 取反；形心 `face_centroid`（Line/Arc 端点、Circle 圆心，世界坐标平均；凹/带孔面可能落在面外，不校验点在面内/体内）；THROUGH：`max = max_i dot(v_i − centroid, inward)`（体显示网格顶点），`margin = max(max·0.25, 1.0)`，`distance = max + margin`，须有限正且 ≤ MAX（否则 `hole.distance_invalid`）；切割：本地圆 `ExtrudeProfile`（radius=d/2，方向 (0,0,-1)，distance）→ `SolidOperation::Transform { brep, transform: T = translation(centroid)·rotation_between((0,0,-1), inward) }` → `Boolean Subtract`（3 次 execute_solid，全部校验在 kernel 前；kernel 忙/无 modeler/失败沿用既有映射）；显式/POINT 路径提交逻辑抽为 `commit_hole_body` 保持逐字行为；零写入拒绝。前端 `holeCommand` 第 9 参数 `useSelectedFace`（FACE 模式忽略 X/Y、不发送 CBORE/CSINK）、`HolePanel` 新增“使用选中的面法向”复选框（与“使用选中的草图点”互斥、X/Y 与 CBORE/CSINK 禁用、`hole.face_hint`）；`ARGUMENT_COMMANDS.HOLE.parse` 同步 FACE（拒绝 FACE+CBORE/CSINK）；i18n 2 对键 + hint/invalid 更新；测试新 `crates/cad-app/src/tests/drawing/hole_face.rs`（813 行：顶面等价显式中心、+X 侧面、45° 斜面 THROUGH 投影、placement/reversed、THROUGH 非法投影、各类选择/负载/Viewer/无 modeler/kernel busy/transform 失败）、`hole_arguments.rs`（9）、`mechanical-hole.test.ts`；`hole.rs`/`app_hole.rs`/`argument-commands.ts` 保持 ≤1000（1000/968/987）。无 schema/minor。 |
| `e4944d4bd` | **同心配合圆锥面**（lane `coneconcentric`）：`MateRef::Axis.radius: f64 → Option<f64>`（圆柱 `Some(|r|·|scale|)` 数值同前；圆锥 `None`）；`resolve_mate_ref` 新增 `BrepSurface::Cone` → Axis { anchor: `placement.apply(origin)`, direction: `normalized(placement.apply_direction(axis))`, radius: None }；Concentric 接受任意 Axis（圆锥–圆锥/圆锥–圆柱/圆柱–圆锥；求解逻辑不变；`flipped`/MATEFLIP 照常；轴向滑动保留）；Tangent 仅接受 `radius: Some(_)`（圆锥组合 `assembly.mate.tangent_reference`，`mate_tangent.rs` 中 `radius?` 守卫不 panic；圆柱数值逐字不变）；其它拒绝（整组件/整实体/平面/边 → `concentric_reference`；对称 → `symmetric_reference`）。无新 CommandId/payload/MateKind/schema/minor（`concentric` 行仍 78 档）。测试新 `crates/cad-app/tests/assembly_cone_concentric.rs`（6：两圆锥同心+幂等、flipped+快照重开、圆锥/圆柱两顺序、一事务/UNDO、tangent 五种含圆锥组合拒绝、各类拒绝/Viewer），单测 `mate_tangent` cone axis 全部 None 断言；前端仅 `mate-types.ts` 注释。 |
| `8383cc746` | **自定义页签命令重排**（lane `customtabreorder`，仅前端）：`custom-tabs.ts`（514 行）新增 `CustomTabCommandDirection`、`canMoveCustomTabCommand(state, tabId, index, direction)`、`moveCommandInCustomTab(state, tabId, from, to)`（拒绝未知页签/非整数/越界/`from===to`/空列表；冻结新 state，仅改目标页签 commands）；`CommandManagerCustomizeDialog.tsx`（978 行）在自定义页签“已添加的命令”行加“上移/下移”按钮（`cm-customize__move cm-customize__reorder`，首行禁用上移/末行禁用下移，`aria-label` 含命令名，handler 调 `moveCommandInCustomTab` 后 `setCustomTabs(next)`、`setAddErrorKey(null)`、目标不变；未知 token 可重排）；内置页签追加区未加重排；`commandmanager-customize.css` 新增机械作用域 `.cm-customize__reorder`；i18n 2 对键 `ribbon.customize_move_up`/`move_down`；测试 `custom-tabs.test.ts`（848 行）+ `builtin-tab-additions.test.ts`（585 行）更新/新增。 |
| `ab3f499f3` | 主控修复：`crates/cad-app/tests/assembly_cone_concentric.rs` 用 `history.get(&document).map(...).unwrap_or(0)`（空白 controller 无历史条目）；`crates/cad-app/src/tests/drawing/hole_face.rs` 的 `refusal_text(error)` 与 `{error:?}` 二用（改绑定 `text`）；`apps/desktop-ui/test/builtin-tab-additions.test.ts` 的重排 handler 断言按实现（`if (next === null) return;` + `setCustomTabs(next);`）；`cargo fmt`；`plugins/ai-agent` 子模块 `command-ownership.ts` 的 `MECHANICAL_COMMANDS` 加 `SKETCHCHAMFER`（子模块提交 `1d2056c`，**本地 only，未推送**）并更新 main gitlink。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r105-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r105-sketchchamfer.md`、
`docs/validation-mechanical-ui-r105-holeface.md`、
`docs/validation-mechanical-ui-r105-coneconcentric.md`、
`docs/validation-mechanical-ui-r105-customtabreorder.md`。

## 2. 本轮用户可见变化

- Sketch 页签“修改”面板新增“草图倒角”行 → 新托盘面板：选中两条相连直线，输入第一距离（可选
  第二距离，空=对称），点“倒角” → 两线裁剪并加倒角线。
- Hole 面板新增“使用选中的面法向”复选项（与“使用选中的草图点”互斥；勾选后 X/Y 与沉头/锥沉
  输入禁用）：选中一个精确体的平面面后，`HOLE FACE <直径> <深度|THROUGH>` 沿面法向在面形心处
  打孔。
- 同轴心配合现在可用于圆锥面（圆锥–圆锥/圆锥–圆柱）；相切仍仅圆柱面。
- Customize 对话框的自定义页签“已添加的命令”列表可上移/下移命令（首末按钮禁用），页签按钮
  顺序随重排改变。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked      PASS
cargo test -p cad-app --lib --locked                              PASS 4725 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1466 passed / 0 failed / 1 ignored
cargo test -p cad-app --lib sketch_chamfer --locked               PASS 10 passed
cargo test -p cad-app --lib hole --locked                         PASS 81 passed
cargo test -p cad-ui-core hole_arguments --locked                 PASS 9 passed
cargo test -p cad-ui-core draw3_arguments --locked               PASS 7 passed
cargo test -p cad-ui-core the_snapunit_grammar_is_the_documented_one_and_r --locked PASS 1 passed
cargo test -p cad-app --test assembly_cone_concentric --locked   PASS 6 passed
cargo test -p cad-app --test assembly_concentric_mate --locked  PASS 5 passed
cargo test -p cad-app --test assembly_tangent_mate --locked      PASS 7 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6405 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10912 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7128 files, limit 1000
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
DOM 点击由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r105-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r105-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r105-sketch-chamfer.png/.log`（probe `probe-r105-sketchchamfer.js`，`/tmp/sw26-r94-a.ymodel`） | 点“草图”页签 → 点“草图倒角”行 → 面板两个输入填 2/3 → 点“倒角”（未选线） | `ribbonButton=true`、`panel=true`、`inputs=2`、`applyButton=true`；状态栏 `InvalidInput("sketchchamfer.selection: select exactly two connected model-space lines (expected 2 selected lines, got 0)")`。 |
| `r105-hole-face.png/.log`（probe `probe-r105-holeface.js`，`/tmp/sw26-r94-a.ymodel`） | 点“孔” → 读两个复选项 → 勾选“使用选中的面法向” → 读 X/Y 与沉头/锥沉禁用与提示 | `pointBox=true`、`faceBox=true`；勾选后 `xyDisabled=[true,true]`、`cboreDisabled=true`、`csinkDisabled=true`；`faceHint` 含“面法向模式需要恰好选中一个精确实体的一个平面面…不支持 CBORE/CSINK”。 |
| `r105-custom-tab-reorder.png/.log`（probe `probe-r105-customtabreorder.js`，`/tmp/sw26-r94-a.ymodel`） | 新建自定义页签“我的工具” → 命令页默认目标该页签 → 添加“直线”“矩形” → 读行顺序（`[LINE, RECTANG]`）→ 点“下移 直线” → 读顺序 → 关闭 → 点“我的工具”页签 | `addedLine=true`、`addedRect=true`、`before=["LINE","RECTANG"]`、`downButton=true`、`after=["RECTANG","LINE"]`、`buttons=["矩形","直线"]`。 |

未能验证：
- 草图倒角的真实两条直线选择 + 裁剪/倒角线的 GUI 像素（Rust 测试 10 项覆盖几何/端点/线/撤销/
  拒绝；探针只验证面板与无选择拒绝）。
- `HOLE FACE` 的真实 kernel 切割结果（Fake modeler 断言 Extrude/Transform 矩阵/Subtract 调用；
  真实 solidcore 上 `Transform` 旋转约定与布尔结果 NOT VERIFIED）；GUI 中选中平面面后打孔未点验。
- 圆锥同轴心配合的 GUI 面选择/求解（Rust 6 项积分测试用合成 cone B-Rep 夹具）；旧构建读取含
  圆锥面的 concentric 行会因 `resolve_mate_ref` 返回 None 而被 `retain_valid_mates` 静默丢弃
  （已写入 lane 文档，未改变旧行为）。
- 自定义页签重排后的 localStorage 刷新回读（store 测试覆盖；探针未重启）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Decals；Lights 仅两真实光源；相切配合仅圆柱面（圆锥/圆柱内切未支持）、
   对称仅平面面、同心不支持球面。
2. 草图：圆角/倒角仅两条 LINE 角点（无多段线拐点/保留原线选项）；构造线不能作 LOFT 轴；无
   草图右键“改为构造线”；SWEEP 构造线+显式轮廓+开放链同选仍 `sweep.ambiguous`。
3. 孔：`HOLE FACE` 只支持平面面、无 CBORE/CSINK、形心为边界取样平均（可能不在面内）、不校验
   孔在体内；`HOLE POINT` 忽略点 z；无线程/标准孔规格；修订表 4 列宽固定。
4. 焊件面板不列出已有型材/构件；`WELDSYMBOL` 引线不持久化关联；内置页签追加命令不可重排；
   自定义页签命令重排无拖拽。
5. Design Table、Markup/Layout 页签未实现；真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍
   NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮新增命令名 `SKETCHCHAMFER`；
`plugins/ai-agent` 子模块所有权镜像提交 `1d2056c`（以及此前本地提交 `7972997`/`b8de27e`/
`948b5d3`）**只在本地**，推送前必须先在 `yacr-ai-agent` 远端发布，否则 CI 的子模块 checkout
会失败。
