# BIM 域 R5：预制构件/钢筋/连接/分段、拆分表面、第三方附加模块面板（2026-12-29，总第 312 轮）

本轮由 4 个并行 worktree 子代理实现（预制命令 A、预制命令 B、SITESPLIT、Add-Ins 面板），1 个注册子代理接线，
1 个独立审查子代理复核；主控合并、修复分派与验收。用户可见文案不出现参考产品名或开发说明；未复制官方图标/截图。

## 1. 新增官方工具

| 命令 | 语法 | 行为与边界 |
|---|---|---|
| `PRECASTELEMENT` | `<x1> <y1> <x2> <y2> <thickness> <height> [name]` | 以 XY 基线为中心线、水平左法线 ±thickness/2 的矩形轮廓沿 +Z 精确挤出 height；类别 `precast_element`；Dimensions Length/Thickness/Height/Area/Volume、Identity Data、可选 Level；无 modeler 拒绝。边界：单一直矩形棱柱，无开洞/牛腿/倒角/接缝/配筋。 |
| `PRECASTREBAR` | `<x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]` | 与 `REBAR` 同几何/pset 的直圆钢筋，类别 `precast_rebar`、前缀 `PrecastRebar`、markers `precastrebar.*`。边界：直筋，无弯钩/锚固/搭接/保护层/箍筋。 |
| `PRECASTCONNECTION` | `<x> <y> <z> <size> [name]` | 以点为中心的轴对齐立方体（底面 z=center.z−size/2，+Z 挤出 size）；类别 `precast_connection`；Dimensions Size/Volume、Identity Data、Level 按中心标高（测试约定，按中心而非底面）。边界：普通立方体，无连接件/套筒/灌浆。 |
| `PRECASTSEGMENT` | `<x1> <y1> <x2> <y2> <count> <thickness> <height> [name]` | 基线（z=0）等分 count 段，每段独立矩形棱柱（厚度居中、+Z 挤出 height）；`count` 1..=64（0/>64 拒绝不截断）；全部段同一事务/一步 undo，仅首段带 BIM 身份 `precast_segment`；Dimensions Count/Length/SegmentLength/Thickness/Height/Volume。边界：独立棱柱，无连续墙身/接缝/倒角/标高偏移。 |
| `SITESPLIT` | `<x1> <y1> <x2> <y2> [name]` | 选中恰好一个 `toposurface` 三角网格；用通过 XY 切割线的竖直平面精确裁剪每个三角形（Sutherland–Hodgman + 扇形三角化，1e-9 吸附、线性插值）；左侧命名 `"{base} 1"`、右侧 `"{base} 2"`（base=显式 name → 原元素名 → `TopoSurface`）；同一事务删除原实体、插入两个新 `Mesh` 实体并更新 BIM；新元素克隆源 `BimElement` 保留 source/evidence/level/type/material 与其它 psets，只更新 Name 及 Dimensions Area/VertexCount/TriangleCount。共面三角形只归正向；整个网格在平面内按 `sitesplit.empty` 拒绝；非有限/零长线 `sitesplit.line`；未选/多选/外部文档/非 toposurface/非网格/非 Model 空间/带 `normals/face_sources/colors/uvs/texture/pbr` 的网格/非法索引按名拒绝零写入。 |
| 第三方附加模块面板 | 系统功能区 Add-Ins 页 `bim.addin_manifest` 行（action `addins`） | 打开左侧托盘 `bim.addins`（kind `bimAddins`）：通过 `readPluginStatus` 读取 shell 插件注册表，列出 decoder 与 UI 插件（name/version/kind/status），区分 loading/ready/empty/unsupported(supported=false + carrier/diagnostics)/error，有刷新按钮；不伪造空列表。边界：只读列表，不在此面板安装/启停/卸载插件。 |

- 所有写命令拒绝一律零写入/零 revision/零 undo；无 modeler 的写命令经共享 `exact_solid` 返回 `unsupported-runtime: solid-modeler`。
- 独立审查修复（已合并）：SITESPLIT 共面三角形不再双写、保留源元数据/psets、拒绝带渲染附属属性的网格、只统计被引用顶点、补 Model 空间检查；`PRECASTELEMENT` 测试的 `assert_circle` 签名/参数顺序修正。

## 2. 共享注册与前端

