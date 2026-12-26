# 机械设计域 UI / 能力复刻第 107 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复跨 lane 测试问题并验收。本轮交付：

1. **中面（两侧对称）拉伸 / 切除**：新工具参数 `extrudeSymmetric`（0/1）；EXTRUDE / EXTRUDECUT
   对称语义；FEATUREEDIT 重建保留；`.ymodel` **minor 85**（`f50eb1798`）。
2. **`DRAWSMARTDIM` 支持可见模型 CIRCLE**（Ø 直径文本 + 45° 引线）+ **修订表 DATE/APPROVED
   列宽随内容自适应**（`ca1ae0981`）。
3. **焊件面板“导出切割清单（CSV）”入口**（复用 r95 已合入的 `WELDCUTLISTEXPORT`）
   （`5d4af5b56`）。
4. **SWEEP：显式闭合轮廓 + 开放链 + 构造 LINE 同选**不再 `sweep.ambiguous`（忽略构造 LINE，
   开放链作路径/引导线）（`a6415957d`）。

> 说明：lane `weldcutexport` 核查发现 `WELDCUTLISTEXPORT` 命令本体（扩展命令、cad-ui-core 会话
> 层、前端注册/catalog/i18n、Drawing Tables 面板入口）已在第 95 轮合入 main（`c3bb028d0`），
> 因此该 lane 只补了 WeldmentPanel 的导出入口与对应测试/文档，没有重写既有命令。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `f50eb1798` | **中面拉伸/切除**（lane `extrudemidplane`，42 文件）：新 `ToolParameter::ExtrudeSymmetric`（slot 70，COUNT 71，键 `extrudeSymmetric`，Number 0/1 默认 0；授权 EXTRUDE 与 EXTRUDECUT；Work-only）；validate 通道 `tool parameter ... must be one of 0 (one side) or 1 (both sides)`、命令层 `extrude.symmetric_invalid: the extrude symmetry flag must be 0 (one side) or 1 (both sides)`。`app_extrude/midplane.rs`（新）：`translate_curves_z`（Line/Circle/Arc 平移，Unsupported 拒绝）；EXTRUDE symmetric：忽略距离符号、总长 |d|、轮廓沿 +Z 平移 −|d|/2 后沿 +Z 单次 `ExtrudeProfile`；EXTRUDECUT 对称：through-all 总长 = 2·(max(|max.z−profile_z|, |profile_z−min.z|)+margin)、平移 −total/2 后单次 Extrude+Subtract（单侧路径逐字不变）；轮廓仍限 XY 平行平面（倾斜面 profile 按既有码拒绝）。历史行 additive `symmetric: bool`（仅 true 写键）；`.ymodel` **minor 85**：`FORMAT_MINOR 84→85`、`FORMAT_MINOR_EXTRUDE_SYMMETRIC=85`、`document_minor` 最先判定、minor<85 携带 `symmetric:true` 按 `unsupported_minor` 拒绝、`from_json` 接受布尔并拒非布尔、旧档缺省 false；单侧行保持 38；FEATUREEDIT/DELETE/REORDER/ROLLBACK 重放读行字段；新 `crates/cad-store-zip/tests/extrude_symmetric_minor.rs`（5）。前端：`draw.extrude` owner keys 加 `extrudeSymmetric`、spec 0/1 命名闭集、`CadToolParams.extrude_symmetric` 仅 draw.extrude 活动时投影、i18n 两目录各 +4 键；`tool-parameters.test.ts` 同步。测试：`crates/cad-app/src/tests/drawing/extrude_profile/midplane.rs`（新）、`extrude_profile` 48、`extrude_symmetric` 1、`tool_parameter` 3、`feature_history_roundtrip` 4、`extrude_distance` 1、`extrude_symmetric_minor` 5。边界：EXTRUDECUT 无 draw tool/状态栏 owner（无 cut 专用参数行，可经 `cad_set_tool_parameter` 或在 EXTRUDE 工具中设置后执行 cut）；真实 kernel NOT VERIFIED。 |
| `ca1ae0981` | **绘图润色**（lane `drawpolish`）：`app_drawing_paper_tables.rs` 修订表 DATE/APPROVED 列宽自适应：`clamp(max(24, 表头宽, 最长非空值文本宽+2.0 mm), 24, 64)`（ASCII 0.6×字高 3.5、非 ASCII 1.0×字高；REV=20、DESCRIPTION=120 不变；短值仍 `[20,120,24,24]`；长值使表格向右加宽、锚点不动；最大总宽 268；超 64 截宽不截文）。`app_drawing_items.rs` `draw_smart_dim` 支持可见模型 `CIRCLE`（XY 平面、面向活动视图）：`paper_center = viewport.model_to_paper(center)`、`paper_radius` 由 `model_to_paper(center+(r,0,0))` 距离；写 `Ø{diameter:.2}` 纸面 TEXT + 45° 纸面引线 LINE（复用 `diameter_dimension_entities`，新导出到 `app_drawing_sheet`）；拒绝：隐藏/冻结/越界/非 XY 平面/退化/多选/子元素/instance/外文档；其它几何仍 `drawsmartdim.not_line`（消息更新，旧圆拒绝断言改为 ARC）；一事务/一步撤销。i18n `drawing.item.smart_dimension.hint` 两目录更新；测试 `crates/cad-app/src/tests/drawing/smart_dim.rs`（8）、`crates/cad-app/tests/drawing_revisions.rs`（14：短值不变、长 DATE、长 APPROVED、双长、重跑/撤销、clamp 64）。 |
| `5d4af5b56` | **焊件面板导出切割清单入口**（lane `weldcutexport`，仅前端）：`weldment.ts` re-export `weldCutListExportCommand`/`weldCutListExportPathValid`（复用 `domains/drawing/tables.ts` 路径语法）；`WeldmentPanel.tsx` 新增 `exportPath` state、`cutExport`、末尾“导出切割清单（CSV）”fieldset（legend/hint/路径输入 + placeholder + apply 按钮，`disabled={locked}`；`run(cutExport, 'weldment.panel.cutexport.invalid')` → 本地校验先于唯一 `invoke('cad_command')` 漏斗、宿主拒绝原文 `role=alert`）；i18n 6 键（`weldment.panel.cutexport.*`）；测试 `mechanical-weldment-panel.test.ts` 更新（617 行）。既有 `WELDCUTLISTEXPORT` 命令本体无改动（Work-only；CSV 列 ITEM/SECTION/LENGTH/QTY；空清单 `weldcutlistexport.no_cutlist`；无文件系统 `unsupported-runtime: weld-cutlist-export`）。 |
| `a6415957d` | **SWEEP 构造线优先级**（lane `sweepclear`）：`crates/cad-app/src/app_sweep_guide.rs`（810 行）：显式闭合轮廓 + `chains` 非空时，若 `lines` 全为构造 LINE → `lines.clear()` 忽略这些构造 LINE，开放链按既有 path/guide 规则决定；混有非构造 LINE 仍 `sweep.ambiguous`（消息逐字不变）；无 chains/无 profile/guide 规则/单构造 LINE 作 path 的既有行为不变；无新错误码/诊断。测试 `crates/cad-app/src/tests/construction.rs` 新增 5 项（构造 LINE + 开放链 + 显式轮廓成功（10 面、max z=5）；非构造 LINE 混选仍 ambiguous；构造 LINE + 开放链 path + guide 成功（含 (3,4,5)、10 面，引导带侧四边形拆 8 三角）；两条构造 LINE 链无开放链回归成功；无 profile 仍 `sweep.profile_missing`）。 |
| `dd9ae3e41` | 主控修复：`crates/cad-app/src/tests/construction.rs` 新测试两处单段直路径在无 modeler 的测试夹具下会走内核分支（`unsupported-runtime: solid-modeler`）→ 改为两段/两 LINE 链（多段路径走自建 B-rep）并修正面数断言（多段 10 面、引导带拆三角 10 面；原 6 面）；`crates/cad-app/tests/drawing_revisions.rs` 的 24 字符批准人测试数据 `ReviewerReviewerReview` 实为 22 字符 → 改 `ReviewerReviewerReviewer`（两处，期望宽 52.4 不变）；`app_drawing_paper_tables.rs` clippy `manual_clamp` → `.clamp(...)`；`apps/desktop-ui/test/text-parameters.test.ts` `TOOL_PARAMETER_SPECS` 计数 65→66（新增 extrudeSymmetric）；`cargo fmt`。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r107-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r107-extrudemidplane.md`、
`docs/validation-mechanical-ui-r107-drawpolish.md`、
`docs/validation-mechanical-ui-r107-weldcutexport.md`、
`docs/validation-mechanical-ui-r107-sweepclear.md`。

## 2. 本轮用户可见变化

- 拉伸/拉伸切除新增工具参数“两侧对称”（`extrudeSymmetric` 0/1；参数栏在 EXTRUDE 工具中可见）：
  开启后轮廓沿面法向上下两侧各拉伸总长的一半；历史保留该选项，特征编辑/重排/回滚重建结果一致。
- `DRAWSMARTDIM` 智能尺寸选中视图内的圆 → 写出 `Ø<直径>` 文本与 45° 引线；修订表 DATE/APPROVED
  列宽随最长内容加宽（上限 64 mm），短值保持原列宽。
- 焊件面板末尾新增“导出切割清单（CSV）”区：输入 `.csv` 目标路径后导出切割清单（文档派生，
  ITEM/SECTION/LENGTH/QTY），拒绝原文显示。
- SWEEP：选中的构造中心线与显式闭合轮廓、开放路径同时选中时，不再报“无法区分路径”，开放链
  作路径/引导线、构造线被忽略；普通 LINE 与开放链混选仍拒绝。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core -p cad-store-zip -p cad-db -p cad-domain --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4757 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1470 passed / 0 failed / 1 ignored
cargo test -p cad-app --lib extrude_profile --locked             PASS 48 passed
cargo test -p cad-app --lib extrude_symmetric --locked           PASS 1 passed
cargo test -p cad-app --lib tool_parameter --locked              PASS 3 passed
cargo test -p cad-app --test feature_history_roundtrip --locked  PASS 4 passed
cargo test -p cad-ui-core extrude_distance --locked              PASS 1 passed
cargo test -p cad-store-zip --test extrude_symmetric_minor --locked PASS 5 passed
cargo test -p cad-store-zip --test archive --locked              PASS 18 passed
cargo test -p cad-app --lib construction --locked                PASS 41 passed
cargo test -p cad-app --lib smart_dim --locked                   PASS 8 passed
cargo test -p cad-app --test drawing_revisions --locked          PASS 14 passed
cargo test -p cad-ui-core weldcutlistexport --locked             PASS 6 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6415 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10928 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7143 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-tauri-capabilities.py                       PASS（静态文本检查）
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

注意：`cad-app --lib` 首次全量运行时 `mesh_solids::mesh_jobs_and_exact_booleans_mutually_exclude::outer_shell_starts_one_union_job_over_two_closed_meshes` 失败一次（10 s 轮询/后台 mesh job，疑似并行负载下的时序抖动）；单测 `--test-threads=1` 通过（9 passed），再次全量 `cad-app --lib` 4757 passed / 0 failed。本轮改动不涉及 mesh job 路径。

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 点击由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r107-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r107-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r107-weld-cut-export.png/.log`（probe `probe-r107-weldcutexport.js`，`/tmp/sw26-r94-a.ymodel`） | 点“焊件”行 → 读“导出切割清单（CSV）”区 → 路径填 `/tmp/r107-cutlist.csv` → 点“导出切割清单”（无焊件成员） | `section=true`、`input=true`、`placeholder="/tmp/cutlist.csv"`、`applyButton=true`；状态栏 `InvalidInput("weldcutlistexport.no_cutlist: the document has no weldment cut list; create weldment members with STRUCTURALMEMBER first")`；`/tmp/r107-cutlist.csv` 未被创建。 |

