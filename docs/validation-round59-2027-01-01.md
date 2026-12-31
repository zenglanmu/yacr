# Round 59：GEOGRAPHICLOCATION、MLEADER 样条引线、嵌套字段导出、DIMASSOC 工具、标注格式补全、导航手势、3D 工具 UI（2027-01-01）

> 主控合并 8 条 worktree lane、解 i18n/计数冲突、修复、统一构建/测试并推送。全部能力结论为**合成/契约级**，非 AutoCAD/ODA/vendor 验收。

## 8 条并行 lane

| lane | 提交 | 交付 |
|---|---|---|
| geo-command | `4fe30f8b3` | `GEOGRAPHICLOCATION` typed：裸/`REPORT` 报告、`SET <crs_name> [EPSG/KIND/UNIT/AXES/NORTH/UP/DESIGN/REFERENCE/SCALE]` 整槽替换、`RESET\|CLEAR`；`apply_georeference` + `GeoReferencePatch` 整槽历史（一撤销步/redo）；Viewer 可读不可写；`geographiclocation.argument\|<field>` 拒绝；`ARGUMENT_COMMANDS` 433→434、`CommandId` 465→466、`RefusalId` 302→301；i18n 仅 hint 值 |
| fields-export-nested | `af0a9ce53` | 嵌套 AcExpr 字段导出真实 FIELD 子字段树（owner/child_fields/evaluator/code/format/evaluation_option/cached display/value_string/FIELDLIST；五宿主 TEXT/MTEXT/ATTDEF/ATTRIB/TABLE）；扁平行无变化；`export.field_nested_depth\|count\|invalid\|container_not_modeled\|operand_missing\|inline_operands\|attach_failed` 具名；`field_referenced_objects_not_modeled` 递归；DXF/DWG 自回读 + 端到端 UPDATEFIELD |
| dimassoc-tools | `4f8f42bab` | `DIMASSOC` sysvar 0/1/2（默认 2；闭集 62→63；根偏好 `dimAssoc`；0/1 创建不关联+命名说明、显式 DIMREASSOCIATE 仍可）；`DIMREGEN` 真实写（全部带 assoc 维度按源重建，一事务/一步撤销，`dim.rebuilt`+`dim.regen`/`dim.association_lost`，无关联/已最新空操作）；`DIMDISASSOCIATE` 真实写（清选中 assoc 保留几何/样式/文字；非关联跳过；具名拒绝）；两者 Work-only；i18n +1（desc.dimassoc） |
| mleader-spline | `afb15792d` | `MLEADER [PATHTYPE LINE\|SPLINE] ...` 创建（显式写逐线覆盖位；默认按样式，旧输出不变）；`MLEADEREDIT PATHTYPE` SPLINE 按顶点建 NURBS（4 顶点三次/2 顶点 degree-1）、LINE 保顶点回折线、INVISIBLE 不绘制；ADD 继承有效路径；MLEADERALIGN 保持 spline；显示/拾取/包围盒/EXPLODE/导出按 path_type 分派；DXF/DWG 往返；`mleaderedit.spline_budget`/`spline_vertices`/`spline_degenerate` 拒绝；无 minor/计数 |
| ui-3d-tools | `c1c44d295` | `SLICE` min 1/`INTERFERE` min 2 选择门槛；`draw.slice` 分步提示（选实体→3 点→ready）；新键 `tool.draw.slice`/`tool.prompt.slice.*`/`status.tool_parameter.interfere_create(.hint)`（8 键）；`interfereCreate` 会话工具参数 spec/owner + 状态栏 Flag 开关（本地已接受写回显）；i18n 11535→11543（与 dimassoc 合计 11544）；44 文件计数 11544；`TOOL_PARAMETER_SPECS` 66→67 |
| dim-text-format-2 | `70b0866b6` | `style.text_format` 稀疏新键 `tolerance_vertical`/`fraction_format`（**minor 126**+读门）：DIMTOLJ（仅 0 改变偏差行归属，1/2 近似）、DIMFRAC（0 `#`/1 `/` 堆叠、2 非堆叠、3/4 Partial）；DIMLUNIT 1..=5/DIMALTU 1..=7；英制零抑制位；角度公差/极限合成；DIMTFAC 缩放分数；默认文本逐字不变；27 个 `*_minor` 断言→126 |
| splinedit-elevate | `eb9fd3e49` | `SPLINEDIT ELEVATE [<new_degree>]` 精确 NURBS 升阶（degree 2..=8；Boehm 分段→段升阶→重组→逆 Boehm；clamped/重数/闭合/权重/全 1 简写/z/首末点保持；≤1024 控制点；`splinedit.degree`/`max_degree`/`point_budget`/`invalid_definition`/`not_clamped` 拒绝零写入）；一事务/一步撤销；`FIT` 仍拒绝；计数不变 |
| nav-gesture-hist | `bb04084ee` | `probe_input` pinch 可选 `phase begin\|update\|end`（未知 → `pinch.unknown_phase`）；带相位 pinch 合并为一段 `VIEWBACK`/`VIEWFORWARD`（首个变化记手势前视图；空/无变化不记；end 不动相机；update 无 begin 自动开段；cancel/blur/pointercancel/lost capture 结束段保留生效视图/历史）；pan/orbit 指针拖动 pointer_up 自括；ctrl+wheel 500ms 合成 pinch 段；wheel/离散 zoom 旧规则；`NavigationStepKind::Pinch`；`Application::zoom_at` +session 参数；前端 input/input-lane 边界 |