- cad-app：`CommandId` 新增 5 个（均 Work-only 编辑命令）：`PrecastElement`、`PrecastRebar`、`PrecastConnection`、`PrecastSegment`、`SiteSplit`；`ArchCommand` 5 个变体与 4 个新 Input 结构体（`PrecastRebar` 复用 `RebarInput`）；`drawing_command_set` 分发；`application_edit_dispatch`/`capabilities`；`lib_reexports`；`tests/drawing/mod.rs` 注册 3 个 R5 测试模块。
- cad-ui-core：`command_table/r5.rs`（新）与 `mod.rs` 追加；`COMMAND_TABLE` 5 行；`ARGUMENT_SELECTORS` 新增 `PRECASTELEMENT`/`PRECASTREBAR`/`PRECASTCONNECTION`/`PRECASTSEGMENT`/`SITESPLIT`；新 `bim_r5_arguments.rs` 解析器与测试；`CommandId` 词表 399→404；参数选择器快照同步。
- desktop-ui：catalog/domain/grammar 新增 5 个命令；Precast 4 行与 Massing & Site 的 Split Surface 行从 pending 改为真实命令；Add-Ins 行改为 action；`ARGUMENT_COMMANDS` 355→360；tray 新增 `bim.addins`/kind `bimAddins`，`SHELL_ACTIONS.addins`/`PANEL_ACTIONS.addins`；`test/fixtures/revit-2024-bim.json` 的 `pendingTools` 33→27、tray 加 `bim.addins`。
- i18n：新增 8 个 `bim.addins.*` 键（hint/empty/unsupported/error/kind.decoder/kind.ui/status.ok/status.failed），**11289→11297**；19 个键数断言文件同步。未删除旧的 `bim.pending.precast`/`bim.pending.addins` 键（保留未引用文本，避免大范围计数变更）。
- 插件镜像：`plugins/ai-agent` 的 `command-ownership.ts` 加入 5 个新命令，子模块提交并更新父仓库 gitlink。
- 无新持久化表、无 `.ymodel` minor 变化、无新依赖/patch。

## 3. 验证记录（主控执行，2026-12-29 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked` | 5875 passed，0 failed，3 ignored |
| `cargo test -p cad-ui-core --lib --locked` | 1688 passed，0 failed，1 ignored |
| `cargo test -p cad-domain --lib --locked` | 403 passed，0 failed |
| `cargo test -p cad-representation --lib --locked` | 427 passed，0 failed |
| `cargo test -p cad-scene --lib --locked` | 103 passed，0 failed |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | 750 passed，0 failed（串行；并行时既有 `text3d` 字面字体用例在字体全局状态下偶发失败，与 R5 无关） |
| `cargo test -p cad-render-wgpu --test wgsl_validation --offline --locked` | 19 passed，0 failed |
| `(cd apps/desktop-ui && npm test)` | 6899 passed / 0 failed（tsc 多工程 + Node 测试） |
| `cargo fmt --all -- --check` | PASS（合并后执行 `cargo fmt --all` 修正 visualstyles 分支格式） |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-representation -p cad-scene -p cad-domain -p cad-host -p cad-render-wgpu --lib --locked -- -D warnings -A clippy::module-inception` | 修复 visualstyles 分支一处 `collapsible_if` 后 PASS |
| `python3 scripts/check-i18n.py` | OK，11297 keys |
| `python3 scripts/check-file-size.py` | OK，8671 files，limit 1000 |
| `check-command-docs.py` / `check-architecture.py` / `check-file-naming.py` / `check-fixture-manifest.py` | PASS（0 mismatches / 42 packages / 无非法命名 / 50 fixtures） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/点击，非 OS 键鼠）

- `docs/evidence/bim-r5-2026-12-29/01-shaded.png`、`02-wireframe.png`、`03-xray.png` + 同名 log + README；
  探针 `scripts/lib/linux-bim/r5-evidence.js` 通过真实 `cad_command` 建 5 个实体（PLATE/BOLTS/WELDS/
  MECHANICALEQUIPMENT/WALL）、`SWITCH2D3D`、`VSCURRENT <SHADED|WIREFRAME|XRAY>`、点击 `视图` 选项卡，再截图。
- 三份日志均 `cad command rejected=0`、`entityBefore=4`→`entityAfter=14`、`done:true`，`visualStyle` 分别为
  `SHADED`/`WIREFRAME`/`XRAY`；视图控制栏左下显示对应样式文案（着色/线框/X射线）。目视：着色为灰色实体面；
  线框只有边线；X-Ray 实体半透明且可见内部/背面边线。渲染来源 Wayland + Vulkan Quadro P620（discrete_gpu）。
- 证据为布局/行为证据；**不做像素 diff、性能或全场景渲染验收**；未覆盖 5 条 R5 新命令的 GUI 截图（它们由 Rust 契约测试覆盖）。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 编译与运行时：**NOT RUN / NOT VERIFIED**。
- 全量门禁（`check-tauri-capabilities`/`check-workflows` 等）：**NOT RUN**（本轮只跑上表列出的门禁）。
- `PRECAST*` / `SITESPLIT` 的真实 GUI 鼠标夹点/选择交互、真实 .rvt 导入的 `IfcDuctSegment` 等 MEP 类别覆盖、X-Ray 带面材质涂刷/XCLIP 的视觉边缘情形：未验证。
- 系统浏览器仍只是按专业+类别视图；附加模块面板不提供安装/启停/卸载；`bim.pending.precast`/`bim.pending.addins` 旧键未清理。
