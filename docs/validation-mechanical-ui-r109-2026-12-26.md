# 机械设计域 UI / 能力复刻第 109 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复编译/测试/格式并验收。本轮交付：

1. **图纸格式** `MAKEDRAWING [A4|A3|A2|A1|A0]` / `NEWSHEET [...]`：图框、标题栏、标题字段锚点按
   图纸尺寸参数化；`DRAWTITLE` 从图框推导宽度（`560c817c0`）。
2. **配置特定参数覆盖**：`-PARAMETERS CONFIGSET <config> <target> <expr>` /
   `CONFIGUNSET <config> <target>`（`3cfea0ac6`）。
3. **`DRAWSMARTDIM` 两条可见模型直线夹角（锐角）**：纸面弧 + `θ.2f°` 文本（`af7022bdb`）。
4. **Sheet List 图纸格式选择**（`SheetList.tsx` 下拉 + `newSheetCommand(format)`）
   （`0701711bb`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `560c817c0` | **图纸格式**（lane `sheetformat`）：`SheetFormat`（A4 297×210、A3 420×297、A2 594×420、A1 841×594、A0 1189×841；token/parse 大小写不敏感）+ `CommandPayload::SheetFormat(SheetFormat)`（`ids.rs`/`command_payload.rs` 保持 1000 行）；`sheet_w.rs` `create_sheet`：payload None → A4、`SheetFormat` → 格式、其它 → `drawing.sheet_payload`；图框 `(10,10)-(W−10,H−10)`；标题栏右下锚定 `left=W−130/right=W−10/bottom=10/top=48`（A3: left=290；A4 left=167、A2 left=464、A0 left=1059 与旧 A4 逐值一致——任务书里 A3 title x=280 的笔误由 lane 按公式改正为 290，Text (293,33)/(356,33)）；字段锚点 `DrawingTitleField::anchor_on(W)`：Title/Scale `(left+3, 33/15)`、Sheet `(left+66, 33)`；`drawing_title.rs` 的 `sheet_width` 从活动图纸底边图框推导（paper 空间 layer 0 的 LINE：`start≈(10,10)`、`end.y≈10`、最长者 → `W=end.x+10`；无图框回退 297）；`DRAWTITLE` 用该宽度锚点重写（A4 行为逐字不变）；`VIEW_MIN`/`VIEW_MAX` 固定 A4 区域 `(30,60)-(277,190)`（大图纸上视图仍落左上该区域，文档写清）；`MAKEDRAWING`/`NEWSHEET` 进入 `ARGUMENT_SELECTORS`（可选 format token，无参数仍走 bare 路径；非法 `drawing.sheet_format`）+ selector/point_style 分派 + golden 列表；前端新 `argument-drawing-sheet-grammar.ts`（两键 `MAKEDRAWING`/`NEWSHEET` 可选取值）+ `argument-commands.ts` spread（995 行）+ 3 个 `ARGUMENT_COMMANDS` 精确键序快照；测试 `crates/cad-app/src/tests/drawing/drawing_sheet.rs`（+7）、`multisheet.rs`（+2）、`sheet_format_arguments.rs`（3）、`drawing-sheet-format.test.ts`；i18n 未改；无 schema/minor。 |
