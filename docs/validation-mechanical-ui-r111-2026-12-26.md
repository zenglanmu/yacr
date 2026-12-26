# 机械设计域 UI / 能力复刻第 111 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复编译/格式并验收。本轮交付：

1. **`GEOMCONSTRAINT MIDPOINT` / `SYMMETRIC`**（点在线中点；两点关于直线对称；真实求解；
   `.ymodel` **minor 87**）（`3e0f08af4`）。
2. **配置参数抑制**：`-PARAMETERS CONFIGSUPPRESS <config> <target>` /
   `CONFIGUNSUPPRESS <config> <target>`（`ee81a7812`）。
3. **设计表补充**：抑制/取消抑制按钮 + 矩阵单元格快捷操作（`4bef9232d`）。
4. **图纸标题栏页码 `SHEET n/N` 自动维护**（MAKEDRAWING/NEWSHEET/LAYOUT COPY/DELETE）
   （`ec7f6c055`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `3e0f08af4` | **MIDPOINT/SYMMETRIC 约束**（lane `constraintmore`，36 文件）：`cad-constraint`：`Constraint::Midpoint { point, a, b }`（残差 `p − (a+b)/2`，2 分量）、`Constraint::SymmetricAboutLine { p1, p2, a, b }`（残差 `cross(u, mid−a)` 与 `dot(u, p2−p1)`，u 单位方向；退化轴 `SolveError::Degenerate`）+ 6 个求解器测试；域 `ConstraintKind::Midpoint`（token `midpoint`、arity 2）/`Symmetric`（token `symmetric`、arity 3），值必须 None，重复实体校验扩为全体两两比较，JSON 往返/arity/value 测试；应用层新 `constraint/midpoint_symmetric.rs`：MIDPOINT 归一化 `[point, line]`、SYMMETRIC 归一化 `[point1, point2, line]`（保留两点选择顺序；同轴同点对幂等）；拒绝码空选择 `constraint.selection_required`、`constraint.midpoint_entities`/`constraint.symmetric_entities`、其余罗马通用校验沿用；`relation_constraints`/`relations_to_table`/`from_table` 映射；`solve_imported_relations` 补 POINT 写回；`solve_relations` 诊断加 point(s) 计数；新测试 `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_more.rs`（9：成功/撤销/重开/归一化/幂等/错误选择/Viewer/DELCONSTRAINT/冲突）；持久化 **minor 87**：`FORMAT_MINOR 86→87`、`FORMAT_MINOR_MIDPOINT_SYMMETRIC_CONSTRAINT=87`、`document_minor` 最先判 midpoint/symmetric → 87（tangent 仍 86、普通 33、无约束 4）、读门禁 minor<87 含新 kind → `unsupported_minor`、`minor.rs` 表/链/再导出同步、`cad-db` 新谓词 `has_midpoint_constraint()`/`has_symmetric_constraint()`、新 `crates/cad-store-zip/tests/constraint_more_minor.rs`（8）、`tangent_constraint_minor.rs`/`archive_two_writes...` 的 `FORMAT_MINOR` 断言同步 87；connector：`ACMIDPOINTCONSTRAINT`/`ACSYMMETRICCONSTRAINT` 真实导入/导出映射（POINT→`point_node`、LINE→`geometry_node`；形状不符 `unresolved`/`export.constraint.geometry_mismatch`）+ `tests_export_constraints.rs` DXF/DWG 往返（Midpoint `[6,1]`、Symmetric `[6,7,1]`）；cad-ui-core `parse_geomconstraint_kind` 加 `MIDPOINT\|MID`、`SYMMETRIC\|SYM`；前端 `argument-constraint-grammar.ts`、`ConstraintGlyphs.tsx`（M/S）、`parametric-panels.ts`（SYMMETRIC pending→真实按钮、新增 MIDPOINT 按钮）；i18n 新增 `constraint.kind.midpoint`、删除 `ribbon.parametric.symmetric.pending`、hint 更新；测试 `constraint-argument.test.ts`/`ribbon-parametric-panels.test.ts`/`ui-copy-clean-batch6.test.ts`（KEYS 23→22）。 |
