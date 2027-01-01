# Round 61：VIEWDETAIL/VIEWSECTION、SLICE Object/Surface、F2 命令历史窗口、跨表 AcExpr、ATTEXT、MLEADER 交互多顶点、HPGAPTOL 边界编辑、FILLETEDGE/CHAMFEREDGE 多边（2027-01-01）

> 主控合并 8 条 worktree lane、解 i18n/计数/minor 冲突、修复、统一构建/测试并推送。全部能力结论为**合成/契约级**，非 AutoCAD/ODA/vendor 验收。

## 8 条并行 lane

| lane | 提交 | 交付 |
|---|---|---|
| viewdetail-viewsection | `51beab14f` | `VIEWDETAIL <x> <y> <radius> [SCALE] [HIDDEN]`、`VIEWSECTION <x1> <y1> <x2> <y2> [ANGLE] [SCALE] [HIDDEN]`（父=记录基础/投影视图；父投影平面坐标）；从父记录源按父方向重投影（HIDDEN 走 MAKE2D HLR + DASHED）；详图圆边界+Copies 裁剪/`VIEW_DETAIL_<n>`/`DETAIL <L>`/`VIEW_DETAILMARK_<n>`；剖视旋转+半平面裁剪/`SECTION_<id>`/`CUTMARK_<id+1>`/`SECTION <L>-<L>`；`VIEWUPDATE` 按 kind 重建；记录行 `kind`/`detail`/`section`（**minor 129**+读门）；`ARGUMENT_SELECTORS` +2（DETAILVIEW 后）、`CommandId` 471、`RefusalId` 296；基础/投影行仍 128 档；无 3D 深度剖切/hatch；`VIEWDETAIL` 无 RECT |
| slice-object-surface | `0ba1e2954` | SLICE `Surface`（精确 Body3d 平面 B-rep 面 `brep:face:<shell>/<face>`，BrepPlacement 映射、reversed；`slice.surface_*` 拒绝）与 `Object`（CIRCLE/ARC/ELLIPSE/共面不共线 POLYLINE；LINE/共线/非共面/不支持 `slice.object_*` 拒绝）；`O`/`S` 经 `cad_tool_option`；捕获 1 实体拾取 `DrawIntent::SlicePick` + `slice_plane_pick_frame`/`slice_plane_pick_points` 规范化三点复用 R58；`cad_status.tool.slicePlane` 增 object/surface；前端新键 `tool.prompt.slice.pick_object`/`pick_surface`；旧选项不变；计数不变 |
| command-history-window | `a62eb60af` | **F2 命令历史文本窗口**：`CommandHistoryWindow.tsx`（ChromeSurfaces 挂载、`shell.commandHistoryOpen`）；完整 `historyEntries` 顺序/拒绝句原文/回声、可选择复制、滚动/PageUp/PageDown/Home/End、空态、×/Esc 关闭、焦点归还、`role=dialog`/`aria-modal`、局部 outliner/场景页签 F2 不被抢；**F2 不再切命令行高度**（Ctrl+9 仍切命令行）；新键 `command.history_window.close`/`hint`；`TextScreen` 独立 |
| fields-cross-table | `b1024e863` | 跨表 `table(%<\_ObjIdx n>%).evaluate(<expr>)` / `table(...).A1`；`FieldSpan`/`FieldChild.object_refs`（`{index,entity}`）；导入解析 `referenced_objects`→TABLE 实体（失败 `import.field_object_ref_unsupported`）；`field_table_ref.rs` `FieldTableEngine` 跨表 `(table,row,col)` memo/visiting（普通/公式单元格、越界、环 `circular cell reference`）；`UPDATEFIELD` 各 host/嵌套；持久化可选 `object_refs`（**minor 130**+读门）；导出句柄映射与 `export.field_object_ref_gap/missing/not_written`；TEXT 宿主整数显示六位小数边界 |
| attext | `cb99809f1` | `ATTEXT`/`-EATTEXT`/`EATTEXT <path> [CDF|SDF|DXF] [TEMPLATE <path>]`：预选顶层 INSERT、只读 Viewer-legal、经 `read_named_file`/`write_named_file`；无模板 CDF=ATTOUT 同字节 CSV；带模板 CDF/SDF（官方 `field_name Cwww000|Nwwwddd` 模板；C 单引号/固定宽左对齐、N 小数/右对齐、超宽拒绝）；缺 tag 填充；DXF `attext.dxf_unsupported`；`-ATTEXT` 仍拒绝；`ARGUMENT_SELECTORS` +3（ATTOUT/ATTIN 后）；`RefusalId`/`ExtendedCommandId` 不变；i18n 仅 4 个既有 hint 值 |
| mleader-tool-path | `387d8a314` | 交互 `MLEADER` 开放捕获 `AtLeast(2)`（arrow→折点→最后点 landing；提交文字完成；旧两击=旧 2 顶点逐字一致；多顶点 bends→`created_with_vertices` LINE/SPLINE；捕获撤销/Esc；64 上限/退化拒绝）；`MLEADEREDIT ADDVERTEX/REMOVEVERTEX`（仅内部 bend、端点拒绝、1024 预算、平面 z=0、重建规则同创建；ADD/REMOVE 仍引线语义）；新键 `tool.prompt.mleader.next_or_text`；计数不变 |
| hatch-gap-followup | `fd81479bf` | HPGAPTOL 扩展到 `HATCHEDIT ADDBOUNDARIES/REMOVEBOUNDARIES`（LINE/ARC 源走创建路径拼接）、`HATCHEDIT ASSOCIATE`（同规则重建来源，桥接段不入来源）与 `hatch_rebind`（`DrawingDatabase::hatch_gap_tolerance` 瞬态字段 + `append_hatch_updates(gap_tolerance)`；`Application::execute`/`execute_api Commit` 从 session 同步）；≤ 容差桥接保持关联 `hatch.rebuilt`；> 或 0 降级 `hatch.association_lost`；重建不追加 `hatch.gap_bridged`；无 minor/计数/i18n |
| fillet-chamfer-multi | `eee398840` | `FILLETEDGE`/`CHAMFEREDGE` 循环多边拾取（`repeats_entity_picks`/`AtLeast(1)`、Enter 完成、最多 32 边、`CommandPayload::SolidEdgeSeeds{body,seeds}` 仅 ≥2；单次旧 payload/输出不变）；按顺序演化 B-rep 模拟，任一边失败整命令零写入；成功一次原地替换/一事务/一步撤销；`*.edge_budget`/`duplicate_seed`/`requires_payload`/`pick_missed`；`DrawIntent` seed→seeds；真实 solidcore 两盒边契约（cad-cli-tools 新文件）；无 `DrawToolKind`/`ToolParameter`/`ARGUMENT` 计数 |

