# 机械设计域 UI / 能力复刻第 99 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复跨 lane 测试/计数/所有权镜像问题并验收。本轮交付：

1. **工程图修订表**（新命令 `REVISION` / `REVISIONTABLE`；持久修订行 + 纸面静态修订表；
   `.ymodel` minor **80**）（`2418c8218`）。
2. **相切配合补全**（`MATE TANGENT` 支持两个圆柱 B-Rep 面的外切；Quick Mates 菜单加入
   同轴心/相切行并更新 follow-up 规则）（`e4fbe53ff`）。
3. **`INSERTCOMPONENT` 支持插入点 Z 与绕 Z 旋转** + 插入零部件面板新增对应输入
   （`7e67a3d93`）。
4. **BOM 面板补全**：导出 CSV、跨图纸汇总、派生列显示与管理（`a6e34464f`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `2418c8218` | **修订行 + 静态修订表**（lane `revisiontable`）：新命令 id `Revision`（`REVISION ADD <text>` / `REVISION DELETE <label>` / `REVISION CLEAR`，语法 `drawing.revision_argument`、说明拒绝 `drawing.revision_description`、未知标签 `drawing.revision_label`、行数上限 64 `drawing.revision.cap`；标签为双射 base-26 的“现有最大标签的下一个”，A→B→…→Z→AA；空 CLEAR 为 unchanged no-op；行编辑不走撤销，只 `note_header_change` 头偏移 + `ChangeScope{header, DrawingRevisions}`，保存分片正确）。`crates/cad-app/src/app_drawing_revisions.rs`；`CommandPayload::Revision(RevisionInput)`；新 `TableKind::DrawingRevisions`（`tables/drawing-revisions.json`，写侧仅非空，读侧校验 `drawing.revision_row`/`drawing.revision_duplicate`/`drawing.revision.cap`）。`CommandId::RevisionTable` 复用静态纸表家族 `PaperTablePayload::RevisionTable`（`crates/cad-app/src/app_drawing_paper_tables.rs`：`REV`/`DESCRIPTION` 两列、专用 draw_order 940 带、重跑只替换自己的旧表、空修订集 `drawing.revisions_empty`、模型空间 `drawing.no_sheet`）。状态 `cad_status.revisions`（`CadRevisionStatus {label, description}`，TS `CadRevisionStatus`/`isRevisions`/`parseCadStatus` 校验，旧宿主 `[]`）。minor **80**：`FORMAT_MINOR_DRAWING_REVISIONS`、`document_minor` 最前判定、`<80` 读 gate、`ymodel::FORMAT_MINOR` 79→80、断言链/归档固定值更新、新 `crates/cad-store-zip/tests/drawing_revisions_minor.rs`。前端：`revisions.ts` helper、`DrawingTablesPanel.tsx` 修订区（添加/逐行删除/二次确认清空/写入修订表、宿主拒绝原文、busy/disabled）、新命令入 `catalog.ts`（`draw.kind.revision`/`draw.kind.revisiontable`）与 mechanical 域表、命令/参数准入与 `gating-document-scoped-tail.ts`；i18n 各 +15 键；`ui-copy-clean-batch5/10` 计数/摘要按新事实重算。测试：`crates/cad-app/tests/drawing_revisions.rs`（5）、`revision_arguments.rs`、`drawing-revisions.test.ts`。 |
| `e4fbe53ff` | **相切补全 + Quick Mates**（lane `mates99`）：`crates/cad-app/src/assembly/mate_tangent.rs` 加 Axis+Axis 分支（d2 绕 a2 旋到 d1；沿第一轴投影得垂直分量 perp，目标轴距 `r1+r2`；`|perp|`≈0 时确定性垂直回退；平移只改垂直分量保留轴向滑动；`flipped` 仍不支持）；`apply_mate` 对 Tangent 接受 {Face,Axis} 两顺序与 {Axis,Axis}，其余（面-面、含边、整组件/整实体/混合）`assembly.mate.tangent_reference`；无需新 MateKind/minor。测试 `assembly_tangent_cylinder.rs`（7）。前端 `selection-quick-mates.ts` 菜单五行 `coincident, concentric, parallel, tangent, more_mates`；`selection-quick-mate-options.ts` kind 扩为四值，follow-ups：parallel=[Flip,LockRotation]，coincident/concentric=[LockRotation]，tangent=[]；测试更新。 |
| `7e67a3d93` | **`INSERTCOMPONENT` Z/旋转**（lane `insertextra`）：`parse_insertcomponent_argument` 剥离尾部 `Z`/`ROTATE` 对（各一次、任意顺序、f64 有限；重复/缺值/非数字/非有限 → `insertcomponent.invalid`，消息含新语法；块名 `Z` 的边界 `INSERTCOMPONENT Z 1 2` 仍解析为 name=Z）；`AssemblyInsertComponent` 加 `rotation_deg`；`insert_component` 校验 insertion 有限（`insertcomponent.invalid`）与 rotation 有限（`insertcomponent.rotation`），传给内部 `InsertBlock`（变换 `T(insertion)·Rz(rotation_deg)·S(1)·T(−base)`）；`INSERTBLOCK` 未改。测试 `assembly_roundtrip_insert_component.rs`（4：Z+旋转/base point/undo/拒绝）。前端 `insertComponentCommand(name,x,y,z,rotation)`（空/0 省略选项，保持旧三 token 形式；普通十进制校验、`1e3→1000` 规范化）、`insertComponentValidationKey` 新键 `assembly.insert.invalid.z`/`.rotation`；`InsertComponentPanel` 新增 Z 与旋转输入；本地 `argument-assembly-grammar.ts` 同步新语法准入；i18n +4 键并更新 hint；`mechanical-insert-component.test.ts` 更新。 |
| `a6e34464f` | **BOM 面板补全**（lane `bompanel`，仅前端）：`bom.ts` 新增 `bomExportCommand(path)`（整段尾路径、无控制字符、`.csv` 小写结尾）、`bomDerivedAddCommand(key,header,source)`、`bomDerivedDeleteCommand(key)`；`BomPanel.tsx` 加导出输入/按钮（成功清空路径、本地校验不派发、宿主拒绝原文）、汇总按钮（**空状态且活动空间为 paper 才启用**——与宿主 `BOMROLLUP` 要求活动图纸无 BOM 一致；无文档/模型空间/已有 BOM 禁用并在 title 说明）、派生列只读列表（key/header/source/删除）+ 添加表单、行内只读值读宿主 `row.derived?.[key]`；`bom.rollup === true` 时派生管理禁用；`style.css` 复用 BOM 作用域新增 1 条；i18n 各 +15 键；测试 `drawing-bom-panel-actions.test.ts`。无后端改动。 |
| `430126ffb` | 主控修复：`assembly_roundtrip_insert_component.rs` 用 `history.get(&document).map(|h| h.undo_depth()).unwrap_or(0)`（空白 controller 初无历史条目，索引 panic）；`mechanical-insert-component.test.ts` 的 coords 本地断言改为匹配 `t(problem ?? 'assembly.insert.invalid.coords')`。 |
| `082dad1d4` | 主控修复：`drawing_revisions.rs` 两个纸表测试先装一条模型 LINE 再 `MAKEDRAWING`（否则 `drawing.empty_model`）；`view3d.test.ts` 的 `DOCUMENT_SCOPED_COMMANDS` 期望清单追加 `REVISION`,`REVISIONTABLE`；`plugins/ai-agent` 子模块 `command-ownership.ts` `MECHANICAL_COMMANDS` 加两命令（子模块提交 `7972997`，**本地 only，未推送**）并更新 main gitlink；`cargo fmt`（插入测试的长表达式）。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r99-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r99-revisiontable.md`、
`docs/validation-mechanical-ui-r99-mates99.md`、
`docs/validation-mechanical-ui-r99-insertextra.md`、
`docs/validation-mechanical-ui-r99-bompanel.md`。

## 2. 本轮用户可见变化

- 装配体 Quick Mates 菜单现在有：重合、同轴心、平行、相切、更多配合（真实 `MATE` 命令）；
  建完配合后的跟随按钮：平行后 Flip + Lock Rotation；重合/同轴心后 Lock Rotation；相切后无。
  相切配合现在支持两个圆柱面（外切）以及圆柱面+平面。
- 插入零部件面板新增“插入点 Z”与“旋转（度）”输入；`INSERTCOMPONENT` 支持 `Z <z>` 与
  `ROTATE <deg>` 选项（默认 0，保持旧形式有效）。
- 工程图“图纸表格”面板新增“修订”区：输入说明添加修订（标签自动 A/B/…）、逐行删除、二次确认
  清空、把修订行写成图纸上的静态修订表；修订行随文档保存。`REVISION ADD/DELETE/CLEAR` 与
  `REVISIONTABLE <x> <y>` 也可在命令行键入。
- BOM 面板可导出 CSV（路径输入）、在空图纸上“汇总 BOM”、查看宿主返回的派生列只读值并添加/
  删除派生列。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core --all-targets --locked PASS
cargo test -p cad-domain --lib assembly --locked                  PASS 14 passed
cargo test -p cad-domain --lib ymodel --locked                    PASS 66 passed
cargo test -p cad-app --lib --locked                              PASS 4649 passed / 0 failed / 3 ignored
cargo test -p cad-app --test drawing_revisions --locked           PASS 5 passed
cargo test -p cad-app --test assembly_tangent_mate --locked       PASS 7 passed
cargo test -p cad-app --test assembly_tangent_cylinder --locked   PASS 7 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 24 passed
cargo test -p cad-app --test assembly_concentric_mate --locked    PASS 5 passed
cargo test -p cad-app --test assembly_face_mate --locked          PASS 7 passed
cargo test -p cad-app --test drawing_projected_view --locked      PASS 7 passed
cargo test -p cad-db --lib snapshot --locked                      PASS 120 passed
cargo test -p cad-store-zip --test drawing_revisions_minor --locked PASS 4 passed
cargo test -p cad-store-zip --test mate_tangent_minor --locked    PASS 4 passed
cargo test -p cad-store-zip --test mate_concentric_minor --locked PASS 5 passed
cargo test -p cad-store-zip --test mate_alignment_minor --locked  PASS 5 passed
cargo test -p cad-store-zip --lib minor --locked                  PASS
cargo test -p cad-ui-core --lib --locked                          PASS 1444 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6292 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10771 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7073 files, limit 1000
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
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r99-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r99-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r99-insert-xyzrot.png/.log`（probe `probe-r99-insert.js`，`assembly-mechanical.ymodel`） | 装配体 → 点“插入零部件” → 选 PART_A → 输入 Z=5、旋转=30 → 点“插入” | `ribbonButton=true`、`rows=["PART_A","PART_B","PART_C"]`、`zInput=true`、`rotInput=true`、`insertButton=true`、`beforeEntities=12` → `afterEntities=13`、`afterError=null`、`alert=null`。 |
| `r99-bom-panel.png/.log`（probe `probe-r99-bom.js`，`drawing-mechanical.ymodel`） | 点 `Sheet1` → 点“焊件切割清单”（drawingTables 动作）在图纸管理器打开图纸表格面板，读 DOM | `layoutTab=true`、`tablesButton=true`；托盘摘要含“材料明细表”；`panelFound=true`；空状态句 `未插入材料明细表；用 DRAWBOM 插入。`；按钮 `插入材料明细表`（可点）、`汇总 BOM`（空图纸可点）、`导出 CSV`（无 BOM 禁用）；`exportInput=true`。 |
| `r99-revision-table.png/.log`（probe `probe-r99-revision.js`，`drawing-mechanical.ymodel`） | 点 `Sheet1` → 打开图纸表格面板 → 修订说明依次输入 `Initial release` / `Tightened tolerance` 点“添加修订” → 点“写入修订表” → 删 B 行 | `section=true`、`descInput=true`、`addButton=true`；`rows=["A:Initial release","B:Tightened tolerance"]`；`writeButton=true`；`beforeEntities=26` → `afterEntities=38`、`alert=null`；删 B 后 `rowsAfterDelete=["A:Initial release"]`。人工看图确认图纸右下出现 `REV`/`DESCRIPTION` 静态修订表及 A 行。 |

