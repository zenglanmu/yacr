# Round 58：标注文字格式、SPLINEDIT、嵌套 AcExpr、关联式标注、INTERFERE/SLICE、图层状态、HATCH 部分 STRETCH、剪贴板/最近文件（2027-01-01）

> 主控合并 8 条 worktree lane、解 123/124/125 档冲突、修复、统一构建/测试并推送。全部能力结论为**合成/契约级**，非 AutoCAD/ODA/vendor 验收。

## 8 条并行 lane

| lane | 提交 | 交付 |
|---|---|---|
| dim-text-format | `9a1222a7e` | `DimensionTextFormat` + `format.style.text_format`（**minor 123**）：DIMTOL/DIMLIM/DIMTP/DIMTM/DIMTDEC/DIMTFAC/DIMTZIN、DIMPOST、DIMALT/DIMALTF/DIMALTD/DIMALTRND/DIMALTU/DIMALTZ/DIMAPOST/DIMALTTD/DIMALTTZ、DIMAUNIT/DIMADEC/DIMAZIN、DIMRND、DIMZIN、DIMLFAC、DIMDSEP；DIMTOL/DIMLIM 互斥；默认文本不变（角度默认由 DIMADEC=0 控制）；`docs/validation-dim-text-format-r58.md` |
| splinedit | `4d0f1cb40` | SPLINEDIT typed 子集：MOVE/ADD（Boehm 精确节点插入，可选放置）/DELETE/CLOSE/OPEN/REVERSE/WEIGHT；ELEVATE/FIT 具名拒绝；仅模型空间单个 SPLINE；一条事务/一步撤销；`ARGUMENT_COMMANDS` 432→433（`-WBLOCK` 与 `DIMARC` 间）、完整 key 快照 3 处、Rust 黄金列表、`extended_refusals4` 10→9；前端 `CASE_PRESERVING_ARGUMENTS` + SPLINEDIT，i18n hint 更新（11535 不变） |
| fields-nested | `a2bd77f63` | `FieldSpan.children: Vec<FieldChild>`（嵌套子字段）+ `tables/fields.json` 可选 `children`（**minor 125**，仅非空写；深度≤16、条目≤64）；导入按 FIELD `child_fields` 递归建模（不再 malformed/static）；`evaluate_field_child_tree` 递归求值（深度≤8 刷新缓存）；`%<\_FldIdx N>%` 优先嵌套子字段；跨表 `table(...).evaluate` 仍具名 NotEvaluated；导出不写嵌套 children |
| assoc-dims | `bbe40d3fe` | `DimensionAssociativity {source, anchor}`（`cad:Dimension.assoc`，**minor 124**）：DIMRADIUS/DIMDIAMETER 拾取、DIMARC 选中 ARC、DIMJOGGED 选中 CIRCLE/ARC 自动关联；源 MOVE/STRETCH/GRIP/约束/参数更新同一事务/ChangeSet/revision 重建定义与显示（保留样式/图层/文字覆盖）；undo/redo；源 ERASE/失效→清 assoc+旧几何+`dim.association_lost`；`DIMREASSOCIATE` 真写（Work-only）；`DIMREASSOC` 保留 assoc；导出 `export.dimension.association_dropped`；`DIMASSOC` sysvar/`DIMREGEN`/`DIMDISASSOCIATE` 未做 |
| solid-interfere-slice | `9ddcf1633` | `INTERFERE` 裸命令+当前选择 2–8 对象报告（复用 INTERFERENCECHECK AABB/精确布尔/质量属性/4 对预算），`interfereCreate` 工具参数（Flag 默认 false）时建交集实体；`SLICE` 交互捕获（选 1 精确闭合实体→3 点平面）两侧半空间大盒精确 Intersect → 两半替换源（layer/space/显示属性沿用）、undo/redo；`slice.*`/`interference.*` 拒绝；真实 solidcore 契约 `cad-cli-tools/tests/solid_interfere_slice.rs` 4 项；`RefusalId::ALL` 303→302、`ExtendedCommandId::ALL` +1（Interfere）、`DrawToolKind::ALL` 80→81（Slice）、`ToolParameter::COUNT` 71→72（InterfereCreate）；前端 catalog/测试/`draw.kind.interfere` 标签 zh「干涉」/en「Interfere」；无 ARGUMENT_COMMANDS 新增 |
| layerstate-io | `0962b195a` | `ACAD_LAYERSTATES` 字典 ↔ `DocumentLayerStates` 导入/导出（名称/描述/mask/隐藏/当前层/层行属性/透明度转 opacity/xref_dependent）；不可表达整条跳过或具名诊断；空库不写默认输出不变；app `publish_imported` 装 baseline、host 导出用 session live layer_states（`with_layer_states`）；无 minor |
| stretch-hatch | `914fd524e` | STRETCH 交叉窗口部分拉伸 HATCH：边界环窗内顶点移动（bulge/flags 保留）、整圆环圆心在窗内整体平移、解析全 LINE `source_edges` 同步变换；弧/椭圆/样条 `drawing.stretch.hatch_unsupported`、重建失败 `hatch_rebuild_failed`、无顶点 `hatch_no_vertex`、整圆圆心在外 `hatch_circle_center_outside`；关联 HATCH 只随源重建（不双重位移，源未变化 `hatch_associated`）；完全包围仍整体移动；STRETCH 分类改用派生显示子几何 |
| ui-clipboard-recent | `02f8ddac6` | `CadStatus.clipboard: Option<{length: u64}>`（live 会话恒输出，空 0；无会话省略）；前端 `CadClipboard`/严格解析/`clipboardHasContentOf` → `use-context-menu`/`cadContextMenuState` 空剪贴板禁用三粘贴（`draw.error.clipboard_empty`）；开始页最近文件主标签文件名+次行目录（完整路径 title/搜索保留）；无新 i18n 键 |