## 主控修复（合并/编译/测试阶段）

- i18n 冲突：ui-3d（+8）与 dimassoc（+1）合并后 **11544**；44 个 UI 计数文件统一 11544（`11543→11544`）。
- `dimension_arguments.rs` 重导出名随 dimassoc 改名：`only_the_four_writing_edits_require_work_mode` → `the_writing_dimension_edits_require_work_mode`。
- `cad-host` gesture 测试：cancel 后保留**更新后**生效视图（`effective`），`view_back` 回 `effective`/`start`；误改到前一测试的 `view_back` 断言已恢复。
- 前端源码断言随 `toolStepPromptKey(tool, shell.status?.selection)` 更新：`command-prompt-row`（hook/statusbar/dynamic）、`bim-domain-statusbar-audit`、`dimension-tools`、`dimension-baseline-continue-tools`、`mechanical-tool-property-manager`。
- Geo 合并：`ARGUMENT_COMMANDS` 434、3 个完整 key 快照（SPLINEDIT 后插 GEOGRAPHICLOCATION）、Rust 黄金列表、`CASE_PRESERVING_ARGUMENTS` 增 GEOGRAPHICLOCATION、`xclip` RefusalId 302→301、`extended_refusal_names`、`command_normalization` 465→466、`extended-wave17` BATCH 181→180、`ui-copy-clean-batch7` KEYS 172→171（lane 内已做）——合并后测试验证通过。
- 合并冲突：i18n count 44 文件（resolved 11544）、无其它代码冲突（各 lane minor 仅 dim-text-format-2 占 126；其余无 minor）。
- 环境：`target/debug/incremental` 清理。

## 实际执行（Linux）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-domain` | **463 passed** + 集成 2/9/14/3/3/9/3 |
| `cargo test -p cad-connector-acadrust` | **890 passed / 1 ignored**；集成 1+1+1+3（2 ignored） |
| `cargo test -p cad-db` | **724 passed** + 集成 13 + 5 |
| `cargo test -p cad-store-zip` | **49 passed** + 全部集成套件 passed（含 `dimension_text_format_minor`、`fields_minor` 等） |
| `cargo test -p cad-ui-core -- --test-threads=1` | **1936 passed / 1 ignored** + 1 + 6 |
| `cargo test -p cad-host -- --test-threads=1` | **758 passed**（含 `navigation::gesture_history_boundaries`、`settings_dim_assoc`） |
| `cargo test -p cad-app -- --test-threads=1` | **6529 passed / 3 ignored** + 全部集成套件 passed |
| `cargo test -p cad-platform` / `cad-representation` / `cad-proxy` | **101+1 / 435 / 26+6** passed |
| `cargo check --workspace --all-targets --locked --offline` | 通过 |
| `(cd apps/desktop-ui && npm test)` | **8238 passed / 0 failed**（含 `tsc --noEmit` + 插件 tsconfig） |
| clippy（connector `--all-targets`；domain/db/store-zip/app/ui-core/platform/representation/history `--lib`） | 通过（见修复） |
| `cargo fmt --all -- --check` | 通过 |
| 静态门禁：file-size / i18n（11544）/ command-docs（0）/ file-naming / architecture（42）/ fixture-manifest（51） | 通过 |