未能验证：
- 真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/iOS 运行时。
- Quick Mates 新增行在真实 GUI 中对待选中的圆柱/平面点击并建配合（菜单/后续按钮由测试与源断言
  覆盖；Rust 求解用合成 B-Rep 夹具验证）。
- 修订行随保存/重开后 `cad_status.revisions` 的 GUI 回读（Rust 保存/重装契约测试覆盖；探针未重启）。
- BOM 导出的真实文件写入与宿主拒绝原文（无 BOM 时按钮禁用；helper/面板源码断言覆盖）。
- 大列表滚动/窄屏布局/像素 diff。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Lights / Decals 真实数据（Cameras 为命名视图）。
2. 配合：`CONCENTRIC` 仍仅圆柱 B-Rep 面、`TANGENT` 仅圆柱–平面与圆柱–圆柱外切（球/圆锥/圆边、
   圆柱内切未支持）；Quick Mates 无对称配合。
3. 修订表为静态纸面快照（无关联更新、无日期/批准人/自定义列/列宽模板）；`REVISION` 行编辑不进
   撤销；插入零部件面板无拖放/视口取点/缩放。
4. 普通 CommandManager 按派生 `documentKind`；Markup/Layout 页签未实现；Configuration Tree
   Order 无 Design Table；Hole Wizard 完整能力、草图构造几何、BOM 派生列之外的高级表仍缺。
5. 真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建（revisiontable lane 另跑了 `cargo fmt --all` 与只读脚本检查），lane 文档的
NOT RUN 记录保持。本轮新增命令名 `REVISION`/`REVISIONTABLE`；`plugins/ai-agent` 子模块的
所有权镜像提交 `7972997` **只在本地**，推送到远端前 CI 的子模块 checkout 会失败（按仓库提交
纪律，推送前必须先在 `yacr-ai-agent` 远端发布该提交）。
