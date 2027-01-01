# Round 62：BEDIT/BCLOSE、PUBLISH 预算、FLATSHOT、ATTEXT DXF/BL 字段、图层状态投影、DIMBREAK 关联源、CONVTOMESH、3DALIGN（2027-01-01）

> 主控合并 8 条 worktree lane、解计数/i18n/minor 冲突、修复、统一构建/测试并推送。全部能力结论为**合成/契约级**，非 AutoCAD/ODA/vendor 验收。

## 8 条并行 lane

| lane | 提交 | 交付 |
|---|---|---|
| bedit-bclose | `d782465c5` | `BEDIT <块名>`/`-BEDIT <块名>`（Work-only）：按名（精确优先→ci 唯一；`bedit.ambiguous_block` 等）打开块定义会话，克隆全部成员（含动态可见性隐藏成员）到模型空间（一事务/一步撤销；空块不建事务）；`SessionState.block_edit` 记录定义+metadata 快照/副本映射/水位。`BCLOSE SAVE\|DISCARD`：SAVE 写回成员几何/图层/槽位置换 draw_order/渲染属性、删副本成员并从动态可见性剪除、并入新实体、替换块行（保留 name/base/动态参数）、`BlockPatch` 进历史、`ChangeSet` 成员 Update/Delete 驱动 INSERT 重绘、清会话/选择；DISCARD 删副本不改定义、期间新画实体留模型空间；守卫 `already_editing`/`refedit_active`/`xref_block_unsupported`/`self_reference`/`block_changed`/`save_blocked`/`block_missing`/`order_exhausted`；`BSAVE`/`BSAVEAS` 仍拒绝；undo/redo reconcile；`ARGUMENT_COMMANDS` 441→444、Rust 325→326、`CommandId` 472→475；3 个 key 快照 + Rust 黄金；i18n 仅 3 hint 值；无 minor |
| publish | `2de874450` | 发现 `PUBLISH PDF`/`DSD`/Publish Sheets 对话框已在既有 main（`c617cb1e3` 等）；本轮收尾：裸宿主 `PUBLISH` 改只读报告 `publish.needs_payload`；共享 `MAX_PDF_LAYOUT_PAGES = 64`（EXPORTPDF/PUBLISH 共用，`publish.page_budget` 写前拒绝，有界同步无 worker/进度）；`PUBLISH PDF` 无文档→`publish.no_document`；DSD 仅当前文档子集（外部 DWG `publish.dsd.foreign_dwg`）；`-PUBLISH`/`AUTOPUBLISH`/DWF/BP3/多文档等拒绝；`extended_refusals6` 24→23；无计数变化；i18n 仅 2 hint 值 |
| flatshot | `8f32feeed` | 裸 `FLATSHOT`（Work-only，按选择）：顶层模型 `Body3d`（任意 BodyKind）/`Mesh`；方向取 `command.viewport` 相机 `view_basis`（缺失/退化 `flatshot.view_unavailable`）；HLR 复用 `app_drawing_view_hlr::hidden_lines_with_axes`（同预算，`drawing.view_hlr_budget`/`drawing.view_empty`）；输出块 `FLATSHOT`（重名 `_2..10000`，`flatshot.name_exhausted`）+ INSERT（活动图层、包围盒中心），成员 `z=0` LINE（隐藏 `FLATSHOT_HIDDEN` 用/建 DASHED，可见 `FLATSHOT_VISIBLE`）；一事务/一步撤销、源不改、`flatshot.created` 并选中 INSERT；仅 LINE 段（不保留精确弧/圆）；无 REPLACE/EXPORT；`CommandId` 471→472、`RefusalId` 296→295（与 convtomesh 合并为 294）；前端 catalog 移行；i18n 仅 hint 值 |
| attext-dxf | `d42dbefda` | `ATTEXT/-EATTEXT/EATTEXT <path> [CDF\|SDF\|DXF] [TEMPLATE <path>]` 的 DXF 真实：本仓有界 ASCII DXF 提取子集（AC1015 HEADER+ENTITIES：`INSERT`(组5=source_handle 或十进制 id、8 层、66=1、2 块名、10/20/30、41/42/43、50)→`ATTRIB`(1 值、2 tag、70=0)→`SEQEND`→`EOF`；非 `.dxx` 裸流字节兼容）；无模板输出全部已存属性；带模板按模板顺序选/排序并缺 tag 填充；15 个官方 `BL:` 字段全部支持（NAME/HANDLE/LAYER/LEVEL/X/Y/Z/NUMBER/ORIENT/XSCALE/YSCALE/ZSCALE/XEXTRUDE/YEXTRUDE/ZEXTRUDE）与 tag 混排、按模板顺序；`C:QUOTE`/`C:DELIM` 拒绝；`-ATTEXT` 仍拒绝；无计数/i18n 键变化（2 hint 值） |
| layer-state-ui | `b2ac09644` | 既有 Layer States Manager 扩展：`cad_status.layerStates: { states: [{name,description,layerCount,restoreMask?}], capacity: 32 }`（live 恒输出，无会话省略，无 current）；前端严格解析；对话框每行「层数+恢复掩码」摘要（状态块优先，回退 `cad_layer_states` 行）+ 32 上限提示；既有 New/Update/Edit/Rename/Delete/Import/Export/Restore 经既有 `LAYERSTATE`/`LAYERSTATESAVE` 漏斗不变；无新 wire 命令；i18n +3 键（`layers.states.row_layer_count`/`row_restore_mask`/`limit_reached`） |
| dimbreak-sources | `e7205f7e9` | `DimensionBreak.sources: [{entity, kind: line\|polyline\|circle\|arc}]`（空=静态；≤16、升序；`new` 仍静态）；交叉求算下沉 `cad-domain::dimension::dimension_break_geometry`（`break_gaps_for_crossings`/`merge_breaks`/`rebuild_dimension_breaks`）；DIMBREAK 记录贡献源；`append_dimension_updates` 后 `append_break_updates`：源变化/插入/删除或维度同批改写时按批次后重算（静态保留、覆盖同目标重叠静态、源 ERASE/不相交/不支持→移除断口、锁/冻结跳过）；诊断 `dimbreak.rebuilt`/`source_lost`/`source_no_intersection`/`source_unsupported`；同事务/一步撤销；payload 行稀疏 `sources`（旧行静态；**minor 131**+读门；静态仍 127 档）；DXF/DWG 不写 sources；`merge_breaks` 对已覆盖于现有多源合并断口的重复交叉保持幂等；STRETCH 维度自身仍按 R60 清装饰 |
| convtomesh | `14d469095` | `CONVTOMESH` 从 `RefusalId::Convtomesh` 转真实 `ExtendedCommandId::ConvertToMesh`（Work-only、无参数）：顶层模型 `Body3d`→取网格（`display.mesh` 结构校验通过则原样复制；否则 `BodyExact::Exact` 经共享 `tessellate_exchange_with` 仅 Success 完整面集；否则 `convtomesh.no_tessellation`）→ 新 `AcDbSubDMesh` 替换源（新 id；layer/space/draw_order/EntityDisplayState 保留；顶点/三角/法线/colors/uvs/texture/pbr 复制；**`face_sources` 清空**）；永不写精确 B-Rep；Mesh 源跳过 `convtomesh.already_mesh`（纯 Mesh 空操作成功）；一事务/一步撤销、整命令预校验；预算 200k 三角/600k 顶点 `convtomesh.budget`；拒绝 `selection_empty/foreign_document/not_addressable/missing/not_model_space/not_body/wire_body/invalid_mesh/no_tessellation/budget`；诊断 `convtomesh.applied`；真实 solidcore 盒体契约（cad-cli-tools，24 顶点/12 三角）；前端 catalog/gating/view3d 同步 |
| align3d | `2f8c8792b` | `3DALIGN` 真实 6 点捕获（新 `DrawToolKind::Align3D` 追加末尾，`DrawToolKind::ALL` 81→82，key `align3d`，`Exact(6)`，需预选；顺序 source1,dest1,…,source3,dest3；`DrawIntent::Align3D`→`CommandPayload::Points` 三点源+三点目标；不新增 ARGUMENT/ToolParameter）：源/目标右手正交标架、`R=V·Uᵀ`（det>0）、`t=q1−R·p1`、**刚体不缩放**（非全等 `3dalign.non_congruent`，AlignScale 也拒绝）；全 3D“镜像序”三角形按 180° 真旋转接受（不反射）；共享 `transform_selection`/`transform_geometry`，一事务/一步撤销；恒等 `3dalign.unchanged`；拒绝 `points/selection/non_finite/source_degenerate/dest_degenerate/non_congruent/unsupported_geometry/mirrored`；Viewer `PermissionDenied`；块成员/纸面沿用 ALIGN 规则；新键 `tool.draw.align3d`（+1）；Wave 11 REFUSALS 23→22；`RefusalId` 不变 |

