# 机械设计域 UI / 能力复刻第 112 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复编译/测试/clippy/格式并验收。本轮交付：

1. **`GEOMCONSTRAINT FIX`**（固定选中实体几何；`.ymodel` **minor 88**，constraint 行新增
   additive `fixed` 值）（`5e33318ff`）。
2. **`MATEFLIP` 支持 TANGENT 配合**（圆柱–平面换侧、圆柱–圆柱内切）（`e4769886d`）。
3. **设计表矩阵单元格行内编辑**（`bb6cfedaa`）。
4. **`-PARAMETERS CONFIGPARENT <config> <parent|NONE>`**（重设配置父配置）（`83d3e8523`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `5e33318ff` | **FIX 约束**（lane `constraintfix`，41 文件）：域 `ConstraintKind::Fix`（token `fix`、arity 1）；`ConstraintRow` additive `fixed: Vec<f64>`（`#[serde(default, skip_serializing_if="Vec::is_empty")]`）；validate：fix 行 entities 恰 1、fixed 长度 ∈ {2 POINT, 3 CIRCLE/ARC, 4 LINE} 且全有限（否则 `constraint.fixed:`），非 fix 行带 fixed → `constraint.fixed:`，fix 带 value → 既有 `constraint.value:` 拒绝；缺 fixed 解码为空后校验失败；求解器 `Constraint::FixedPoint { point, x, y }`（残差 `p.x−x`/`p.y−y`；非有限 `InvalidCoordinate`；半径复用 `Radius`）+ 4 个求解器测试；应用层 `SketchConstraint::Fix`、`ConstraintRelation` 加 `fixed: Vec<f64>`（所有构造点补空）、新 `constraint/fix.rs`：恰选 1 个本文件模型空间顶层 LINE/POINT/CIRCLE/ARC（构造/隐藏不阻挡，同 TANGENT 规则）；空选 `constraint.selection_required`；数量/非可固定几何 `constraint.fix_one_entity: FIX fixes exactly one LINE, POINT, CIRCLE or ARC`；外文档 `constraint.foreign_document`、子元素/instance `constraint.not_addressable`、缺失 `constraint.selection_changed`、非模型 `constraint.not_model_space`；从当前几何取 fixed；同实体旧 Fix 被替换（re-FIX 幂等）；冲突 `constraint.conflict` 零写入；一事务/一步撤销；`relation_constraints`：LINE→2×FixedPoint、POINT→FixedPoint、CIRCLE/ARC→FixedPoint(center)+Radius；`relations_to_table`/`from_table` 携带 fixed；DELCONSTRAINT 自动删除；重开 `install_snapshot`/`solve_imported_relations` 由 fixed 重建；**minor 88**：`cad-db DocumentSnapshot::has_fix_constraint()`、`FORMAT_MINOR_FIX_CONSTRAINT=88`（chain 断言 MIDPOINT_SYMMETRIC+1==FIX）、`document_minor` 最先判 fix→88、再 midpoint/symmetric→87、tangent→86；read gate minor<88 含 fix 行 `unsupported_minor`；`FORMAT_MINOR` 87→88；`minor.rs` 表/顶层断言同步；新 `crates/cad-store-zip/tests/fix_constraint_minor.rs`（7）；`constraint_more_minor.rs`/`tangent_constraint_minor.rs`/`archive_two_writes...` 的 FORMAT_MINOR 断言同步 88；connector：acadrust 0.6.9 `ACFIXEDCONSTRAINT` DXF+DWG reader 映射为 Fix（fixed 由源实体几何重建，仅当几何类型一致；不匹配 unresolved）、export 写 ACFIXEDCONSTRAINT（LINE/CIRCLE/ARC geometry node、POINT point node；形状不符 drop `export.constraint.fixed_mismatch`）；测试 `constraint_roundtrip/constraint_roundtrip_fix.rs`（9：LINE/POINT/CIRCLE/ARC、冲突零写入、重开、FIX+MIDPOINT、re-FIX 替换、DELCONSTRAINT、拒绝含外文档/子元素/Viewer、小表）+ `host/tests/constraint_import.rs`；cad-ui-core `parse_geomconstraint_kind` 加 `FIX\|FIXED`；前端 constraint grammar/`ConstraintGlyphs`（FIX 'F' + label `constraint.kind.fix`）/`ribbon/parametric-panels.ts` 原 pending FIX → 真实 `GEOMCONSTRAINT FIX`（lock 图标）；`cad-ui-core/src/session/snapshot/glyphs.rs` 投影 FIX；i18n 两目录 hint 加 FIX、删除 `ribbon.parametric.fix.pending`；`constraint-argument.test.ts`/`ribbon-parametric-panels.test.ts`/`ui-copy-clean-batch6.test.ts`（KEYS 22→21）同步；`cad-host/src/tests/mechanical/body_entity.rs` 仅为新字段补 `fixed: Vec::new()`。 |
| `e4769886d` | **MATEFLIP 支持 TANGENT**（lane `tangentflip`，13 文件）：`mate_tangent.rs` `tangent_delta(..., flipped=false)` 逐字保持；`flipped=true`：圆柱–平面 `target = −target_distance(signed, r)`（另一侧）；圆柱–圆柱轴距 `|r1−r2|`（内切，同径向侧、轴向保留；等半径 `|r1−r2|≤1e-12` → None → `mateflip.tangent_unsupported`）；圆锥 None 不变；`flip_last_mate`（app_assembly.rs）：白名单加 `(MateKind::Tangent, 2)`；翻转前先解析两引用并试算 `tangent_delta(..., true)`，失败零写入报 `mateflip.tangent_unsupported`；随后 toggle + 求解 + 一事务/一步 undo；诊断仍 `mateflip.applied` 含 tangent 与 flipped；设计决策：平面–圆柱 flipped 侧为命令内一次性 delta 移动（`solved_mate_entities` 8 遍不动点循环对 Face+Axis 固定传 `flipped=false` 保持当前侧，避免振荡/净零位移；两 Axis 仍按 `mate.flipped` 内切（幂等）；重开保持保存侧，若其它约束迫使跨过平面会按当前侧重新稳定）；`flipped` 原有字段持久化、无 schema/minor；`draw.kind.mateflip.hint` 两目录更新（concentric/tangent）；测试新 `assembly_tangent_flip.rs`（6：平面侧翻转/再翻回/undo/诊断、圆柱外切→内切→外切/undo、等半径拒绝、圆锥拒绝零写入、保存重开内切）＋ `assembly_tangent_mate.rs`/`assembly_tangent_cylinder.rs`/`assembly_roundtrip*` 旧“tangent 拒绝翻转”断言改为真实翻转。 |
| `bb6cfedaa` | **设计表行内编辑**（lane `designtableinline`，仅前端）：`design-table.ts` 加 `designTableCellEditable`/`designTableCellEditSeed`；`DesignTable.tsx`：`run: Promise<boolean>`（成功 true/失败 false），`editing`/`editText` 独立状态；非 suppressed 且 cell 非 null 的单元格加 `.design-table__cell-edit`“编辑”按钮（aria `configurations.design_table.cell_edit_label` 带 `{param}/{config}`；点击设 `editing={config,param}` 与种子文本 `formatParamNumber(cell.value)`，不改表单 `selectedConfig`/`selectedParam`）；编辑态渲染 `<input className="design-table__edit-input">` + “应用/取消”（Enter 应用、Esc 取消；应用 `configSetCommand(editing.config, editing.param, editText)` → `run(command)`，accepted 才清 editing；取消清 editing 不派发）；suppressed 格仅“取消抑制”不可编辑；`busy`/`disabled` 禁用；仍单 `invoke('cad_command')`；CSS 最小样式（机械作用域）；i18n 成对 +4 键 `edit/edit_apply/edit_cancel/cell_edit_label` + hint 更新（design_table 键 19→23）；测试 `design-table.test.ts`（676 行：helper 纯测试、行内编辑源码断言、i18n 23 键、CSS）。 |
| `83d3e8523` | **CONFIGPARENT**（lane `configparent`，14 文件）：`-PARAMETERS CONFIGPARENT <config> <parent\|NONE>`（恰 3 token；引号 token 规则照 CONFIGSET；裸 `NONE` 清除、引号 `"NONE"` 为字面配置名；缺/多/空/未闭合引号/控制字符 → `param.invalid_value`）；域 `ParamConfig::set_parent(&mut self, Option<String>) -> Result<(), ParamError>`（复用 `validate_name`；自引用 `param.config_cycle`；拒绝保留旧链接）；`ParamOp::ConfigParent { name, parent: Option<String> }`；`DashParametersOps::ConfigParent` + `parse_config_parent` + 选项列表/错误文本/顶部 doc；`param.rs` 映射；`param_config_edit`：未知 config/parent → `param.unknown_config`；自引用/长环 → `param.config_cycle`（消息与 `ParamConfigTable::validate` 的 parent cycle 一致；op 在 `set_parent` 前沿新 parent 链查环，表校验兜底）；同 parent/已无父再 NONE → `param.unchanged` 不 bump；配置表编辑（`TableKind::Configurations`、无 undo、无 schema/minor）；前端 `isDashParametersArgument` 接纳 CONFIGPARENT（3 token）；测试 `cad-domain` 5 项、`cad-ui-core` 新 `tests_param/param_config_parent.rs`（7：语法/引号/NONE/继承/三级链/字面 NONE 配置/拒绝与环，含激活后半径）、`cad-app` 新 `param_config_parent.rs`（2：revision/scope/undo/落库/no-op、未知/自引用/环零写入）；`parameters.test.ts` +8 断言。 |
| `362e27053` | 主控修复：`app_assembly.rs` `let id = (*component)?;` 编译错误（`Option<&EntityId>` → `*component?`）；`cad-domain/src/constraint.rs` 测试 `fix_keeps_one_entity_and_rejects_zero_or_duplicate_ids`：`[1,1]` 先触发 arity（对 arity=1 的 Fix 无 duplicate 路径）→ 期望改为 `constraint.arity:`；clippy `manual_range_patterns`（`2 \| 3 \| 4` → `2..=4`）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r112-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r112-constraintfix.md`、
`docs/validation-mechanical-ui-r112-tangentflip.md`、
`docs/validation-mechanical-ui-r112-designtableinline.md`、
`docs/validation-mechanical-ui-r112-configparent.md`。

## 2. 本轮用户可见变化

- 草图关系新增“固定”（`GEOMCONSTRAINT FIX`）：锁定一个 LINE/POINT/CIRCLE/ARC 的当前几何；
  Parametric 面板按钮从 pending 改为真实命令；`.ymodel` 抬到 minor 88。
- 相切配合可用 `MATEFLIP` 翻转：圆柱–平面换到另一侧；两圆柱由外切变内切并可翻回。
- 设计表矩阵单元格可直接行内编辑（“编辑”→输入→应用/Enter；Esc/取消退出；已抑制格需先
  取消抑制）；此前只有表单与单元格快捷按钮。
- 配置继承链可改：`-PARAMETERS CONFIGPARENT <config> <parent|NONE>`（清除/换父；环与自引用
  拒绝）。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-constraint -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-connector-acadrust -p cad-host --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4818 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1495 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 398 passed
cargo test -p cad-constraint --lib --locked                       PASS 27 passed
cargo test -p cad-domain constraint --locked                      PASS 13 passed
cargo test -p cad-domain param::config --locked                   PASS 25 passed
cargo test -p cad-domain assembly --locked                        PASS 16 passed
cargo test -p cad-app --test constraint_roundtrip --locked       PASS 40 passed
cargo test -p cad-app --lib constraint_import --locked            PASS 4 passed
cargo test -p cad-store-zip --test fix_constraint_minor --locked PASS 7 passed
cargo test -p cad-store-zip --test constraint_more_minor --locked PASS 8 passed
cargo test -p cad-store-zip --test tangent_constraint_minor --locked PASS 5 passed
cargo test -p cad-connector-acadrust constraints --locked        PASS 5 passed
cargo test -p cad-ui-core constraint_arguments --locked          PASS 12 passed
cargo test -p cad-ui-core param_config_parent --locked           PASS 7 passed
cargo test -p cad-app --lib param_config_parent --locked         PASS 2 passed
cargo test -p cad-app --test assembly_tangent_flip --locked      PASS 6 passed
cargo test -p cad-app --test assembly_tangent_mate --locked      PASS 7 passed
cargo test -p cad-app --test assembly_tangent_cylinder --locked  PASS 7 passed
cargo test -p cad-app --test assembly_roundtrip --locked         PASS 25 passed
cargo test -p cad-app --lib mate_tangent --locked                PASS 9 passed
cargo test -p cad-app --lib assembly_mate --locked               PASS 10 passed
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6449 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10964 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7187 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-tauri-capabilities.py                       PASS（静态文本检查）
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。另：本轮开始前手动清理
`target/debug/incremental`（57 GB），磁盘从 73 GB 空闲恢复到 129 GB；之后构建产物增长。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 事件由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r112-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r112-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r112-inline-edit.png/.log`（probe `probe-r112-inline-edit.js`，`/tmp/sw26-r94-a.ymodel`） | typed：`-PARAMETERS NEW r length 20` → `CONFIGNEW small` → 打开配置管理器设计表 → 点单元格“编辑”→ 输入 14 → 点“应用” | `before=["r=20[small:20:inherited]"]`；`editButton="编辑"`、`editInput=true`、`applyButton=true`；应用后 `afterApply=["r=20[small:14:overridden]"]`、`matrixStatus=["overridden"]`、`statusError=null`。 |
| `r112-config-parent.png/.log`（probe `probe-r112-configparent.js`，`/tmp/sw26-r94-a.ymodel`） | typed：NEW r 20 → CONFIGNEW Base → CONFIGNEW Child → `CONFIGSET Base r 12` → 读状态 → `CONFIGPARENT Child Base` → 读 → 试 `CONFIGPARENT Base Child` → 读错误 → `CONFIGPARENT Child NONE` → 读 | `beforeParent={configs:["Base<-","Child<-"], rows:["r=20[Base:12:overridden,Child:20:inherited]"]}`；afterParent `{configs:["Base<-","Child<Base"], rows:["r=20[Base:12:overridden,Child:12:overridden]"]}`；环尝试状态栏 `InvalidInput("param.config_cycle: configuration \"Base\" is part of a parent cycle")`；afterNone 回到 `Child<-` 与 `Child:20:inherited`，`errors=[]`。 |