## 主控修复（合并/编译/测试阶段）

- **minor 127…130 链**：合并字段跨表（130）到 viewdetail（129）之上：`FORMAT_MINOR=130`、`FORMAT_MINOR_FIELD_OBJECT_REFS=130`、`FORMAT_MINOR_DRAWING_VIEW_DETAIL_SECTION=129`、链断言 128→129→130、`document_minor` 130→129→128…、gate 顺序 field_object_refs→view_detail_section→view_records→…；28 个 `*_minor` 全局断言→130；`drawing_view_records_minor`/`dimension_jog_break_minor` 等 feature stamp 保持；archive 130+描述。
- **合并冲突**：`ARGUMENT_COMMANDS` 计数（viewdetail 438 / attext 439 → 合并 **441**；44 个计数测试与 viewbase-argument/viewdetail-argument 断言统一 441）；3 个完整 key 快照（取 attext + 插 VIEWDETAIL/VIEWSECTION 于 DETAILVIEW 后、VIEWBASE/VIEWPROJ 前）；`draw_tool.rs` undo 文档/arm 同时保留边拾取与 MLEADER；i18n 合并 history(+2)→slice(+2)→mleader(+1)= **11550**（44 计数文件统一）；`minor.rs`/`format_minor_plain.rs`/gate/archive 冲突。
- **编译修复**：`viewdetail.rs`/`viewsection.rs` 测试补 `use crate::app_drawing_viewbase::SourceViewKind`；`model_field.rs` 模式变量遮蔽（`Ok(modeled)`→`modeled_row`）；`field_expr.rs` `Num` 改 `pub(crate)`（field_table_ref 签名引用）；`set-delete.ts` 移除重复导出名 `isViewDetailArgument`/`isViewSectionArgument`。
- **mleader_tool 测试**：`SelectionSet` 导入、`p(...)` 3 参改 `pz(...)`+本地 `pz` helper；`confirm_draw_traced()` 返回 Ok(TracedCommandOutcome) → 解包 `traced.result.expect_err(...)`。
- **hatch_gap_followup** 测试补 `square` 导入。
- **slice 测试/逻辑**：`validate_intent` 对 SLICE Object/Surface 先报 picks 再报 points（旧消息不变）；`slice_surface_*` 断言夹具 solid 数 1→3；`slice_pick_options` 通过。
- **前端**：`metrics.test` 期望 441×1.5→662（lane 把矩形 439→441 未改期望）；attext 4 个 hint 文案去开发措辞；`view3d.test` typedOnly 加 ATTEXT/-EATTEXT/EATTEXT。
- **环境**：`target/debug/incremental` 清理；避免并发 cargo/npm。