## 主控修复（合并/编译/测试阶段）

- **i18n 计数 11554**：layer-state +3（11553）+ align3d +1（11554）；44 个 UI 计数文件 11553→11554（align lane 未同步）。
- **计数**：`ARGUMENT_COMMANDS` 441→**444**（bedit +3，前端 22 个计数文件 + 3 快照 + Rust 黄金列表）；`CommandId` **475**（R62 前 471 + flatshot +1 + bedit +3；`command_normalization` 冲突 472 vs 474 → 475）；`RefusalId::ALL` **294**（296 − FLATSHOT − CONVTOMESH；`extended_refusal_names`/`xclip`/refusal 文档）；`DrawToolKind::ALL` 81→82（align3d；`keys.rs`/`hatch_pick` Slice 变 len-2 等 lane 已同步）；`ExtendedCommandId::ALL` 随 convtomesh/bedit 迁移调整（测试通过）。
- **合并冲突**：`docs/autocad-2026-command-coverage.md`（layer-state 注记 vs publish 注记并存）；`command_normalization.rs`（EXPECTED_COMMAND_COUNT→475）；flatshot/convtomesh 的 refusal 列表/catalog 注释与数组（两边各移除一项：BATCH 179→178、catalog-refusals 行、refusal_names/refusal_table 注释、`RefusalId` 294）；`draw_tool.rs` undo 文档/arm（fillet/mleader 前轮已并）。
- **编译修复**：dimbreak `dimension_decorations.rs` 补 `use crate::EntityId`；`solid_command_convtomesh.rs` 测试 fn 改 `pub(crate)`；align3d fixture `select(..replace(...collect()))` 去掉多余 `collect`；`model_field.rs` 遮蔽（前轮）。
- **测试期望修复**：ui-core `extended_vocabulary` 加 `ThreeDAlign` work-mode；bedit session 测试 `DOOR` 改为期望 `bedit.ambiguous_block`（fixture 是 Door+door，无唯一 ci 匹配）且 revision 用调用前快照比较；bedit save 测试 undo 后 `clones[1]`（SAVE 前已被 ERASE）改为 `is_none()`；R60 dimbreak 多交叉测试改为新合并语义（arc 两缺口 + polyline 中间缺口合并为 1 个 3.5..6.5、两源）；`merge_breaks` 新增 `gap_is_covered_by` 使重复交叉保持 `dimbreak.unchanged` 幂等；前端 `extended-wave17` BATCH 179→178、`ui-copy-clean-batch7` KEYS 170→169、`layer-states-status` 断言改为 actions 模块 labelKey/confirm restore 实际写法。
- **环境**：`target/debug/incremental` 清理；避免并发 cargo/npm。

