# Round 56：DIMARC/DIMJOGGED、GDT 导入、字段主机（minor 120）、header 变量、GEOMAPIMAGE 收尾、XCLIP DWG、图标状态、HATCH 关联回归（2027-01-01）

> 主控合并 8 条 worktree lane、解 120/121 档冲突、修复、统一构建/测试并推送。全部能力结论仍为**合成/契约级**，
> 不是 AutoCAD/ODA/vendor 验收；跨平台运行时未验证。

## 8 条并行 lane

| lane | 分支 | 提交 | 交付 |
|---|---|---|---|
| acadrust-patch（评估后不保留补丁） | `r56/acadrust-patch` | 未合并（结论采纳） | 评估 vendor patch：读源码+实跑确认上游 0.7.0 DWG 写器经 `write_common_non_entity_data` 回退写出 SPATIAL_FILTER 扩展字典（R54 判断有误）；→ 主控仅保留 connector 侧去掉 DWG 拒绝 + 加 `add_object_reactor(spatial, ACAD_FILTER)`，DWG 反转矩形/多边形 round-trip 测试通过；**未 vendor、未加 `[patch.crates-io]`** |
| gdt-import | `r56/gdt-import` | `05aeb66fd` | GDT 解析/19 码/矢量字形迁入共享 `cad_domain::gdt`；connector TOLERANCE 导入含 `{\Fgdt;…}` 时出边框+分隔线+文本+矢量字形；MULTILEADER TOLERANCE 内容显示经共享 GDT；未知字符保留文本 + Partial |
| fields-table-attr | `r56/fields-table-attr` | `85e492e70` + `7620d6766` | `FieldHostKind`（Entity/AttributeDefinition/TableCell/Attribute）；`host` 键 → **minor 120** + 读门；导入 TABLE cell `_text`/ATTRIB/ATTDEF 字段；`UPDATEFIELD` 扩到 TABLE/INSERT/ATTDEF；TABLECONTENT copy 字段不误记 static |
| dims-unimpl | `r56/dims-unimpl` | `98295d4f8` + `10496b61b` | DIMARC（`DimensionKind::ArcLength`，选中 ARC 或显式参数）与 DIMJOGGED（`LargeRadial`，选中圆/弧 + 中心/折弯点或显式点）；connector DXF/DWG `Dimension::Arc`/`LargeRadial` 往返；**minor 121** + 读门；命令表/parser/前端/`ARGUMENT_COMMANDS` 430→432 |
| geomapimage-clip | `r56/geomapimage-clip` | `58e28e3dc` | 资源逻辑名 `geomapimage-<key>.png`（多图各自嵌入、同内容幂等、snapshot 读回）；`ClipMode::Outside` 图像裁剪（凸环逐边切分、凹环耳切三角相减，UV 正确）；Web 查看器仍 PARTIAL |
| hatch-assoc | `r56/hatch-assoc` | `79a125e7f` + `2bf3da494` | 基线已有 S5 关联重建主体；修复恰好 2 段 stitch 弧环（两弧圆盘）MOVE 后误降级 bug；补 GRIPSTRETCH/STRETCH/CIRCLE/ARC/bulge LWPOLYLINE/redo/自交解除关联/快照重开测试；coverage 文档 HATCH 行更新 |
| header-vars | `r56/header-vars` | `73ad6922a` | `$CECOLOR/$CELTYPE/$CELWEIGHT/$TEXTSTYLE/$TEXTSIZE/$INSBASE/$LIMMIN/$LIMMAX` 往返（复用现有 `file_settings`/`limits_*`/`insertion_base`，无新持久化字段/无 minor）+ 复核 `$LTSCALE/$INSUNITS`；导入/导出诊断与回退；默认文档字节不变 |
| ui-icon-states | `r56/ui-icon-states` | `059bb10c7` | 显式多色共享图标状态规则：禁用 opacity/grayscale、悬停 brightness/saturate、按下 scale、选中/激活/勾选 `--focus` 光环、选中+禁用组合、菜单行防叠加、busy 图层补偿；`color-icon-states.test.ts` 7 项 |

## 主控修复（合并/编译/测试阶段）

- **minor 链 116→117→118→119→120→121**：`cad-domain/ymodel/format_minor.rs`（120 字段主机 + 121 维度 kind，`FORMAT_MINOR=121`）、
  `cad-store-zip/src/minor/format_minor_plain.rs`（120/121 常量、断言链、`document_minor` 顺序 121→120→119→118→117→116）、
  `minor.rs`（tier 表、顶层链断言、re-export）、`max_entry_bytes_gate.rs`（dimension gate 已由 lane 接入）、
  `tests/*_minor.rs` 统一 121、`archive` 捆绑断言 121 + 描述、`georeference_minor` 全局断言 121。