未能验证：
- `GEOMCONSTRAINT FIX` 与 `MATEFLIP` tangent 的真实 GUI 选择/求解/渲染（Rust：constraint_roundtrip
  40、fix_constraint_minor 7、connector 5、assembly_tangent_flip 6 等；未做 UI 选择探针）。
- 平面–圆柱 flipped 侧在后续其它约束迫使组件跨过平面时的稳态（lane 文档风险 1 已声明：会按当前侧
  重新稳定）；重开保持保存侧由测试覆盖。
- 设计表行内编辑的焦点/窄列布局/外部刷新时 editing 未自动清理（lane 文档已声明）；真实键盘
  Enter/Esc 在 DOM 探针中未模拟（源码断言覆盖）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Decals；Lights 仅两真实光源；装配 MATE TANGENT 仍只圆柱面（圆锥相切
   未做）；同心不支持球面；镜像零部件无派生零件/镜像实例标记。
2. 草图：圆角/倒角仅两条 LINE 角点；构造线不能作 LOFT 轴；`DRAWSMARTDIM` 不支持 ELLIPSE/
   SPLINE；TANGENT side 不持久化；FIX 以当前几何为准（无“参数化固定”以外的锚点编辑）；
   MIDPOINT/SYMMETRIC 仅点-线/两点-线形式；PIERCE 等官方关系未做。
3. 孔：`HOLE FACE` 仅平面面，形心为边界取样平均、不校验孔在体内；无线程/标准孔规格；
   `HOLE POINT` 忽略点 z；`HOLE FACE` 倾斜面 profile 不支持中面语义。
4. 图纸：设计表行内编辑已做（无 Design Table 文件）；`DRAWTITLE` 依赖底边图框；`LAYOUTMERGE`
   不参与页码维护；配置表编辑不进撤销；EXTRUDECUT 无 UI 参数栏；Design Table、Markup/Layout
   页签未实现。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（`GEOMCONSTRAINT` 加 FIX
值；`-PARAMETERS` 加 CONFIGPARENT；`MATEFLIP`/设计表为既有命令/面板扩展）。`.ymodel` minor
**88**：minor<88 读取器遇到含 `fix` 约束行（`fixed` 字段）的文档按 `unsupported_minor` 拒绝。
`plugins/ai-agent` 子模块所有权镜像无需再改；此前本地提交 `7972997`/`b8de27e`/`948b5d3`/
`1d2056c`/`fdbfe9b` 仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
