# 机械设计域 UI / 能力复刻第 113 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复编译/测试/格式并验收。本轮交付：

1. **`GEOMCONSTRAINT PIERCE`**（点穿过直线/圆/圆弧；`.ymodel` **minor 89**）（`4a90e530d`）。
2. **`DRAWSMARTDIM` ELLIPSE 长轴直径标注**（`a45bd380c`）。
3. **FeatureManager 树选项菜单 + “滚动到选中项”持久化偏好**（`c35b19fb4`）。
4. **焊件型材行内“重命名”快捷入口**（`4349865f0`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `4a90e530d` | **PIERCE 约束**（lane `pierceconstraint`，39 文件）：域 `ConstraintKind::Pierce`（token `pierce`、arity 2、无值；JSON 往返/拒绝测试）；求解器 `Constraint::PointOnLine { point, a, b }`（残差 `cross(u, p−a)`，u 为单位方向；退化线 `SolveError::Degenerate`）与 `Constraint::PointOnCircle { point, center, radius }`（残差 `|p−c|−r`，radius 为求解变量）+ 5 个求解器测试；应用层 `SketchConstraint::Pierce`、新 `constraint/pierce.rs`：恰选 1 POINT + 1 LINE/CIRCLE/ARC（顺序任意，归一化 `[point, curve]`；幂等）；空选 `constraint.selection_required`；数量/类型不符 `constraint.pierce_entities`；外文档 `constraint.foreign_document`/子元素 `constraint.not_addressable`/非模型 `constraint.not_model_space`；构造/隐藏允许；一事务/一步撤销；冲突 `constraint.conflict` 零写入（测试同时 FIX 点与线才稳定冲突）；`relation_constraints`（LINE→PointOnLine，CIRCLE/ARC→PointOnCircle（ARC 用支撑圆不裁剪 sweep））；POINT 写回经既有 `solve_relations`/`solve_imported_relations`（测试断言 `solved 1 point(s)` 且点移动）；DELCONSTRAINT 释放；**minor 89**：`FORMAT_MINOR_PIERCE_CONSTRAINT=89`、`document_minor` 最先判 pierce→89、再 fix 88/…；读门禁 minor<89 含 pierce `unsupported_minor`；`FORMAT_MINOR` 88→89；链/归档断言同步；`DocumentSnapshot::has_pierce_constraint()` 放新 `snapshot/pierce_constraint_tier.rs`（`bytes_equal.rs` 原 999 行移出）；新 `crates/cad-store-zip/tests/pierce_constraint_minor.rs`（8）；connector：`ACPOINTCURVECONSTRAINT` ↔ Pierce（导入校验 1 POINT + 1 LINE/CIRCLE（ARC 作 Circle）归一化，其余 unresolved；导出 POINT 用 point node、几何用 geometry node；形状不符 `export.constraint.geometry_mismatch`；`tests_export_constraints.rs` 加 POINT+LINE 与 POINT+CIRCLE 两条 DXF+DWG 往返）；cad-ui-core 语法 `PIERCE`；前端 `argument-constraint-grammar.ts`、`ConstraintGlyphs.tsx` PIERCE 字形 'P'、`ribbon/parametric-panels.ts` 新 `GEOMCONSTRAINT PIERCE` 按钮（`ui-copy-clean-batch6` 21 KEYS 不变）；`glyphs.rs` 锚点取 POINT 实体位置；i18n `constraint.kind.pierce`（穿透/Pierce）成对 + 两条 hint 更新；测试新 `constraint_roundtrip/constraint_roundtrip_pierce.rs`（7）、`host/tests/constraint_import.rs` 加 imported pierce 行、`tests_constraint_arguments.rs` 加 PIERCE、前端 `constraint-argument.test.ts`/`ribbon-parametric-panels.test.ts` 同步。注意：`ribbon.ts` 的 Sketch 页签仍有 `mechanical.pierce` **pending** 行与 `mechanical.pending.constraint` 文案仍写 PIERCE 不可用（不在本 lane 允许清单内，留给后续轮把该行换成真实按钮并同步 pending 集合/文案/fixture/测试）。 |
| `a45bd380c` | **ELLIPSE 智能尺寸**（lane `ellipsedim`）：单 ref 可见模型**完整** ELLIPSE → `Ø{major:.2}`（major=2·|major_axis|）+ 引线；`paper_center=model_to_paper(center)`、`paper_major=model_to_paper(center+major_axis)`、anchor=`paper_major + 4mm·unit(paper_major−paper_center)`（退化回退 (4,4)）；复用 `radial_dimension_entities`（LINE 100/TEXT 101、layer 0、字高 3.5）；objects=[line,text]；一事务/一步撤销；诊断含 `major diameter {:.2}`；校验顺序：center/major 有限、|major|>1e-9、diameter 有限、ratio ∈(0,1]、start/sweep 有限、完整椭圆 `|sweep| ≥ TAU−1e-9` 否则 `drawsmartdim.ellipse_partial`、normal ±Z（`normal_faces_view` 改 pub(crate)）、center 与 center±major 投影均在 `paper_bounds()` 否则 `outside_view`；其它几何消息更新为 "...a LINE, CIRCLE, ARC or ELLIPSE, or two model LINEs for an angle; other geometry is not implemented"；既有 LINE/CIRCLE/ARC/两 LINE 角度行为与消息不变；新 helper `crates/cad-app/src/app_drawing_sheet/ellipse_dimension.rs`（164 行）避免 `app_drawing_items.rs` 超 1000（989 行）；i18n `drawing.item.smart_dimension.hint` 更新 + `ui-copy-clean-batch4.test.ts` 同步；测试新 `crates/cad-app/src/tests/drawing/smart_dim_ellipse.rs`（7：成功 Ø60.00 文本/引线/位置、旋转长轴、非 XY normal、隐藏/冻结、出界、major/ratio 退化、mode partial、多选等）＋ `smart_dim.rs` 旧 Ellipse 拒绝夹具改 `Point`。 |
| `c35b19fb4` | **树选项菜单 + 滚动偏好**（lane `treeoptions`，仅前端）：新 `tree-options-store.ts`（key `yacr.mechanical.treeOptions` v1 `{version:1,scrollSelectedIntoView:boolean}` 默认 true；容错 hydrate（缺失/坏 JSON/版本/类型/缺字段 → 默认，不写不删；>4096 拒绝；多余字段忽略）；真实变化才写/通知；冻结快照；订阅/取消；`resetTreeOptions`；storage 全部 try/catch；测试注入 `setTreeOptionsStorageForTests`/`reloadTreeOptionsForTests`）+ `TreeOptionsMenu.tsx`（过滤行 `.sw-tree__filter` 右侧 settings 按钮：`aria-label`/`title` `mechanical.tree.options`（树选项）、aria-haspopup/expanded；`role=menu` + `menuitemcheckbox` `data-tree-option="scroll-selected"` `aria-checked` + `is-checked`/check 图标 + label `mechanical.tree.option.scroll_selected`（滚动到选中项）；点击切换 store 并关闭；打开时 document 捕获 `pointerdown`/`keydown(Escape)`、ref outside、卸载/关闭清理）+ `mechanical-tree-options.css`（机械作用域）；`MechanicalTree.tsx` 974→980 行：渲染菜单、订阅 store 快照、自动滚动 effect 加 gate `if (!treeOptions.scrollSelectedIntoView) return;`、依赖 `[selectedKey, treeOptions.scrollSelectedIntoView]`（false→true 且已选中会立即滚一次；true→false 无动作）；i18n 2 新键；测试 `tree-options.test.ts`（12：store 契约/注入 storage/容错/写序/冻结/订阅、组件源码断言、MechanicalTree 接线与 gate、i18n）。 |
| `4349865f0` | **型材行内重命名入口**（lane `weldrowrename`，仅前端）：`WeldmentPanel.tsx`（464 行）行按钮顺序 选择→重命名→删除（`.weldment-panel__profile-rename` + `.assembly-mates__apply-button`；aria `rename_row + 名称`）；`beginRenameRow(name)`：`setRenameFrom(name)`、`setRenameTo('')`、`setError('')`、`setPendingDelete(null)`、`renameToRef.current?.focus()`；`renameTo` 输入绑 `ref={renameToRef}`；不预填 deleteName、不派发命令、不调 selectProfile；i18n `weldment.panel.profile.rename_row`（重命名/Rename）成对 + `profile.hint`/`select_hint` 提到行内“选择/重命名/删除”；测试 `mechanical-weldment-panel.test.ts`（767 行）同步 + 新断言（按钮顺序/类/aria、beginRenameRow 体与禁区、ref 唯一落 renameTo 输入、`setPendingDelete(null)` 计数 4、invoke 1、i18n）。 |
| `d4c971628` | 主控修复：`tree-options.test.ts` 订阅通知计数：第三次真实变化（unrelated key 后 `set false`）也会通知，移除订阅后应为 3 而非 2 → 期望改 `calls=3`；`constraint_roundtrip_pierce.rs` 的 undo 断言：幂等重复 PIERCE 是独立事务 → 改两次 Undo 才回到首次 PIERCE 之前几何；`cargo fmt --all`（ellipse_dimension/smart_dim_ellipse/constraint 等格式）。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r113-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r113-pierceconstraint.md`、
`docs/validation-mechanical-ui-r113-ellipsedim.md`、
`docs/validation-mechanical-ui-r113-treeoptions.md`、
`docs/validation-mechanical-ui-r113-weldrowrename.md`。

## 2. 本轮用户可见变化

- 草图关系新增“穿透”（`GEOMCONSTRAINT PIERCE`）：点落在直线/圆/圆弧上；可透过 `DELCONSTRAINT`
  解除；`.ymodel` 抬到 minor 89。
- 图纸中智能尺寸选中可见模型完整椭圆 → 长轴直径 `Ø…` 文本与引线。
- FeatureManager 树顶部新增“树选项”菜单，可开关“滚动到选中项”（默认开，持久化在偏好存储）。
- 焊件面板型材行新增“重命名”按钮：预填当前名称、清空“新名称”并聚焦输入框，便于直接改名。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-constraint -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-connector-acadrust --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4826 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1496 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 401 passed
cargo test -p cad-constraint --lib --locked                       PASS 32 passed
cargo test -p cad-domain constraint --locked                      PASS 16 passed
cargo test -p cad-app --lib smart_dim --locked                    PASS 31 passed
cargo test -p cad-app --lib smart_dim_ellipse --locked            PASS 7 passed
cargo test -p cad-app --test constraint_roundtrip --locked       PASS 47 passed
cargo test -p cad-app --lib constraint_import --locked            PASS 5 passed
cargo test -p cad-store-zip --test pierce_constraint_minor --locked PASS 8 passed
cargo test -p cad-store-zip --test fix_constraint_minor --locked PASS 7 passed
cargo test -p cad-store-zip --test tangent_constraint_minor --locked PASS 5 passed
cargo test -p cad-store-zip --test constraint_more_minor --locked PASS 8 passed
cargo test -p cad-connector-acadrust constraints --locked        PASS 5 passed
cargo test -p cad-ui-core constraint_arguments --locked          PASS 13 passed
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6462 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10968 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7198 files, limit 1000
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
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r113-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r113-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r113-tree-options.png/.log`（probe `probe-r113-treeoptions.js`，`/tmp/sw26-r94-a.ymodel`） | 点 `.sw-tree__options-button` → 读菜单项 → 点“滚动到选中项” → 读 `localStorage` → 重开菜单读 `aria-checked` | `button=true`、`buttonLabel="树选项"`、`menu=true`、`itemLabel="滚动到选中项"`、`checkedBefore="true"`、`menuClosed=true`；`stored="{\"version\":1,\"scrollSelectedIntoView\":false}"`；`checkedReopened="false"`（点击后旧 DOM 节点已卸载，`checkedAfter` 为陈旧节点值，以重开后的 aria-checked 与存储为准）。 |
| `r113-weld-row-rename.png/.log`（probe `probe-r113-weldrowrename.js`，`/tmp/sw26-r94-a.ymodel`） | `WELDPROFILE ADD P1 RECT 40 60` → 焊件面板 → 读行按钮 → 点“重命名 P1” → 读“当前名称/新名称”输入与焦点 | `rowButtons=["选择","重命名 P1","删除 P1"]`、`renameButton=true`、`values={renameFrom:"P1",renameTo:""}`、`focused="INPUT"`（焦点落在“新名称”输入；`errors=[]`）。 |