| `3cfea0ac6` | **配置特定参数覆盖**（lane `configset`）：域 `ParamConfig::clear_override`（`crates/cad-domain/src/param/config.rs` + 测试）；`ParamOp::ConfigSet { name, seq, expr }` / `ConfigUnset { name, seq }`（`payload_extra/param.rs` + label/plan）；`param_config_edit`（`param_command_2.rs`）：未知配置 `param.unknown_config`、未知参数 seq `param.unknown_reference`；`ConfigSet` 在 `set_override` 后用基表替换行探针 + `param::evaluate_table` 校验 kind（`param.unit_mismatch`）、悬空引用、环（`param.cycle`）→ 拒绝零写入；`CONFIGUNSET` 用 `clear_override`，无覆盖 → `param.unchanged`（不抬 revision）；写入走既有 `apply_config_table`（`TableKind::Configurations`，不进撤销，与 CONFIGNEW 等一致；`tables/configurations.json` 的 `overrides` 字段既存，minor 9 不变）；`-PARAMETERS` 语法（`dash_parameters_selector.rs` + `param.rs`）`CONFIGSET <config> <target> <expr>`（≥4 token，config 可引号、名称→seq/正整数 seq、未知 name 留给 `param.unknown_name`）/`CONFIGUNSET <config> <target>`（3 token），错误消息更新；`cad_param_list` 读端 `configurations[].overrides` 是覆盖**条数**（非 seq→expr 列表），激活配置后 `rows[].value` 与绑定几何反映覆盖；父继承/子覆盖/子 unset 回父测试；前端 `argument-extras-grammar.ts` `isDashParametersArgument` 接纳新选项 + `parameters.test.ts`；测试 `crates/cad-app/src/tests/drawing/param/param_config_set.rs`（4）、`crates/cad-ui-core` `tests_param/circle.rs`（语法/round-trip/投影）、domain 18；无新 CommandId。 |
| `af7022bdb` | **两线角度智能尺寸**（lane `angledim`）：`app_drawing_items.rs`（963 行）的 `draw_smart_dim`：refs=0 `selection_required`；>2 `one_entity`（消息改为 "one entity, or two model LINEs for an angle, at a time"）；=1 原流程逐字不变；=2 角度路径 `draw_smart_angle_dim`（新 helper `paper_angle`/`angle_dimension_entities`）：逐 ref 做同套通用校验，非 LINE → `drawsmartdim.angle_lines`；layer 可见未冻结 `not_in_view`；四端点投影在 `viewport.paper_bounds()` 内（`outside_view`）；纸面长度非退化；`θ=acos(clamp(|u1·u2|,0,1))∈(0,90]`，`θ<1e-6` → `drawsmartdim.parallel`；纸面两线交点 P；`r1=u1`、`r2=u2` 或 `−u2`（dot<0 时）取锐角扇区；`ARC { center:P, normal:+Z, radius:12.0mm, start, sweep }`（layer 0、Paper(layout)、draw_order 100）+ TEXT `{:.2}°` 位于 `P+15·(cos mid,sin mid)`（字高 3.5、draw_order 101）；一事务/一步撤销；`objects=[arc,text]`；诊断 `drawing.smart_dimension` 含 `angle {:.2} degrees`；i18n `drawing.item.smart_dimension.hint` 更新（提到两条直线夹角）并同步 `ui-copy-clean-batch4.test.ts`；新测试 `crates/cad-app/src/tests/drawing/smart_dim_angle.rs`（9：90°/30°/150° 锐角+负 sweep、平行/共线、零长、出界、隐藏/冻结、非两 LINE 组合、外文档/子元素/instance/missing/not_model、无图纸、3 选、撤销），`smart_dim.rs` 中两处 LINE+CIRCLE 断言由 `one_entity` 改 `angle_lines`。未改 `sheet_w.rs`/`app_drawing_sheet.rs`（与 lane sheetformat 错开）。无 schema/minor。 |
| `0701711bb` | **Sheet List 格式选择**（lane `sheetlistui`，仅前端）：`sheet-actions.ts` 新增 `SheetFormat`/`SHEET_FORMATS=['A4','A3','A2','A1','A0']`/`DEFAULT_SHEET_FORMAT='A4'`/`isSheetFormat`/`sheetFormatCommand(format): string|null`/`newSheetCommand(format: SheetFormat='A4')`（A4/默认返回裸 `NEWSHEET`，其它 `NEWSHEET X`；运行期非法回退 A4）；`SheetList.tsx`（348 行）`format` state + `<select className="drawing-sheets__format" aria-label={t('drawing.sheets.format')}>`（options A4…A0，value/text 为字面量；onChange 经 `isSheetFormat`）+ `create` 用 `newSheetCommand(format)`（仍单 `invoke('cad_command')` 漏斗）；`style.css` 最小样式；i18n `drawing.sheets.format`（图纸格式/Sheet format）+ 更新 `drawing.sheets.empty`/`hint`（提到格式选择/A4…A0）；测试 `sheet-actions.test.ts`（9：helper 全部格式/非法、SheetList 源码契约、双目录文案）。 |
| `63e4aa759` / `76e5d6bef` | 主控修复：angledim 测试 `selection.replace(...collect())` 补 `collect::<Vec<_>>()`（E0283）；`draw_smart_angle_dim` 未用 `session` → `_session`；测试 `let (mut app, mut session)` → `(app, mut session)`；`param_config_set.rs` 的 `undo_depth==0` 断言改为 `before_undo`（创建参数本身是一条可撤销记录）；`sheet-actions.test.ts` 的 `invoke(` 计数 1→2（面板本来有 SPACE 切换 + 单一 `run` 漏斗；改断言 `invoke('cad_command'` 计 2）；`cargo fmt --all`（含多个 lane 提交文件，独立风格提交 `76e5d6bef`）。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r109-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r109-sheetformat.md`、
`docs/validation-mechanical-ui-r109-configset.md`、
`docs/validation-mechanical-ui-r109-angledim.md`、
`docs/validation-mechanical-ui-r109-sheetlistui.md`。

## 2. 本轮用户可见变化

- 工程图：`MAKEDRAWING A3` / `NEWSHEET A2` 等可按 A4/A3/A2/A1/A0 建图纸（图框、标题栏与标题
  字段随图纸尺寸定位；裸命令仍 A4）；图纸列表的“新图纸”旁新增格式下拉（默认 A4），新建时按所选
  格式发送；`DRAWTITLE` 在新图纸尺寸上仍能找到并改写标题字段。
- 参数：`-PARAMETERS CONFIGSET <配置> <参数> <表达式>` 给命名配置写参数覆盖、`CONFIGUNSET` 清除；
  激活该配置后参数值与绑定几何采用覆盖值；子配置继承/覆盖/取消继承按既有求值。
- 图纸智能尺寸：选中两条可见模型直线 → 写出夹角（锐角）的纸面圆弧 + `θ.00°` 文本，一步撤销。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core -p cad-domain --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4789 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1479 passed / 0 failed / 1 ignored
cargo test -p cad-domain param::config --locked                   PASS 18 passed
cargo test -p cad-app --lib drawing_sheet --locked                PASS 12 passed
cargo test -p cad-app --lib multisheet --locked                   PASS 6 passed
cargo test -p cad-app --lib smart_dim --locked                    PASS 23 passed
cargo test -p cad-app --lib param_config_set --locked             PASS 4 passed
cargo test -p cad-app --lib param_configuration --locked          PASS 2 passed
cargo test -p cad-ui-core sheet_format_arguments --locked         PASS 3 passed
cargo test -p cad-ui-core the_configuration_override_grammar --locked PASS 2 passed
cargo test -p cad-ui-core the_typed_configset --locked            PASS 2 passed
cargo test -p cad-ui-core a_configuration_override_child --locked PASS 1 passed
cargo test -p cad-ui-core the_snapunit_grammar_is_the_documented_one_and_r --locked PASS 1 passed
cargo test -p cad-host param_list --locked                        PASS 3 passed
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 735 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6436 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10943 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7163 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-tauri-capabilities.py                       PASS（静态文本检查）
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

注意：`cad-host --lib` 并行运行时 `tests::text3d::the_text3d_command_writes_one_extruded_mesh_row`
失败（全局 outline 字体引擎与其它 cad-host 测试并发安装的竞态：该测试单独运行通过与串行
`--test-threads=1` 735 passed；本轮未改 cad-host 源码/测试），记为既有并行时序抖动，非本轮回归。

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 事件由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r109-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r109-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r109-sheet-format-ui.png/.log`（probe `probe-r109-sheets.js`，`drawing-mechanical.ymodel`） | 打开图纸 manager 页（`data-manager-id="drawing"`）→ 读格式下拉 → 选 A3 → 点“新图纸” → 再发 typed `NEWSHEET A2` | `beforeLayouts=["Sheet1"]`、`managerTab=true`、`formatSelect=true`、`options=["A4","A3","A2","A1","A0"]`、`defaultFormat="A4"`、`newButton=true`；UI 选 A3 新建后 `afterUiLayouts=["Sheet1","Sheet2"]`、`afterUiError=null`；typed `NEWSHEET A2` 后 `afterTypedLayouts=["Sheet1","Sheet2","Sheet3"]`、`typedStatusError=null`。 |
| `r109-configset.png/.log`（probe `probe-r109-configset.js`，`/tmp/sw26-r94-a.ymodel`） | typed：`-PARAMETERS NEW r length 20` → `CONFIGNEW small` → `CONFIGSET small r 12` → `CONFIG small` → 读 `cad_param_list` → `CONFIGUNSET small r` → 再读 | `errors=[]`、`active="small"`、`overrides=["small:1"]`、`rows=["r=12"]`；UNSET 后 `overrides=["small:0"]`、`rowsAfterUnset=["r=20"]`、`statusError=null`。 |