| `ee81a7812` | **配置参数抑制**（lane `configsuppress`，14 文件）：域 `ParamConfig::unsuppress(&mut self, seq) -> bool`（文档：suppress 幂等、不清 override、同配置 suppression 胜出；测试 override/suppress 共存与 unsuppress 恢复、子配置 toggle 回父抑制）；`ParamOp::ConfigSuppress/ConfigUnsuppress`（无 undo 步）；`param_config_edit` 派发：未知配置 `param.unknown_config`、未知参数 `param.unknown_reference`、`suppress`/`unsuppress`、沿用 `next==current` no-op（重复抑制/取消 → `param.unchanged` 不 bump）与 `apply_param_config_table` 尾部；`dash_parameters_selector.rs`：`DashParametersOps::ConfigSuppress/ConfigUnsuppress`、共用 `parse_config_suppress`/`parse_config_unsuppress` + `take_config_and_target`（CONFIGUNSET 改用它，错误文本不变），unknown-option 列表更新；`cad-ui-core/src/session/param.rs` 两臂转 `ParamOp`；`argument-extras-grammar.ts` `isDashParametersArgument` 接纳两选项（各 3 token）；测试 `cad-ui-core` 新 `tests_param/param_config_suppress.rs`（语法/拒绝清单、typed round-trip：active 主行 suppressed + 基表回退、configs cell suppressed、CONFIGUNSUPPRESS 恢复、重复 no-op、未知配置/名称/seq 拒绝零写入、父抑制子继承 + 子 CONFIGSET 重新启用 + CONFIGUNSET 回父抑制 + 保留 override/unsuppress 恢复）、`cad-app` 新 `tests/drawing/param/param_config_suppress.rs`（4：写入 revision+1、ChangeSet 仅 Configurations、无 undo、no-op、拒绝、共存/父链）；`parameters.test.ts` 成功/引号 config/数字 seq/缺参/多参断言；无 schema/minor（`configurations.json` suppressed 字段既存）；`param_arguments.rs` 仅顶部语法 doc 同步。 |
| `4bef9232d` | **设计表补充**（lane `designtableactions`，仅前端）：`params.ts` 抽 `configTargetCommand(verb, config, target)`、新增 `configSuppressCommand`/`configUnsuppressCommand`（复用 CONFIGSET 的 config trim/引号/控制字符与 `paramTargetToken`）；`DesignTable.tsx`：表单按钮顺序 设置覆盖→清除覆盖→抑制→取消抑制（`assembly-mates__apply-button` + `disabled={formDisabled}`、同一 fieldset），矩阵 `<td>` 内 overridden → `.design-table__cell-action`“清除覆盖”（aria `cell_clear_label` 带 `{param}/{config}`；`configUnsetCommand(config.name, row.name)`），suppressed → “取消抑制”（`cell_unsuppress_label`；`configUnsuppressCommand(config.name, row.name)`），`disabled={disabled || busy}`，不调 setSelectedConfig/setSelectedParam，`run` 统一清 expr + `onRefresh`，仍单 `invoke('cad_command')`；`mechanical-design-table.css` `.design-table__cell-action` 规则（机械作用域）；i18n 成对 +4 键（suppress/unsuppress/cell_clear_label/cell_unsuppress_label）+ hint 更新；测试 `design-table.test.ts`（543 行：helper 构造/拒绝、四按钮顺序、formDisabled 5 处、cell-action 2 处、aria 占位、选中 setter 各 1 处、invoke 1 处、CSS、i18n 19 键）。 |
| `ec7f6c055` | **图纸标题栏页码自动维护**（lane `sheetnumbers`，8 文件）：`drawing_title.rs` 新增 `sheet_number_text`/`parse_sheet_number`/`is_default_sheet_number`/`SheetNumberPatch`/`renumber_sheet_titles`（`anchor_matches` pub(crate)；`default_text(Sheet)` 仍 "SHEET 1/1" 供占位）；`sheet_w.rs create_sheet`：新 sheet 直接写 `SHEET {total}/{total}`，既有 sheets renumber 并入同一次批写与同一 undo record（旧标题 before/after 进撤销补丁；`outcome.objects` 语义不变、诊断文本不改）；`app_layout_copy.rs copy_layout`：克隆的 Sheet TEXT 按源图框宽度锚点定位、默认样式改 `SHEET {total}/{total}`（自定义保留）、既有 sheets renumber 同批/同 undo；`app_layout/layout_command.rs LAYOUT DELETE`：**删除被删 layout 的全部 paper 实体 + layout 行** + 剩余 sheets renumber 同批/同 undo（修复此前含图框/标题文本的图纸因 `layout.in_use` 被拒、导致 LAYOUT DELETE 不可达的问题；锁定图层按既有 `layer.locked` 整次拒绝；新增 `layout.delete.paper_entities` 诊断仅当删除非 linked viewport frame 的 paper 实体时）；`LAYOUT RENAME`/`LAYOUTMERGE` 不参与；pattern 仅 `SHEET <digits>/<digits>`（大小写敏感、无额外空白；`01/02` 归一为规范形式），自定义文本保留、锚点缺失/无标题跳过不报错、同锚点多 TEXT 取第一个（与 DRAWTITLE 一致）；测试新 `crates/cad-app/src/tests/drawing/sheet_numbers.rs`（8：NEWSHEET 两次 1/3..3/3、混格式 A2、undo 恢复旧页码、DRAWTITLE CUSTOM 保留、LAYOUT COPY 3 张重编号 + undo、LAYOUT DELETE 中间/活动/最后拒绝、A3 锚点坐标、缺标题/非 pattern）；`multisheet.rs` 第二张断言 "SHEET 1/1"→"SHEET 2/2"；无 schema/minor、无前端/i18n。 |
| `f9d5335c9` | 主控 `cargo fmt --all`（config tests 等格式）。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r111-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r111-constraintmore.md`、
`docs/validation-mechanical-ui-r111-configsuppress.md`、
`docs/validation-mechanical-ui-r111-designtableactions.md`、
`docs/validation-mechanical-ui-r111-sheetnumbers.md`。

## 2. 本轮用户可见变化

- 草图关系新增“中点”（点与直线）与“对称”（两点关于直线对称），Parametric 面板按钮从 pending
  改为真实命令；求解器真实求解并写回；`.ymodel` 抬到 minor 87。
- 配置设计表可“抑制/取消抑制”某参数，矩阵中已覆盖/已抑制的单元格提供“清除覆盖”/“取消抑制”
  快捷按钮；命令为 `-PARAMETERS CONFIGSUPPRESS/CONFIGUNSUPPRESS`，抑制状态显示在矩阵与
  `cad_param_list` 主行/cells（基表回退）。
- 标题栏页码自动维护：新建/复制/删除图纸后各图纸的 `SHEET n/N` 更新（自定义文本保留）；
  含图框/标题文本的图纸现在可被 `LAYOUT DELETE` 删除（其 paper 实体同批删除、可撤销）。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-constraint -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-connector-acadrust --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4812 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1487 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 388 passed
cargo test -p cad-constraint --lib --locked                       PASS 23 passed
cargo test -p cad-domain constraint --locked                      PASS 8 passed
cargo test -p cad-store-zip --test constraint_more_minor --locked PASS 8 passed
cargo test -p cad-store-zip --test tangent_constraint_minor --locked PASS 5 passed
cargo test -p cad-store-zip --test archive --locked              PASS 18 passed
cargo test -p cad-app --test constraint_roundtrip --locked       PASS 31 passed
cargo test -p cad-connector-acadrust constraint --locked         PASS 5 passed
cargo test -p cad-ui-core constraint_arguments --locked          PASS 11 passed
cargo test -p cad-domain param::config --locked                   PASS 20 passed
cargo test -p cad-ui-core the_configuration --locked              PASS 9 passed
cargo test -p cad-ui-core session::tests::tests_param::param_config --locked PASS 6 passed
cargo test -p cad-app --lib param_config_suppress --locked        PASS 4 passed
cargo test -p cad-app --lib configuration_suppress --locked       PASS 2 passed
cargo test -p cad-app --lib sheet_numbers --locked                PASS 8 passed
cargo test -p cad-app --lib multisheet --locked                   PASS 6 passed
cargo test -p cad-app --lib drawing_sheet --locked                PASS 16 passed
cargo test -p cad-app --lib layout_copy --locked                  PASS 5 passed
cargo test -p cad-app --lib layout_commands --locked              PASS 44 passed
cargo test -p cad-app --lib layout_viewport_frames --locked       PASS 5 passed
cargo test -p cad-app --test drawing_multisheet --locked          PASS 1 passed
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6447 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10961 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7180 files, limit 1000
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
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r111-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r111-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r111-design-table-actions.png/.log`（probe `probe-r111-designtable-actions.js`，`/tmp/sw26-r94-a.ymodel`） | typed：`-PARAMETERS NEW r length 20` → `CONFIGNEW small` → `CONFIGSET small r 12` → 打开配置管理器设计表 → 表单选 small/r → 点“抑制” → 读矩阵与 `cad_param_list` → 点“取消抑制” → 读 → 点矩阵单元格快捷按钮“清除覆盖” → 读 | `errors=[]`、`managerTab=true`；`before=["r=20[small:12:overridden]"]`；`suppressButton=true`、抑制后 `afterSuppress=["r=20[small:20:suppressed]"]`、`matrixStatusAfterSuppress=["suppressed"]`；`unsuppressButton=true`、取消抑制后 `afterUnsuppress=["r=20[small:12:overridden]"]`；`cellAction="清除覆盖"`、点击后 `afterCellAction=["r=20[small:20:inherited]"]`、`statusError=null`。 |