- 编译修复（dims lane 未编译过，错误由主控修）：
  - `cad-domain/src/dimension_synthesis/synthesize.rs` ArcLength/LargeRadial 分支对已按值绑定的 `radius/start_angle/end_angle/has_leader/jog_angle` 去掉多余 `*`；
  - `dimension_tests/arc_jog.rs` 期望按 style（decimals=4）改为 `7.8540` / `R10.0000`（与既有 `126.0000` 约定一致），并对 `&points` 匹配避免 move；
  - `cad-connector-acadrust/src/export/dimension.rs` 同样的 `*` 解引用修正；`dimension/convert/place_dimension_member.rs` 删除不可达 `_` 臂；
  - `cad-store-zip/tests/dimension_arc_jog_minor.rs` 补 `PersistentIdOf` 导入；
  - `cad-connector-acadrust/src/model_field.rs` 删除未用 `field_cells`；
  - `tests_header_variables.rs` DWG 往返用例用 `import_report(&bytes)` 取 `units`；`header_variables.rs` 删除 `<= 255` 恒真比较（Color::Index 为 u8）；
  - `cad-representation/src/provider/image/tests.rs` 局部变量 `pieces` 遮蔽同名 helper → `clockwise_pieces`；`geomapimage.rs` 删除未用 `drawing_with`；
  - `cad-app/src/tests/field_table_attr.rs` `database_with` 补 STYLE 0 与 BLOCK 1 行（ATTDEF/INSERT 引用校验）；
  - `cad-ui-core` `snap_grid` 金标补 `DIMARC`/`DIMJOGGED`（R55 的 WBLOCK 修复之后本轮再次同步）；`extended-wave3/wave9` 前端 BATCH 移除已实现的 `DIMJOGGED`/`DIMARC`；
  - i18n `draw.kind.dimarc.hint`/`dimjogged.hint` 改为用户可见文案（去掉“按名拒绝”等开发措辞），`ui-copy-clean-batch5/7` 精确断言同步；
  - `zoom-window-previous.test.ts` 完整 ARGUMENT_COMMANDS 列表补 `DIMARC`/`DIMJOGGED`；
  - `layers-palette.css` busy 选择器拆成不含 `:has()` 内逗号的 4 条（layers-scope 审计测试按逗号切分），`color-icon-states.test.ts` 同步。
- 环境：磁盘清理 `target/debug/incremental`；避免并发跑重型 cargo test 与 npm test（曾 SIGKILL）。

## 实际执行（Linux）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-connector-acadrust --locked --offline` | **823 passed / 1 ignored**；集成 1+1+1+3 passed（2 ignored 夹具生成） |
| `cargo test -p cad-domain` | **424 passed** + 集成 2/9/14/3/3/9/3 passed |
| `cargo test -p cad-db` | **718 passed** + 集成 13 + 5 passed |
| `cargo test -p cad-store-zip` | **49 passed** + 全部集成套件 passed（含 archive 18、dimension_arc_jog_minor 4、fields_minor、hatch_assoc_rebuild_roundtrip） |
| `cargo test -p cad-ui-core -- --test-threads=1` | **1899 passed / 1 ignored** + 1 + 6 passed |
| `cargo test -p cad-app -- --test-threads=1` | **6422 passed / 3 ignored** + 全部集成套件（7/9/9/5/6/8/8/5/6/7/8/7/7/6/7/10/6/7/7/5/25/8/6/6/7/6/7/7/8/0/111/4/1/3/3/1/7/1/2/9 等）passed |
| `cargo test -p cad-host` | **750 passed** |
| `cargo test -p cad-proxy` | **26 passed** + 集成 6 passed |
| `cargo test -p cad-representation` | **435 passed** |
| `cargo test -p cad-platform` | **96 passed** + 集成 1 passed |
| `cargo check --workspace --all-targets --locked --offline` | 通过（无 error） |
| `(cd apps/desktop-ui && npm test)` | **8203 passed / 0 failed**（含 `tsc --noEmit` + 插件 tsconfig） |
| clippy（见下） | 通过 |
| `cargo fmt --all -- --check` | 通过 |
| 静态门禁 | `check-file-size` / `check-i18n`（11526 keys）/ `check-command-docs` 0 mismatches / `check-file-naming` / `check-architecture` 42 / `check-fixture-manifest` 51 通过 |

## 边界 / NOT RUN

- **NOT RUN**：全量 `cargo test --workspace`（未触及 crate 沿用上轮证据）、wasm32 / Android / iOS / Windows / macOS、真实 vendor 样本（GEODATA/GEOMAPIMAGE/DWG header/动态块/表格字段）、
  AutoCAD/ODA 对照、真实 GPU 性能、真实宿主截图（本轮无 UI 截图；图标状态只有 Node 契约+CSS 审查，未做深浅主题对比度实测/截图）。
- **能力边界**：DIMARC/DIMJOGGED 无交互拾取/实时预览；partial arc 不重画 partial 标记；large-radial 参考 zigzag 未复刻（Partial）。GDT 共享层仅影响
  `TOLERANCE` 命令/导入与 MULTILEADER 内容显示；命令路径未知 GDT 字符仍具名拒绝、导入保留文本 + Partial。Fields 主机行仅 TEXT/MTEXT 导出写回 FIELD 对象
  （ATTDEF/单元格/属性字段以静态文本导出、无 export 诊断），未实现 `refresh_table_formulas`/AcExpr 重算。GEOMAPIMAGE 多图/outside clip 已支持；Web 查看器
  image 纹理仍 PARTIAL（无 wasm 解码/安装）。Header 变量：`$CLAYER/$DIMSTYLE` 未纳入（无持久化字段），`$DIMSCALE/$DIMTXT/$MEASUREMENT/$PLIMMIN/MAX/$EXTMIN/MAX`
  未建模；导入非默认 file_settings 会按既有 cad-host 规则抑制 app 级 GRID/ORTHO/SNAPUNIT 偏好种子（既有行为）。HATCH 关联：无 GUI 反应器/实时联动、`HPGAPTOL` 仍 pending；
  完全包围的 STRETCH 走整体移动，不单独钉测试。图标状态：BIM 域既有禁用规则 specificity 更高保留；键盘 `.is-active` 也命中选中光环（有意）；未截图验收。
- **acadrust 补丁**：评估后**未保留补丁**；`docs/acadrust-patches.md` 仍为“没有补丁”，`Cargo.toml` 无 `[patch.crates-io]`；上游 0.7.0 未修改。