未能验证：
- 图纸格式的纸面像素（图框/标题栏/文本位置由 Rust 12+6 项断言；探针只验证面板下拉/新建
  产生新图纸与 typed 命令被接受，未读回新图纸尺寸）。
- 两线角度智能尺寸的 GUI 选择与纸面像素（Rust 9 项 + smart_dim 23 项断言；未做运行时选择探针）。
- 配置覆盖在真实 UI 参数面板的显示（`-PARAMETERS` 为命令行；`cad_param_list` 探针读到
  overrides 条数与激活后的值；配置表编辑不进撤销；active 配置覆盖后绑定几何的重算依赖下一次
  选择变化，lane 文档已声明边界）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Decals；Lights 仅两真实光源；相切仅圆柱面、对称仅平面面、同心不支持
   球面；镜像零部件无派生零件/镜像实例标记。
2. 草图：圆角/倒角仅两条 LINE 角点；构造线不能作 LOFT 轴；`DRAWSMARTDIM` 不支持 ELLIPSE/
   SPLINE；两条直线角度只取锐角、交点不校验视图边界。
3. 孔：`HOLE FACE` 仅平面面，形心为边界取样平均、不校验孔在体内；无线程/标准孔规格；
   `HOLE POINT` 忽略点 z；`HOLE FACE` 倾斜面 profile 不支持中面语义。
4. 图纸格式：视图投影区固定 A4 区域（大图纸未利用右侧/下方空间）；`DRAWTITLE` 依赖图框底边
   识别宽度；`DRAWVIEW` 等仍按 A4 clip；配置覆盖无 Design Table 电子表格 UI；配置表编辑不进撤销；
   EXTRUDECUT 无 UI 参数栏；Design Table、Markup/Layout 页签未实现。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（`MAKEDRAWING`/`NEWSHEET`/
`DRAWSMARTDIM`/`-PARAMETERS` 沿用）。`plugins/ai-agent` 子模块所有权镜像无需再改；此前本地提交
`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b` 仍未推送，推送前必须先在 `yacr-ai-agent`
远端发布。
