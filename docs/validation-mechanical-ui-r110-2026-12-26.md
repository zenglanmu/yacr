# 机械设计域 UI / 能力复刻第 110 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复编译/测试/格式并验收。本轮交付：

1. **`GEOMCONSTRAINT TANGENT`**（直线与圆/圆弧相切；真实求解；`.ymodel` **minor 86**）
   （`4294b5f90`）。
2. **图纸格式视图区**：`DRAWVIEW`/`SECTIONVIEW`/`DETAILVIEW`/初始视图等按图纸尺寸使用更大纸面
   区域（`view_region(W,H)`；A4 逐值不变）（`0f6cc3383`）。
3. **`cad_param_list` 每配置有效参数单元** `rows[].configs`（Design Table 数据源）
   （`76b8342db`）。
4. **设计表（Design Table）UI**：ConfigurationManager 下方参数 × 配置只读矩阵 + 覆盖表单
   （设置/清除覆盖）（`931e23004`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `4294b5f90` | **TANGENT 约束**（lane `tangentconstraint`，33 文件）：`crates/cad-constraint` `Constraint::Tangent { a, b, center, radius, side }`（残差 = `cross(u, center−a) − side·r`；`side∈{+1,−1}` 创建时按当前几何符号确定、不持久化，圆心在线上退化 +1；退化线沿用 `Degenerate`；新 `SolveError::InvalidTangentSide`）+ 4 个求解器测试；域 `ConstraintKind::Tangent`（token `tangent`、arity 2、无值；+2 测试）；`SketchConstraint::Tangent`、`constraint/tangent.rs`、`apply_sketch_constraint*.rs`/`selection_lines.rs`/`nearest_endpoints.rs`：恰好 LINE + CIRCLE/ARC（顺序任意）→ 关系行 `{kind: tangent, entities: 2, value: None}`、`relation_constraints` 映射（line 两端点 + radial center 点与半径变量）、`solve_with_radii`、失败 `constraint.conflict` 零写入、写回/一事务/一步撤销、`DELCONSTRAINT`、Viewer 拒绝；非组合（两 LINE/两圆/其它几何）→ `constraint.tangent_entities`；快照重开重解 residual≈0；`cad-db` `has_tangent_constraint()`；`cad-store-zip` **minor 86** `FORMAT_MINOR_TANGENT_CONSTRAINT`（`document_minor` 最先判定 tangent 行 → 86；`minor<86` 含 tangent 行读 `unsupported_minor`；普通约束仍 33；`FORMAT_MINOR` 85→86、`minor.rs` 表/链断言/归档断言同步；`tests/tangent_constraint_minor.rs` 5）；`cad-connector-acadrust` tangent ↔ `ACTANGENTCONSTRAINT` 导出/导入映射（3 处 exhaustive match + 夹具）；cad-ui-core `parse_geomconstraint_kind` 加 `TANGENT|TAN`；前端 `argument-constraint-grammar.ts`、`ConstraintGlyphs.tsx`（TANGENT 字形/标签）、`ribbon/parametric-panels.ts`（pending→真实 `GEOMCONSTRAINT TANGENT` 按钮）、i18n `draw.kind.geomconstraint.hint`/`ribbon.parametric.geometric.hint`/`mechanical.pending.constraint` 更新并删除 `ribbon.parametric.tangent.pending`；测试 `crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_tangent.rs`（7：line+circle、side=−1、ARC、拒绝码、冲突零写入、幂等、DELCONSTRAINT/Viewer）+ `constraint_roundtrip.rs` 注册；前端 `constraint-argument.test.ts`/`ribbon-parametric-panels.test.ts`/`ui-copy-clean-batch6.test.ts`（KEYS 24→23）。 |