## 实际执行（Linux）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-domain` | **476 passed** + 集成 2/9/14/3/3/9/3 |
| `cargo test -p cad-connector-acadrust` | **911 passed / 1 ignored**；集成 1+1+1+3（2 ignored） |
| `cargo test -p cad-db` | **724 passed** + 集成 13 + 5 |
| `cargo test -p cad-store-zip` | **49 passed** + 全部集成套件 passed（含 `dimension_break_sources_minor` 等） |
| `cargo test -p cad-ui-core -- --test-threads=1` | **1992 passed / 1 ignored** + 1 + 6 |
| `cargo test -p cad-host -- --test-threads=1` | **767 passed** |
| `cargo test -p cad-app -- --test-threads=1` | **6713 passed / 3 ignored** + 全部集成套件 passed |
| `cargo test -p cad-cli-tools --test solid_command convtomesh` | **1 passed**（真实 solidcore 盒→网格） |
| `cargo test -p cad-platform` / `cad-representation` / `cad-proxy` | **101+1 / 435 / 26+6** passed |
| `cargo check --workspace --all-targets --locked --offline` | 通过 |
| `(cd apps/desktop-ui && npm test)` | **8282 passed / 0 failed**（含 `tsc --noEmit` + 插件 tsconfig） |
| clippy（connector `--all-targets`；domain/db/store-zip/app/ui-core/platform/representation/history/host `--lib`） | 通过（见修复） |
| `cargo fmt --all -- --check` | 通过 |
| 静态门禁：file-size / i18n（11554）/ command-docs（0）/ file-naming / architecture（42）/ fixture-manifest（51） | 通过 |