未能验证（本轮仅一处 DOM 探针，其余为 Rust/前端契约测试）：
- 中面拉伸/切除的 GUI 工具参数输入与真实 kernel 结果（Fake modeler 断言请求参数；真实
  solidcore 的任意对称结果 NOT VERIFIED；EXTRUDECUT 无专用参数栏）。
- 圆直径智能尺寸与修订表列宽自适应的纸面像素呈现（Rust 测试断言文本/引线坐标/列宽；
  GUI 选择圆与看图未点验）。
- 切割清单导出的成功 CSV 写入（`weldcutlistexport` 6 项会话测试覆盖 CSV 内容/写失败/无文件
  系统；探针只验证面板入口与空清单拒绝原文；未走真实文件通道出文件）。
- SWEEP 构造线优先级的 GUI 选择（`construction` 41 项、`drawing::sweep` 25 项契约覆盖）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Decals；Lights 仅两真实光源；相切仅圆柱面、对称仅平面面、同心不支持
   球面。
2. 草图：圆角/倒角仅两条 LINE 角点；构造线不能作 LOFT 轴；`DRAWSMARTDIM` 不支持 ARC/椭圆。
3. 孔：`HOLE FACE` 仅平面面，形心为边界取样平均、不校验孔在体内；无线程/标准孔规格；
   `HOLE POINT` 忽略点 z；`HOLE FACE` 倾斜面 profile 不支持中面语义。
4. 焊件：型材列表无行内重命名/删除（只预填）；`WELDSYMBOL` 引线不持久化关联；自定义/内置页签
   命令重排无拖拽。
5. Design Table、Markup/Layout 页签未实现；EXTRUDECUT 无 UI 参数栏；真实 GPU/OS 输入/像素
   diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮新增工具参数 `extrudeSymmetric`（命令名
无新增：`EXTRUDE`/`EXTRUDECUT` 沿用；`WELDCUTLISTEXPORT` 为 r95 既有命令）。`.ymodel` minor
**85**：minor<85 读取器遇到 `symmetric:true` 的 feature-history 行按 `unsupported_minor` 拒绝。
`plugins/ai-agent` 子模块所有权镜像无需再改；此前本地提交 `7972997`/`b8de27e`/`948b5d3`/
`1d2056c` 仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