| `0f6cc3383` | **图纸视图区随格式**（lane `sheetview`）：新 `app_drawing_sheet/frame.rs`：`sheet_size(drawing, layout)`（底边图框 `(10,10)→(W−10,10)` 得 W=end.x+10；左边框接受 `(10,H−10)→(10,10)` 两向，H=max(y)+10；任一边缺失回退 A4 (297,210)）、`view_region(w,h)=((30,60),(w−20,h−20))`（A4 `(30,60)-(277,190)` 不变；A3 `(30,60)-(400,277)`；A2 `(30,60)-(574,400)`）；`drawing_title::sheet_width` = `sheet_size(..).0`；`create_sheet` 用格式 (W,H) 的 region 做 fit/clip；`app_drawing_view.rs`（DRAWVIEW/STANDARD 分带按 A4 比例复算，A4=(150,160)，A3 left_max=212.27848101265823/right_min=222.27848101265823）；`app_drawing_section.rs`（父/剖视 viewport + `SECTION A-A` 标签位）、`app_drawing_detail.rs`（父/第二视图/详图 viewport + `DETAIL A`，A4 带 (120,128)，A3 (160.153…,173.507…)+`DETAIL A`）、`app_drawing_items.rs`（`DRAWMODELITEMS` 的纸面边界用 `sheet_size`）；`app_drawing_sheet.rs` 删除 `SHEET_W/H`/`VIEW_MIN/MAX` re-export；测试 `sheet_view_region.rs`（7：A3 clip、A3 DRAWVIEW 落更大区域、SECTION/DETAIL 带、DRAWSMARTDIM/DRAWMODELITEMS 在 A3 上投影越过旧 A4 x=277 仍可落尺寸、无图框回退、frame 单测 4）；既有 `drawing_sheet.rs`（16）/`multisheet.rs`（6）A3/A2 期望同步；A4 全量回归不变。 |
| `76b8342db` | **`cad_param_list` 每配置单元**（lane `paramlistmatrix`）：host `ParamConfigCell { name, value, status }`、`ParamListRow.configs`；`HostCore::param_list()` 对每个配置（`param_configs().rows()` 名称序）调 `resolve_active(parameters, configs, Some(name))` + `evaluate_table`（suppressed 行回退基表值，照主行），错误 `CadError::InvalidInput("<code>: <detail>")` 传播；语义：`ConfigStatus.overridden` 是**整条父链**覆盖集合 → 子继承父覆盖时 cell status=`overridden`、value=父覆盖值（lane 核实源码）；cells 与活动选择无关；wire `crates/cad-ui-core/src/param.rs`：`ParamConfigCell`、`ParamListRow.configs`（`#[serde(default)]`，旧 JSON 缺 → `[]`）+ `from_host` + `lib.rs` 重导出；测试 `crates/cad-host/src/tests/param_list.rs`（8：无配置空 cells、单配置 overridden/inherited、Base/Child 父链、激活一致且不改 cells、rename/delete 跟随、既有 mix suppressed）+ `cad-ui-core/src/host_read/tests.rs`（camelCase 形状、缺字段兼容）；无 schema/minor、不改前端（另一 lane 用契约）。 |
| `931e23004` | **设计表 UI**（lane `designtableui`，仅前端）：`params.ts`：`ParamConfigCell`、`ParamRow.configs`、`parseConfigCells`（缺字段/非数组→[]；name 非空 + value 有限，坏 cell 丢弃；重复 name 留首个；status 原 token，缺失/空→`unknown`）、`configSetCommand(config, target, expr)`/`configUnsetCommand(config, target)`（config trim + `paramTargetToken`；expr trim 非空且无控制字符；非法→null）；新 `domains/mechanical/design-table.ts`（按配置取 cell、`formatParamNumber`+unit、状态标记 key）与 `DesignTable.tsx`（只读矩阵：行=参数（name + kind/unit 摘要）、列=配置（表头 + active 标记）、单元格 `data-status` + 值 + 状态文案（overridden/suppressed），旧 host 缺 configs → `—`；下方覆盖表单：配置 select + 参数 select + 表达式 input + “设置覆盖”/“清除覆盖”（调 helper；唯一 `invoke('cad_command')` 漏斗；宿主拒绝原文 `role=alert`；成功清 expr + `onRefresh()`）；无文档/无配置/无参数禁用与空态；矩阵无行内编辑；不自动激活）；`ConfigurationManager.tsx` 新增 `rows` 状态并把 `<DesignTable configurations rows active disabled onRefresh>` 渲染在列表下方（复用同一 `cad_param_list` 读取，无第二读取回路）；`mechanical-design-table.css`（`data-domain="mechanical"` 作用域，滚动容器）；i18n 成对 15 键 `configurations.design_table.*`（heading/hint/empty/empty_rows/no_document/matrix/column.param/column.config/active/expr/expr_placeholder/invalid/set/unset/refused）；测试 `design-table.test.ts`（451 行）+ `mechanical-configuration-order.test.ts` 同步。 |
| `4cef094b2` | 主控修复：`crates/cad-app/tests/constraint_roundtrip/constraint_roundtrip_tangent.rs` 的 `execute(&mut source, Undo, None).expect("UNDO")` 编译错误（该 helper 返回 `CommandOutcome` 非 Result）→ 去掉 `.expect`；`cargo fmt --all`（sheetview 等文件格式），独立提交。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r110-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r110-tangentconstraint.md`、
`docs/validation-mechanical-ui-r110-sheetview.md`、
`docs/validation-mechanical-ui-r110-paramlistmatrix.md`、
`docs/validation-mechanical-ui-r110-designtableui.md`。

## 2. 本轮用户可见变化

- 草图关系新增“相切”（直线与圆/圆弧）：`GEOMCONSTRAINT TANGENT`（Parametric 面板按钮从 pending
  改为真实命令），求解器真实求解并写回几何；`.ymodel` 随之抬到 minor 86。
- 大图纸（A3/A2/A1/A0）上投影视图、标准三视图、剖视图、详图与 `DRAWMODELITEMS` 现在使用与图纸
  尺寸对应的更大纸面区域（A4 输出不变）。
- 设计表（Design Table）：ConfigurationManager 下方显示参数 × 配置的有效值矩阵（覆盖/抑制有
  状态标记），并在表单中选择配置与参数写入覆盖（`-PARAMETERS CONFIGSET`）或清除覆盖
  （`CONFIGUNSET`）；矩阵读取自新增的 `cad_param_list` 每配置单元。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-domain -p cad-db -p cad-constraint -p cad-app -p cad-store-zip -p cad-ui-core -p cad-connector-acadrust --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4800 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1480 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 383 passed
cargo test -p cad-constraint --lib --locked                       PASS 17 passed
cargo test -p cad-domain constraint --locked                      PASS 5 passed
cargo test -p cad-store-zip --test tangent_constraint_minor --locked PASS 5 passed
cargo test -p cad-store-zip --test archive --locked              PASS 18 passed
cargo test -p cad-app --test constraint_roundtrip --locked       PASS 22 passed（含 tangent 7）
cargo test -p cad-app --lib constraint_import --locked            PASS 3 passed
cargo test -p cad-ui-core constraint_arguments --locked          PASS 10 passed
cargo test -p cad-connector-acadrust constraint --locked         PASS 5 passed
cargo test -p cad-host --lib param_list --locked                 PASS 8 passed
cargo test -p cad-ui-core a_parameter_list_answer_round_trips_with_its_kind --locked PASS 1 passed
cargo test -p cad-app --lib sheet_view_region --locked           PASS 7 passed
cargo test -p cad-app --lib drawing_sheet --locked               PASS 16 passed
cargo test -p cad-app --lib multisheet --locked                  PASS 6 passed
cargo test -p cad-app --lib detail --locked                      PASS 8 passed
cargo test -p cad-app --lib section --locked                     PASS 68 passed
cargo test -p cad-app --lib model_items --locked                 PASS 3 passed
cargo test -p cad-app --lib smart_dim --locked                   PASS 24 passed
cargo test -p cad-app --lib app_drawing_sheet::frame --locked    PASS 4 passed
cargo test -p cad-app --test drawing_projected_view --locked     PASS 7 passed
cargo test -p cad-app --test drawing_section_view --locked       PASS 1 passed
cargo test -p cad-app --test drawing_detail_view --locked        PASS 1 passed
cargo test -p cad-app --test drawing_note --locked               PASS 1 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6446 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10957 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7173 files, limit 1000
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
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r110-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r110-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r110-design-table.png/.log`（probe `probe-r110-designtable.js`，`/tmp/sw26-r94-a.ymodel`） | typed：`-PARAMETERS NEW r length 20` → `CONFIGNEW small` → `CONFIGSET small r 12` → 打开配置管理器（`data-manager-id="mechanical.configurations"`）→ 读设计表矩阵 → 表单选 small/r、表达式 8 → “设置覆盖” → 读矩阵与 `cad_param_list` → “清除覆盖” → 再读 | `managerTab=true`；`tableBefore=[["r","overridden:12 mm已覆盖"]]`；`selectCount=2`、`exprInput=true`、`setButton=true`；设置后 `tableAfterSet=[["r","overridden:8 mm已覆盖"]]`、`listAfterSet=["r=20[small:8:overridden]"]`；清除后 `listAfterUnset=["r=20[small:20:inherited]"]`、`statusError=null`、`errors=[]`。 |

