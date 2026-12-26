# 机械设计域 UI / 能力复刻第 123 轮验收（2026-12-27）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复并验收。本轮交付：

1. **`DESIGNTABLEEXPORT <path.csv>` 新命令**（设计表 CSV 导出，经既有宿主文件通道）+
   **设计表面板导出 UI 行**（`96353497d` / `a6f7d10b9`）。
2. **`GEOMCONSTRAINT MIDPOINT` 支持 POINT + ARC**（`.ymodel` **minor 95**）（`dc28c6a61`）。
3. **`MATE TANGENT` 球–圆柱**（外切；`MATEFLIP` 无另一侧 → 拒绝）（`a71c5a031`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `96353497d` | **DESIGNTABLEEXPORT**（lane `designtableexport`，23 文件；**新命令 ID 31→32/100**）：`ExtendedCommandId::DesignTableExport`（`extended.rs` 999 行：压缩 4 处 doc）、selectors、`command_table/io.rs`、`ARGUMENT_SELECTORS`、`argument_command.rs` 臂、`session/mod.rs` + 新 `session/design_table_export.rs`；授权同 BOMEXPORT（Viewer-legal）；参数单非空路径 token（照 `parse_bomexport_argument`；非法 `design-table-export.path`）；CSV：`self.param_list()` → 表头 `PARAMETER` + 各命名配置（`configurations` 顺序）+ `BASE`；行 = 参数名 + 各配置有效值（按配置名匹配、缺失空字段）+ 基值；`format!("{value}")`（12.0→12）；RFC4180 复用 `bom_export::push_record`；无配置 → `PARAMETER,BASE`；无参数/无文档 → `design-table-export.no_parameters` 不写文件；写失败 → `unsupported-runtime: design-table-export`/`design-table-export.write_failed`；成功 record_command+状态行，不改文档/不 bump revision；无 schema/minor；前端 `argument-commands.ts`（984 行）加 DESIGNTABLEEXPORT、`command-text.ts` CASE_PRESERVING、`command-domains.ts` mechanical、`catalog.ts`、`helpers-host-names-a.ts`、`ARGUMENT_COMMANDS` 快照 66→67；`ExtendedCommandId::ALL` 428→429、`EXPECTED_COMMAND_COUNT`(base) 369 不变；i18n `draw.kind.designtableexport` 成对；测试 `tests_commands/design_table_export.rs` 7 项 + `snap_grid` golden + 前端 `design-table-export.test.ts` 3 项。 |
| `a6f7d10b9` | **设计表导出 UI**（lane `designtableexportui`，7 文件，仅前端）：`design-table.ts` `designTableExportCommand(path)`（trim 空/含空白/控制字符 → null；否则 `DESIGNTABLEEXPORT ${path}`）；`DesignTable.tsx`（431 行）`run(command, invalidKey = 'configurations.design_table.invalid')`；表单后新增 `.design-table__export` 行：label `export_label`（导出文件/Export file）+ 受控 text 输入 `exportPath`（placeholder `export_placeholder`（文件名.csv/file.csv）/`spellCheck=false`）+ 按钮 `export_button`（导出设计表（CSV））→ `run(designTableExportCommand(exportPath), 'configurations.design_table.export_invalid')`；`disabled={disabled || busy}`；成功后不清空路径；单 invoke、无乐观状态；CSS `.design-table__export`；i18n `configurations.design_table.*` 23→27 键 + hint 补导出说明（两目录 10994→10998）；`design-table.test.ts` 676→788 行（helper 纯测试 + 源码断言 + 计数同步：`<input` 2→3、disabled 6→8、apply-button 4→5、键 23→27）。 |
| `dc28c6a61` | **MIDPOINT POINT+ARC**（lane `midpointarc`，36 文件）：选择 1 POINT + 1 LINE 或 1 ARC（归一化 `[point, curve]`；CIRCLE/退化 ARC → `constraint.midpoint_entities`（消息含 ARC））；弧中点方向 `e=(cos(start+sweep/2), sin(start+sweep/2))`（沿用 CIRCLE/ARC 2D 映射哲学，不校验平面 normal）；求解器 `Constraint::MidpointArc { point, center, radius, e }` 残差 2 `p − (center + r·e)`（非有限 e → 新 `SolveError::InvalidMidpointArc`）；映射/写回（点、弧中心/半径可动；FIX 弧时点精确到弧中点）/undo/conflict 零写入/DELCONSTRAINT/重开；**minor 95**：`FORMAT_MINOR_MIDPOINT_ARC=95`、`FORMAT_MINOR=95`、`document_minor` 最先判 95→94→…；读门禁 `read/midpoint_arc_gate.rs` 在 tangent-ellipse 前拒 `minor<95`；`DocumentSnapshot::has_midpoint_arc_constraint()` 新 `snapshot/midpoint_arc_tier.rs`（midpoint 行任一 id class `cad:Arc`）；既有 9 个 minor 测试 FORMAT_MINOR 断言同步 95 + archive；新 `midpoint_arc_minor.rs` 8 项；connector：内部 `Geometry` 新 `Arc` 变体（`AssocConstraintNodeData::Arc` 不再折叠为 Circle），`ACMIDPOINTCONSTRAINT` 真实映射 POINT+LINE / POINT+ARC（POINT+CIRCLE 仍按名拒绝），DXF+DWG 往返；既有 ARC 约束改经 `is_radial()`；i18n 两目录 MIDPOINT hint 补 ARC（`mechanical-copy-clean.test.ts` 同步）；测试 solver 4 + `constraint_roundtrip_midpoint_arc.rs` 8。 |
| `a71c5a031` | **TANGENT 球–圆柱**（lane `tangentsaxis`，10 文件）：`mate_tangent.rs` 新 `sphere_axis_geometry`；`tangent_delta` 新 `(Center, Axis)`/`(Axis, Center)`：`q=a+d·dot(c−a,d)`、`v=c−q`、`dist=|v|`、`radial=v/dist`（dist≈0 → `perpendicular_to(d)`）、`target=r_s+r_c`；第二参 Axis（圆柱组件）平移 `radial*(dist−target)`、第二参 Center（球组件）平移 `radial*(target−dist)`；无旋转；`flipped=true → None`（MATEFLIP → `mateflip.tangent_unsupported` 零写入）；圆锥 radius None 仍拒；`tangent_pair_supported` 加 Center+Axis(radius Some) 双向；稳态按当前侧幂等；`assembly.mate.tangent_reference`/`concentric_reference`/`mateflip.tangent_unsupported` 文案补球–圆柱；旧“球–圆柱 tangent 拒绝”断言同步移除（`assembly_tangent_sphere.rs`/`assembly_tangent_sphere_pair.rs` 拒绝数组删球–圆柱；`assembly_sphere_concentric.rs` tangent 拒绝选择改球+圆锥）；新 `assembly_tangent_sphere_axis.rs` 7 项（两顺序外切与 undo、轴向自由、+Y 偏置、轴上 `perpendicular_to(+Z)=+Y` 回退两顺序、MATEFLIP 拒绝零写入、保存重开保持距离 5、球–锥/球–边拒绝零写入）；无 schema/minor；`mate_tangent.rs` 983 / `app_assembly.rs` 996 / `assembly_sphere_concentric.rs` 1000 行。 |
| `fa640e707` | 主控修复：`assembly_mate_tests.rs` `concentric_centre_mates_reject_faces_edges_and_other_kinds` 里 `Tangent sphere+axis is_none` 断言改为 `is_some`（球–圆柱现已合法；该 helper 的 axis radius Some(3.0)）；前端 `ui-copy-clean-batch5.test.ts` label 计数 885→886、`ui-copy-clean-batch10.test.ts` `LABEL_COUNT 886` + `LABEL_DIGEST` 重算（zh `faba161b…f1fbbd694`、en `d91e844b…4cb8544c91`）；`mechanical-configuration-order.test.ts` “Design Table 键只在 design_table 命名空间”断言豁免 `draw.kind.*` 命令标签（保留配置面板键规则）；`plugins/ai-agent` 本地提交 `084d1c7`（机械所有权加 `DESIGNTABLEEXPORT`）→ gitlink。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r123-2026-12-27/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r123-designtableexport.md`、
`docs/validation-mechanical-ui-r123-designtableexportui.md`、
`docs/validation-mechanical-ui-r123-midpointarc.md`、
`docs/validation-mechanical-ui-r123-tangentsaxis.md`。

## 2. 本轮用户可见变化

- 新命令 `DESIGNTABLEEXPORT <文件名.csv>` 把当前参数/命名配置的设计表导成 CSV（列 = 各配置 +
  BASE；无参数拒绝；不改文档）；设计表面板多了“导出文件”输入与“导出设计表（CSV）”按钮。
- 草图“中点”关系支持“点 + 圆弧”（点落在弧中点，弧起止角决定中点）；`.ymodel` 抬到 minor 95。
- 相切配合支持“球面 + 圆柱面”：球心到圆柱轴距离 = 球半径 + 圆柱半径（保持当前径向侧）；
  球–圆柱无翻转解（`MATEFLIP` 拒绝）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-constraint -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-connector-acadrust --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4963 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1529 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 56 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 710 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo test -p cad-ui-core design_table_export --locked            PASS 7 passed
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked PASS 15 passed
cargo test -p cad-ui-core the_snapunit_grammar --locked           PASS 1 passed
cargo test -p cad-constraint midpoint_arc_tests --locked          PASS 4 passed
cargo test -p cad-app --test constraint_roundtrip midpoint_arc --locked PASS 8 passed
cargo test -p cad-store-zip --test midpoint_arc_minor --locked    PASS 8 passed
cargo test -p cad-store-zip --test archive --locked               PASS 18 passed
cargo test -p cad-app --test assembly_tangent_sphere_axis --locked PASS 7 passed
cargo test -p cad-app --lib assembly --locked                     PASS 63 passed
cargo test -p cad-app --test assembly_tangent_sphere --locked     PASS 6 passed
cargo test -p cad-app --test assembly_tangent_sphere_pair --locked PASS 6 passed
cargo test -p cad-app --test assembly_sphere_concentric --locked  PASS 8 passed
cargo test -p cad-app --test assembly_tangent_cylinder --locked   PASS 7 passed
cargo test -p cad-app --test assembly_tangent_mate --locked       PASS 7 passed
cargo test -p cad-app --test assembly_tangent_flip --locked       PASS 6 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 25 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6523 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10999 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7295 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-tauri-capabilities.py                       PASS（静态文本检查）
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。**已知既有 flake**：`cad-host --lib`
并行运行时 `tests::text3d::the_text3d_command_writes_one_extruded_mesh_row`（outline 字体竞态）偶发
失败；本轮并行一次命中、串行 `--test-threads=1` 通过 740（非本轮改动引入）。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 事件由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r123-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r123-2026-12-27/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`）+ 输出文件 |
|---|---|---|
| `r123-design-table-export.png/.log`（probe `probe-r123-design-table-export.js`，`/tmp/sw26-r94-a.ymodel`） | typed：`-PARAMETERS NEW r length 20` → `CONFIGNEW small` → `CONFIGSET small r 12` → `CONFIGNEW large` → `CONFIGSET large r 30` → 打开配置管理器 → 在 `.design-table__export` 行填 `/tmp/r123-ui-export.csv` → 点“导出设计表（CSV）”→ 读 `cad_status.error` → typed `DESIGNTABLEEXPORT /tmp/r123-typed-export.csv` → 读状态；随后 cat 两个文件 | `managerTab=true`、`exportRow=true`、`label="导出文件导出设计表（CSV）"`、`button="导出设计表（CSV）"`；UI 导出后 `cad_status.error="DESIGNTABLEEXPORT: wrote 40 bytes of CSV to /tmp/r123-ui-export.csv; the document was not modified"`；typed 导出同文案（`/tmp/r123-typed-export.csv`）；`errors=[]`；文件内容均为 `PARAMETER,large,small,BASE` / `r,30,12,20`（列顺序 = `cad_param_list.configurations` 顺序）。 |