## 主控修复（合并/编译/测试阶段）

- 合并 **minor 123→124→125** 链（117..125 全部在 `format_minor_plain.rs` 断言链与 `document_minor` 顺序 125→124→123→122→…；`minor.rs` tier 表/顶层链/reexport；
  `max_entry_bytes_gate.rs` 三道 gate；`tests/*_minor.rs` 统一 125；archive 捆绑断言 125 + 描述；`dimension_text_format_minor`/`dimension_assoc_minor` 全局断言 →125）。
- 合并冲突：`cad-db/snapshot/mod.rs`、`cad-domain/lib.rs`、`payload/tests/mod.rs`、`read.rs`、`payload/dimension.rs`（同时保留 assoc 与 text_format）。
- `page_setup_library` 前轮遗留：`layer_states` 测试 DWG reader 调用补 `.read()`；`layerstate-io` `read_layer_states` OK。
- `assoc-dims`：`dimension_assoc.rs` 中 `anchor.validate_for_kind` → `assoc.validate_for_kind`（方法在 `DimensionAssociativity` 上）。
- `dim-text-format`：`tests_dim_text_format` 模块在 `lib.rs` 补 `#[cfg(test)]`（依赖 `#[cfg(test)]` fixtures）。
- `solid-interfere-slice`：`interference_slice.rs` 为 include! 片段，删重复 `use`（保留 `drawing_patch_deleted`/`PrimitiveSpec` 两项）；
  `preview_overlay.rs` 补 `DrawToolKind::Slice` 预览臂；`hatch_pick` 测试末位 key 断言改为 Slice；`interfere_slice` 测试 `solid_count` 按 `Body3d Solid` 语义计数（共享夹具 type_key 为 `AcDbEntity`）。
- `dim-text-format` 测试：`dimtfac` 下限按 DIMTM=0.02 改 `9.9800`（测试原写 9.95 用错 DIMTP）。
- `fields-nested` 测试：深嵌套期望 `251` → `241`（metadata Title/Author 实际 21/3，(21+3)*10+1）。
- `ui-core`：`extended_vocabulary` expected_work 补 `SplineEdit`；`splinedit-argument` 前端大小写保留补 `CASE_PRESERVING_ARGUMENTS.SPLINEDIT`；
  batch10 `draw.kind.slice.hint` zh 去「按名拒绝」措辞（en 同步），`draw.kind.interfere` 标签改 zh「干涉」/en「Interfere」→ 更新 `LABEL_DIGEST`。
- `cad-cli-tools`：真实 SLICE 拒绝测试的 `can_undo` 断言改为记录前后值一致（set-up 本身留下 undo）。
- 环境：磁盘清理 `target/debug/incremental`；避免并发跑重型 cargo/npm。