未能验证：
- `GEOMCONSTRAINT TANGENT` 的真实 GUI 选择/求解与渲染（Rust：`cad-constraint` 17、roundtrip 22
  含 tangent 7、connector 5；DXF/DWG 映射夹具；未做 UI 选择探针）。
- A3/A2 图纸上视图/剖视/详图区域的实际像素（Rust `sheet_view_region` 7 + 各既有视图测试；
  探针未截图读坐标）。
- 配置管理器设计表在无配置/无参数/旧 host 缺 `configs` 时的占位（前端测试覆盖；探针只走有配置
  状态）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Decals；Lights 仅两真实光源；相切仅新增草图 TANGENT（装配 MATE TANGENT
   仍只圆柱面）；同心不支持球面；镜像零部件无派生零件/镜像实例标记。
2. 草图：圆角/倒角仅两条 LINE 角点；构造线不能作 LOFT 轴；`DRAWSMARTDIM` 不支持 ELLIPSE/
   SPLINE；切线约束的 side 不持久化、局部投影不保证全局收敛；无几何约束 CD 等命令闭环；
   `GEOMCONSTRAINT` 其它官方关系（MIDPOINT/SYMMETRIC/FIX/PIERCE）未做。
3. 孔：`HOLE FACE` 仅平面面，形心为边界取样平均、不校验孔在体内；无线程/标准孔规格；
   `HOLE POINT` 忽略点 z。
4. 图纸：视图区已随格式扩展（分带按 A4 比例复算）；`DRAWTITLE` 依赖底边图框；设计表矩阵只读 +
   表单编辑（无行内编辑/无 Design Table 文件）；配置表编辑不进撤销；EXTRUDECUT 无 UI 参数栏；
   Design Table、Markup/Layout 页签未实现。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（`GEOMCONSTRAINT` 加
TANGENT 值；`-PARAMETERS`/`cad_param_list`/设计表为新增能力/UI）。`.ymodel` minor **86**：
minor<86 读取器遇到含 `tangent` 约束行的文档按 `unsupported_minor` 拒绝。`plugins/ai-agent`
子模块所有权镜像无需再改；此前本地提交 `7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`
仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