## 实际执行（Linux）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-domain` | **471 passed** + 集成 2/9/14/3/3/9/3 |
| `cargo test -p cad-connector-acadrust` | **911 passed / 1 ignored**；集成 1+1+1+3（2 ignored） |
| `cargo test -p cad-db` | **724 passed** + 集成 13 + 5 |
| `cargo test -p cad-store-zip` | **49 passed** + 全部集成套件 passed（含 `drawing_view_detail_section_minor`、`field_object_refs` 相关等） |
| `cargo test -p cad-ui-core -- --test-threads=1` | **1972 passed / 1 ignored** + 1 + 6 |
| `cargo test -p cad-host -- --test-threads=1` | **765 passed** |
| `cargo test -p cad-app -- --test-threads=1` | **6651 passed / 3 ignored** + 全部集成套件 passed |
| `cargo test -p cad-platform` / `cad-representation` / `cad-proxy` | **101+1 / 435 / 26+6** passed |
| `cargo check --workspace --all-targets --locked --offline` | 通过 |
| `(cd apps/desktop-ui && npm test)` | **8269 passed / 0 failed**（含 `tsc --noEmit` + 插件 tsconfig） |
| clippy（connector `--all-targets`；domain/db/store-zip/app/ui-core/platform/representation/history/host `--lib`） | 通过（见修复） |
| `cargo fmt --all -- --check` | 通过 |
| 静态门禁：file-size / i18n（11550）/ command-docs（0）/ file-naming / architecture（42）/ fixture-manifest（51） | 通过 |

## 边界 / NOT RUN

- **NOT RUN**：全量 `cargo test --workspace`（未触及 crate 沿用上轮）、wasm 目标（本轮未改 app-web）、Android/iOS/Windows/macOS、真实 vendor 样本、AutoCAD/ODA 对照、真实 GPU 性能、真实宿主截图（本轮无 UI 截图）。
- **VIEWDETAIL/VIEWSECTION**：父=记录基础/投影视图（无数字父 token）；二维父投影平面内剖切/裁剪，非 3D 深度/剖面线/hatch/PATTERN；`VIEWDETAIL` 仅圆（无 RECT）；`ANGLE` 为视图平面旋转；详图/剖视不可作父；接受 `VIEWPROJ` 视图作父；父标记静态（`VIEWUPDATE` 不重建标记）；与 `DETAILVIEW`/`SECTIONVIEW` 布局互斥；`VIEWUPDATE` 不重建父标记；记录表严格解码。
- **SLICE Object/Surface**：Surface 仅精确平面 B-rep 面（需显示缓存 `face_sources` 面键）；Object 仅 CIRCLE/ARC/ELLIPSE/开闭 POLYLINE；SPLINE/POINT/MESH/INSERT/TEXT/body 等拒绝；块成员拒绝；选项随捕获取消丢弃；Linux/Web 之外 typed tool-input 载体未接；真实内核面平面切分 NOT RUN。
- **F2 历史窗口**：本地窗口独立于宿主 TEXTSCR 文本屏幕；真实窗口/焦点/滚动/屏幕阅读器/移动端键盘未验证；`aria-modal` 使 type-ahead/Concept 快捷键在窗口打开时暂停（预期）；F2 语义改变（不再切命令行高度）。
- **跨表 AcExpr**：仅 `table(%<\_ObjIdx n>%)` 经 `object_refs` 解析；`\_ObjId` 原始句柄/无 resolver 不支持；跨表整数在 TEXT 宿主显示六位小数（未完全复刻上游 Num::Int）；`field_expr.rs` 1000 行满额、`field_eval.rs` 987。
- **ATTEXT**：R61 状态：DXF 提取 `attext.dxf_unsupported`；`-ATTEXT` 仍拒绝；无模板 CDF 为本仓扩展；模板仅属性 tag 字段（无 `BL:`/`C:QUOTE`/`C:DELIM`）；CDF 单引号不转义/ SDF 不截断（拒绝）；不特判 constant；无提取向导；全图提取不支持。**R62/R63 已 supersede**：DXF 有界提取子集、15 个 `BL:` 字段与 `C:QUOTE`/`C:DELIM` 指令已支持（见 `docs/validation-attext-template-r63.md`）；`-ATTEXT` 仍拒绝。
- **MLEADER 交互/顶点编辑**：交互无 `PATHTYPE` 选项（按样式）；顶点编辑坐标为平面 z=0（非 z=0 平面 leader 拒绝）；ADD/REMOVE 仍引线语义；`ADDVERTEX` 不能插到 dogleg_start 之后、`REMOVEVERTEX` 不能删结构端点；创建预算 64 vs 顶点上限 1024。
- **HPGAPTOL 边界编辑**：仅 HATCHEDIT LINE/ARC 源与关联重建；`HATCHEDIT` 内部点式 ASSOCIATE 未桥接；关联重建不追加 `hatch.gap_bridged`；`hatch_gap_tolerance` 瞬态（直接 cad-db 写默认 0；保存重开不保留）。
- **FILLETEDGE/CHAMFEREDGE 多边**：一次 ≤32 边；同一原边不同 seed 不去重（二次通常 `solid.edge_not_found` 整命令拒绝）；真实内核两条边契约（cad-cli-tools 新测试）未在 lane 运行（主控运行见上）；`draw_tool/tests.rs` arity 断言改 `AtLeast(1)`。