## 边界 / NOT RUN

- **NOT RUN**：全量 `cargo test --workspace`（未触及 crate 沿用上轮）、wasm 目标（本轮未改 app-web）、Android/iOS/Windows/macOS、真实 vendor 样本、AutoCAD/ODA 对照、真实 GPU 性能、真实宿主截图（本轮无 UI 截图）。
- **GEOGRAPHICLOCATION**：无投影/重投影/大地测量/EPSG 数据库/在线地图；`datum` 非模型字段（报告 `not separately modelled`）；`definition`/`wkt`/单位代码等非键入选项，SET 清默认（导出仍按结构化字段生成定义，缺结构化字段 → `export.georeference.not_expressible`）；SET 整槽替换。
- **MLEADER 样条**：创建仅 2 顶点时保留 `mleader.spline_two_vertices`（degree-1 直线样条）；>1024 顶点仅命令切换拒绝（导入仍显示）；无关联更新；内容块/其它 MLEADER 未实现项保持边界；`PATHTYPE INVISIBLE` typed 拒绝。
- **嵌套字段导出**：不合成 evaluator 专属辅助 child values；`\_ObjIdx` 仍不建模；扁平行 code 内联 `%<AcVar…>%` 且无 children 保留 R57 行为；DXF/DWG 仅自回读（DWG 实验性）。
- **DIMASSOC/DIMREGEN/DIMDISASSOCIATE**：DIMASSOC 0 的“分解为独立图元”未实现（`dimassoc.unsupported`）；DIMREGEN 不跳过锁/冻结层（按文档全部带 assoc 维度）；无文档为 `drawing_of` 的 `document not open`；无 UI 控件（SETVAR/SYSVDLG/SYSVARMONITOR 可达）。
- **标注文字格式 2**：DIMTOLJ 仅 0 改变行归属（1/2 近似共用两行，无半行锚点）；DIMLIM/对称不受；`\S` 在仓内 MTEXT 布局为平铺预览近似（DXF/DWG 保留堆叠）；DIMLUNIT 6/DIMALTU 8 降级十进制 Partial；DIMFRAC 3/4 非堆叠 Partial；DIMAUNIT 2/3 仍降级；`DIMOVERRIDE` 文法未放宽（拒绝 DIMLUNIT 4/DIMZIN 3 的旧消息过时）；DIMALT 块不应用 DIMTOLJ 行序；`text_format.rs` 999/1000 行。
- **SPLINEDIT ELEVATE**：degree 上限 8、控制点上限 1024；仅裸/显式目标阶数，无交互提示；`FIT` 仍拒绝；Frontend grammar 接受 `ELEVATE [2..=8]`。
- **导航手势**：GTK 原生触控板 `NativePinch` 无 phase 仍走旧无历史规则；wheel 不记历史（ctrl+wheel 走 pinch 500ms 合成）；`dom-canvas` viewer 无视 phase（无视图历史）；cancel 不回滚已生效视图；真实触控板/设备未验证。
- **SLICE/INTERFERE UI**：`interfereCreate` 回显仅本地已接受写（宿主无投影；刷新可能与会话标志短暂不一致）；选择门槛仅最小值（上限由宿主拒绝）；无真实宿主截图/交互验证。