未能验证：
- MIDPOINT 点+弧、TANGENT 球–圆柱的真实 GUI 选择/求解/渲染（Rust：`midpoint_arc_tests` 4、
  `constraint_roundtrip_midpoint_arc` 8、`midpoint_arc_minor` 8、`assembly_tangent_sphere_axis` 7、
  connector 往返等；未做 UI 选择探针）。
- `DESIGNTABLEEXPORT` 在“无参数/写失败/Viewer（无写文件系统）载体”上的真实拒绝（Rust 会话测试
  用 fake 资源；未在 Web/Android 等载体运行）。
- 设计表面板导出行在窄宽托盘下的视觉（CSS 最小规则；无截图对比）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager Decals 仅为显式未提供页；Lights 仍仅两真实光源；装配 MATE TANGENT 仍只支持
   平面–圆柱 / 圆柱–圆柱 / 平面–球 / 球–球 / 球–圆柱（圆锥相切未做）；镜像零部件无派生零件/
   镜像实例标记。
2. 草图：圆角/倒角仅两条 LINE；构造线不能作 LOFT 轴；`DRAWSMARTDIM` 不支持 SPLINE/小轴直径/
   旋转视图；FIX 以当前几何为准；MIDPOINT 仅点-线/点-弧（非圆）；SYMMETRIC 仅 3 种形式；
   PIERCE 的 ARC 用支撑圆、ELLIPSE 用支撑椭圆；TANGENT 椭圆固定、仅直线可动。