## 边界 / NOT RUN

- **NOT RUN**：全量 `cargo test --workspace`（未触及 crate 沿用上轮）、wasm 目标（本轮未改 app-web）、Android/iOS/Windows/macOS、真实 vendor 样本、AutoCAD/ODA 对照、真实 GPU 性能、真实宿主截图（本轮无 UI 截图）。
- **BEDIT/BCLOSE**：克隆成员在块坐标、无独立编辑空间/淡显/隔离，SAVE 前实例仍画旧定义；动态块全成员克隆；`block_changed` 精确比较定义+metadata；DISCARD 不删已移出模型空间的副本；`BSAVE`/`BSAVEAS` 仍拒绝；无对话框；`bedit.block_edit_active` 反向守卫影响 REFEDIT；无新持久化（块行/成员已有）。
- **PUBLISH**：仅 PDF 子集；DWF/DWFx/BP3/多文档/后台/日志/绘图仪拒绝；DSD 仅当前文档（外部 DWG 拒绝、`[Target]`/选项不应用、无日志）；≤64 页同步无进度/取消；Publish Selected Layouts 菜单项仍 pending；EXPORTPDF 行文档仍写只读报告（历史）。
- **FLATSHOT**：仅 LINE 段（显示三角化采样，不保留精确 ARC/CIRCLE）；仅模型空间顶层 Body3d/Mesh（混合选择整命令拒绝）；无 REPLACE/EXPORT/对话框；输出块+两层+INSERT；源可见性不参与过滤；HLR 为显示三角化非解析 B-Rep。
- **ATTEXT DXF**：本仓有界 ASCII DXF 子集（非 `.dxx` 裸流字节兼容）；ATTRIB/SEQEND 无组 5/8、flags 恒 0、无块定义/表/对象；不支持 MINSERT、`BL:LEVEL != 1`、逐属性层/句柄；`C:QUOTE`/`C:DELIM` 在 R62 拒绝（**R63 已 supersede**：两条 CDF 指令已支持，见 `docs/validation-attext-template-r63.md`）；`-ATTEXT` 仍拒绝；无向导。
- **图层状态 UI**：无 `current`（store 不跟踪）；摘要优先 cad_status 块；未在浏览器渲染验证。
- **DIMBREAK sources**：静态断口（无 sources，含旧记录）不重算；源变不支持几何时移除其断口（不是保留）；来源类诊断仅当源实体本身被本命令改变/删除；维度自身移动导致不与未变源相交仅 `dimbreak.rebuilt`；维度层 locked/frozen 跳过；源层 off/frozen 仍重建；STRETCH 维度自身清装饰；DXF/DWG 不写 sources。
- **CONVTOMESH**：输出恒网格非精确 B-Rep（`face_sources` 清空、UV/PBR 仅源显示网格已有才复制）；精确三角化仅接受 Success 完整面集；纯 Mesh 空操作成功；`CONVTONURBS`/`CONVTOSOLID` 仍拒绝；同步+显式预算无进度；真实 solidcore 盒体契约（24 顶点/12 三角）已跑。
- **3DALIGN**：仅 3 对点刚体（1/2 对点形式、缩放、反射复制未实现）；GUI 点击为当前绘图平面点（任意 3D 非共面经 payload/API）；无键入坐标形式；块成员/纸面沿用 ALIGN 行为（非拒绝）；`draw.kind.3dalign.hint`/`tool.draw.align3d` 新键；concept instructor/help 表未加映射。