未能验证：
- `GEOMCONSTRAINT MIDPOINT/SYMMETRIC` 的真实 GUI 选择与求解/渲染（Rust：`cad-constraint` 23、
  roundtrip 31 含 more 9、connector 5、DXF/DWG 往返夹具；未做 UI 选择探针）。
- 标题栏页码在多图纸上的实际像素（Rust `sheet_numbers` 8 + `multisheet`/`layout_copy`/
  `layout_commands`；未做运行时读回文本探针——drawing 文本不经 DOM 暴露）。
- `LAYOUT DELETE` 删除含图框图纸时的真实渲染（`layout_commands` 44 项覆盖）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Decals；Lights 仅两真实光源；装配 MATE TANGENT 仍只圆柱面；同心不支持
   球面；镜像零部件无派生零件/镜像实例标记。
2. 草图：圆角/倒角仅两条 LINE 角点；构造线不能作 LOFT 轴；`DRAWSMARTDIM` 不支持 ELLIPSE/
   SPLINE；TANGENT side 不持久化；MIDPOINT/SYMMETRIC 仅点-线/两点-线形式（无直线/圆对称、
   无固定 FIX/PIERCE）；`GEOMCONSTRAINT` 其它官方关系未做。
3. 孔：`HOLE FACE` 仅平面面，形心为边界取样平均、不校验孔在体内；无线程/标准孔规格；
   `HOLE POINT` 忽略点 z。
4. 图纸：设计表矩阵只读 + 表单/单元格快捷操作（无行内文本编辑/无 Design Table 文件）；
   `DRAWTITLE` 依赖底边图框；`LAYOUTMERGE` 不参与页码维护；配置表编辑不进撤销；EXTRUDECUT 无
   UI 参数栏；Design Table、Markup/Layout 页签未实现。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（`GEOMCONSTRAINT` 加
MIDPOINT/SYMMETRIC 值；`-PARAMETERS` 加 CONFIGSUPPRESS/CONFIGUNSUPPRESS）。`.ymodel` minor
**87**：minor<87 读取器遇到含 midpoint/symmetric 约束行的文档按 `unsupported_minor` 拒绝。
`plugins/ai-agent` 子模块所有权镜像无需再改；此前本地提交 `7972997`/`b8de27e`/`948b5d3`/
`1d2056c`/`fdbfe9b` 仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