3. 孔：THREAD 仅装饰构造圆；15 个公制粗牙/细牙规格；`HOLE POINT` 的 z 规则只在严格体内生效；
   FACE 拓扑与中心材料归属仍采样（面积/形心/边界距离已精确）。
4. 图纸：`SHEETFORMAT` 仅活动图纸、只换模板线与文本锚点，视图/视口坐标不迁移、多标准框并存取
   首匹配；设计表仅**导出** CSV（无导入、无 Design Table 文件/Excel 互操作）；`DRAWTITLE` 依赖
   底边图框；EXTRUDECUT 无 UI 参数栏；Design Table、Markup/Layout 页签未实现；树选项仅“滚动到
   选中项”一个选项；`DETAILVIEW` 边界仅圆/轴对齐矩形/简单多边形；配合树投影 1024 行截断时
   面板 index 可能偏移。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮新增一个命令名 **`DESIGNTABLEEXPORT`**
（新命令 ID 计数 31 → **32/100**；能力计数 129 → **133**）；`.ymodel` minor 94 → **95**
（midpoint arc tier）。行为变更：`MIDPOINT` 新增 POINT+ARC（CIRCLE 拒绝）；`MATE TANGENT` 新增
球–圆柱（旧拒绝断言同步）；`DESIGNTABLEEXPORT` 新命令 + 设计表面板导出行。`plugins/ai-agent`
本地提交新增 `084d1c7`（机械所有权含 `DESIGNTABLEEXPORT`），与此前 `7972997`/`b8de27e`/
`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff` 一样仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