未能验证：
- `GEOMCONSTRAINT PIERCE` 的真实 GUI 选择/求解与渲染（Rust：`cad-constraint` 32、roundtrip 47
  含 pierce 7、connector 5、DXF/DWG 往返夹具；未做 UI 选择探针）；`ribbon.ts` Sketch 页签仍保留
  `mechanical.pierce` pending 行（Parametric 面板已真实按钮；pending 行待后续替换并同步测试）。
- `DRAWSMARTDIM` ELLIPSE 的纸面像素（Rust `smart_dim_ellipse` 7 + `smart_dim` 31；未做 GUI 选中
  探针）。
- 树选项菜单在真实托盘 `overflow:hidden` 下的裁切情况（未目视截图；lane 风险 1 已声明）。
- 型材行重命名按钮后的真实键鼠录入与新名称提交（探针验证预填/清空/焦点；提交由既有表单测试覆盖）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Decals；Lights 仅两真实光源；装配 MATE TANGENT 仍只圆柱面（圆锥相切
   未做）；同心不支持球面；镜像零部件无派生零件/镜像实例标记。
2. 草图：圆角/倒角仅两条 LINE 角点；构造线不能作 LOFT 轴；`DRAWSMARTDIM` 不支持 SPLINE/小轴
   直径/旋转视图；TANGENT side 不持久化；FIX 以当前几何为准；MIDPOINT/SYMMETRIC 仅点-线/
   两点-线形式；PIERCE 的 ARC 用支撑圆（不裁剪弧范围）；`ribbon.ts` Sketch 页签 PIERCE 仍
   pending 行。
3. 孔：`HOLE FACE` 仅平面面，形心为边界取样平均、不校验孔在体内；无线程/标准孔规格；
   `HOLE POINT` 忽略点 z。
4. 图纸：设计表无 Design Table 文件；`DRAWTITLE` 依赖底边图框；`LAYOUTMERGE` 不参与页码维护；
   配置表编辑不进撤销；EXTRUDECUT 无 UI 参数栏；Design Table、Markup/Layout 页签未实现；
   树选项菜单仅“滚动到选中项”一个真实选项。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（`GEOMCONSTRAINT` 加
PIERCE 值；`DRAWSMARTDIM`/树选项/型材行为既有命令/面板扩展）。`.ymodel` minor **89**：
minor<89 读取器遇到含 `pierce` 约束行的文档按 `unsupported_minor` 拒绝。`plugins/ai-agent`
子模块所有权镜像无需再改；此前本地提交 `7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`
仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