## 实际执行（Linux）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-domain` | **457 passed** + 集成 2/9/14/3/3/9/3 |
| `cargo test -p cad-connector-acadrust` | **882 passed / 1 ignored**；集成 1+1+1+3（2 ignored） |
| `cargo test -p cad-db` | **723 passed** + 集成 13 + 5 |
| `cargo test -p cad-store-zip` | **49 passed** + 全部集成套件 passed（archive 18、`dimension_text_format_minor` 4、`dimension_assoc_minor` 4、`fields_minor` 等） |
| `cargo test -p cad-ui-core -- --test-threads=1` | **1915 passed / 1 ignored** + 1 + 6 |
| `cargo test -p cad-app -- --test-threads=1` | **6488 passed / 3 ignored** + 全部集成套件 passed |
| `cargo test -p cad-cli-tools --test solid_interfere_slice` | **4 passed**（真实 solidcore 体积/切分/undo） |
| `cargo test -p cad-platform` / `cad-host` / `cad-representation` / `cad-proxy` | **101+1 / 750 / 435 / 26+6** passed |
| `cargo check --workspace --all-targets --locked --offline` | 通过 |
| `(cd apps/desktop-ui && npm test)` | **8221 passed / 0 failed**（含 `tsc --noEmit` + 插件 tsconfig） |
| clippy（connector `--all-targets`；domain/db/store-zip/app/ui-core/platform/representation `--lib`） | 通过（见修复） |
| `cargo fmt --all -- --check` | 通过 |
| 静态门禁：file-size / i18n（11535）/ command-docs（0）/ file-naming / architecture（42）/ fixture-manifest（51） | 通过 |

## 边界 / NOT RUN

- **NOT RUN**：全量 `cargo test --workspace`（未触及 crate 沿用上轮）、wasm 目标（本轮未改 app-web）、Android/iOS/Windows/macOS、真实 vendor 样本、AutoCAD/ODA 对照、真实 GPU 性能、真实宿主截图（本轮无 UI 截图）。
- **标注文字格式**：DIMTOLJ/DIMFRAC 仍 stored-only；DIMLUNIT/DIMALTU 非十进制降级 Partial；角度公差/极限不合成；偏差/极限/换算为纯文本多行近似（非右对齐堆叠分数/无 DIMTOLJ 垂直对正）；用户文字覆盖时公差/极限/换算不附加；角度默认由 DIMADEC=0 控制。
- **SPLINEDIT**：仅模型空间顶层单个 `AcDbSpline`；CLOSE/OPEN 对最小控制帧不严格互逆；无 fit 点编辑/交互提示/`-SPLINEDIT`；ELEVATE/FIT 仅具名拒绝；`draw.kind.splinedit` 标签/hint 保持；Viewer 先被 Work-only 拒。
- **嵌套 AcExpr**：深度≤16/条目≤64；导出不写嵌套 children（导入→导出→再导入丢 AcExpr 操作数）；跨表 `table(%<\_ObjIdx n>%)` 未支持；`field_eval.rs`/`field_expr.rs`/`row_round.rs` 接近 1000 行。
- **关联式标注**：仅 CIRCLE/ARC XY 平面源、半径>0、非零扫掠；picture-display 维度不可关联；DXF/DWG 不写关联（导出具名 note，重开为非关联）；`DIMASSOC` sysvar 未做；`DIMREGEN`/`DIMDISASSOCIATE` 仍声明性 no-op；`DIMREASSOC` 仅保留 assoc；维度复制带原源 assoc（未重映射 id）；块成员/子元素不关联。
- **INTERFERE/SLICE**：INTERFERE 只以工具参数 `interfereCreate` 控制创建（无 UI 控件；`-INTERFERE` 仍拒）；SLICE 仅三点平面（Faces/Surface/Zaxis/View/XY/YZ/ZX 未实现）；mesh/非闭合/无 modeler/忙按 `interference.candidate` 报告跳过；`draw.slice` 无前端分步提示；前端 `DOCUMENT_SCOPED_COMMANDS`/`SELECTION_REQUIREMENTS` 未加选择门槛（空选择由宿主拒绝）；真实内核任意斜平面/曲面体/多壳体未验证；证据在 `cad-cli-tools` 合成盒体积。
- **图层状态**：颜色簿/颜色名/符号色、ByBlock 线宽、缺失/符号透明度、`.las`、视口编排/逐视口可见性未实现（整条跳过并诊断）；导入 `transparency: None` 严格跳过（报 Partial）；DWG 往返依赖上游 writer orphan 字典 Phase 2 + reader owner 扫描回退（仅自回读）。
- **HATCH 部分 STRETCH**：关联 HATCH 永不独立拉伸（只随源重建）；圆环仅圆心在窗内整体移动；解析 `source_edges` 含弧/椭圆/样条保持原几何并具名诊断；完全包围 STRETCH 既有语义不变；无 GUI 反应器。
- **剪贴板/开始页**：`app-web` 静态 viewer status 未加 clipboard（未发布→粘贴由宿主拒绝）；无真实开始页行高截图；无新 i18n 键。
