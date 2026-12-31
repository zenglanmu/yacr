# Round 55：acadrust 0.7.0 剩余项落地（GEODATA / GEOMAPIMAGE / GDT / Fields / CPSNID / 动态块）+ WBLOCK + ViewCube（2026-12-31）

> 主控合并 8 条 worktree lane、解 minor 冲突、统一构建/测试/截图并推送。全部能力结论仍为**合成/契约级**，
> 不是 AutoCAD/ODA/vendor 验收；跨平台运行时未验证。

## 8 条并行 lane

| lane | 分支 | 提交 | 交付 |
|---|---|---|---|
| geodata | `r55/geodata` | `582ab5e84` | `GeoReference` + `tables/georeference.json`（minor **117**）+ connector 导入/导出 DXF/DWG 往返 |
| geomapimage | `r55/geomapimage` | `11c411b8c` | `online_map` RGBA → 自写最小 PNG → `DrawingDatabaseBuilder::insert_resource(Image, <sha256-32>.png, …)`；`Image.file` 指向资源；platform 本地缓存解码内嵌 image；`import.geomapimage_partial` |
| gdt-font | `r55/gdt-font` | `05f8fae96` | TOLERANCE `{\Fgdt;…}`/`\Fgdt;` 19 个符号码 → 内置确定性矢量字形（`tolerance/gdt.rs`，771 行）；未知字符仍 `tolerance.gdt_symbol` |
| fields | `r55/fields` | `a074f630e` | `FieldEvalSource` / `evaluate_field_code_in_document` / `fill_field_template`；`\AcVar AnnotationScale`（视口优先、文档 CANNOSCALE 回退）+ `\AcObjProp ...AnnotationScale`（视口 XRecord→Scale）；`child_fields` 列表顺序；内联 `%<\_FldIdx N>%`；`NotEvaluated` |
| plotstyle | `r55/plotstyle` | `b85cd5fba` | `variables.plot_style`（minor **118**）：`$PSTYLEMODE` + 当前打印样式（ByLayer/ByBlock/字典默认/命名）；导入解析 `current_plotstyle_type/handle` + `ACAD_PLOTSTYLENAME`；导出写 header + PlaceHolder 字典条目；悬空/未知回退 ByLayer + 诊断 |
| dynamic-block | `r55/dynamic-block` | `d7b5b32d8` | `DynamicBlockParameter` 只读投影（`dynamic_block_properties`，radial/diameter/angular 等）；`tables/blocks.json` `dynamic_parameters`（minor **119**）；`cad_status.blocks[].dynamicParameters`（空省略） |
| wblock | `r55/wblock` | `9e98ceb2d` | typed `WBLOCK`/`-WBLOCK <block-name> <path.dxf|dwg>`：临时 DB（闭合块定义+嵌套块+成员/渲染属性/ATTDEF+依赖表行+块基点 `PARTS` INSERT）→ connector 导出 → 宿主 named-file 写；不修改文档/不升修订/不入历史；`ARGUMENT_COMMANDS` 428→430；裸形式保留原拒绝 |
| ui-viewcube | `r55/ui-viewcube` | `ecbb170b1` | 既有 canvas ViewCube 上补齐 12 边/8 角 hover 高亮与可点/键盘按钮（映射到既有 7 个标准视图之一）、右上小菜单按钮（共用 ContextMenu）、主题令牌样式；`viewcube-parts.test.ts` 8 项 |

## 主控修复（合并/编译/测试阶段）

- **minor 三段合并（117/118/119）**：`crates/cad-domain/src/ymodel/format_minor.rs`（保留 117/118/119 文档与 `FORMAT_MINOR = 119`）、
  `crates/cad-store-zip/src/minor/format_minor_plain.rs`（三个常量 + 链式断言 `116→117→118→119` + `document_minor` 顺序 119→118→117→116）、
  `crates/cad-store-zip/src/minor.rs`（tier 表、顶层链断言、re-export）、`read/max_entry_bytes_gate.rs`（三个 gate 调用，dynamic→plotstyle→georef→…）、
  21+ 个 `*_minor.rs` 测试断言统一 `119`、archive 捆绑断言 `119` 与描述、`georeference_minor` / `georeference_minor.rs` 的全局断言。
- 合并冲突：`crates/cad-connector-acadrust/src/tests/mod.rs`（`mod geomapimage;` + `mod georeference;`）。
- 编译修复：
  - `tests/georeference.rs` 用 `cad_domain::DatabaseId`（原 `cad_db::DatabaseId` 不存在）；
  - `crates/cad-ui-core/src/session/status/cad_block.rs` 新增的 `mod tests` 与同文件 `include!` 的 `level_row.rs` 的 `mod tests` 重名 → 改名 `dynamic_parameter_tests`；
  - `cad-ui-core/src/session/tests/tests_commands/wblock.rs` 拒绝用例表元组类型 `[(&str,&str,&str);6]` → `[(&str,&str);6]`；
  - `snap_grid` 金标 `ARGUMENT_SELECTORS` 补 `WBLOCK`/`-WBLOCK`（与 `argument_table.rs` 新顺序一致）。
- clippy：`cad-connector-acadrust/src/georeference.rs` 两处（`let...else`→`?`、`match`→`?`）；fmt。
- **构建环境**：`cad-app` 集成测试 `extrude_cut_rebuild` 链接报 `rust-lld: undefined hidden symbol anon.*`；清理 `target/debug/incremental`
  后重跑通过（增量对象陈旧的构建环境问题，非代码改动）；为磁盘空间两次清理 incremental（另注意不要并发跑重型 cargo test 与 npm test，曾发生进程 SIGKILL）。
- 文档：`docs/compatibility.md`（0.7.0「新 API 未消费」行 + Round 55 节 + TOLERANCE 行）、`docs/autocad-2026-command-coverage.md`（WBLOCK/-WBLOCK 四行 + 缺口表 + TOLERANCE 两行）、
  `docs/command-conformance/catalog.json`（TOLERANCE projectNote，JSON 已校验）、`docs/acadrust-upgrade-round53.md` §6。

## 实际执行（Linux）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-connector-acadrust --locked --offline` | **779 passed / 1 ignored**；集成 1+1+1+3 passed（2 ignored 夹具生成） |
| `cargo test -p cad-domain` | **414 passed** + 集成 2/9/14/3/3/9/3 passed |
| `cargo test -p cad-db` | **716 passed** + 集成 13 + 5 passed |
| `cargo test -p cad-store-zip` | **49 passed** + 全部集成套件 passed（含 archive 18、georeference/current_plot_style/dynamic_block_parameters minor 套件） |
| `cargo test -p cad-ui-core -- --test-threads=1` | **1897 passed / 1 ignored** + 1 + 6 passed |
| `cargo test -p cad-app -- --test-threads=1` | **6396 passed / 3 ignored** + 全部集成套件（含 111、25、10、9、8、7、6、5、4、3、1 各套件） passed |
| `cargo test -p cad-host -- --test-threads=1` | **750 passed** |
| `cargo test -p cad-proxy` | **26 passed** + 集成 6 passed |
| `cargo test -p cad-representation` | **427 passed** |
| `cargo test -p cad-platform` | **96 passed** + 集成 1 passed（含内嵌 image 资源无文件解码） |
| `cargo check --workspace --all-targets --locked --offline` | 通过（无 error） |
| `(cd apps/desktop-ui && npm test)` | **8194 passed / 0 failed**（含 `tsc --noEmit` + 插件 tsconfig；+8 ViewCube、+3 WBLOCK） |
| `cargo clippy -p cad-connector-acadrust --all-targets --locked --offline -- -D warnings -A clippy::module-inception` | 通过 |
| `cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-platform --lib --locked --offline -- -D warnings -A clippy::module-inception` | 通过 |
| `cargo fmt --all -- --check` | 通过 |
| `python3 scripts/check-file-size.py` | 9240 files OK |
| `python3 scripts/check-i18n.py` | 11526 keys OK |
| `python3 scripts/check-command-docs.py` | 0 mismatches |
| `python3 scripts/check-file-naming.py` / `check-architecture.py` (42 packages) / `check-fixture-manifest.py` (51) / `check-tauri-capabilities.py` | 通过 |
| 截图（项目自带 `scripts/capture-full.sh --no-build`，Wayland + Vulkan Quadro P620） | `docs/evidence/ui-r55-2026-12-31/01-viewcube.png`（1920×1011, 132402 bytes）；probe：`cubePresent/canvasPresent/homePresent/menuPresent=true`、`buttonCount=28`（6 面 + 12 边 + 8 角 + home + menu）、`error=null`、`done=true`；主控目视：顶/前/右面标签、罗盘 N/E/S/W、home 与小菜单按钮均显示 |

## 边界 / NOT RUN

- **NOT RUN**：全量 `cargo test --workspace`（未触及 crate 沿用上轮证据）、wasm32 / Android / iOS / Windows / macOS、真实 vendor DWG/DXF/GEODATA/GEOMAPIMAGE
  样本、AutoCAD/ODA 对照、真实 GPU 性能、`plugins/tch` 本轮未改未重跑（R54 已跑 762 passed）。
- **能力边界**：GEODATA 无 EPSG 数据库、R2013+ writer 不写 WKT（导出具名 `export.georeference.wkt_not_written`）；`GEOGRAPHICLOCATION` 命令仍拒绝。
  GEOMAPIMAGE 同导入中多个不同内容图保守不嵌入（固定资源名冲突 → Partial）；`ClipMode::Outside` 多边形裁剪仍走旧 frame 限制；wasm 图片安装未接。
  GDT 仅 `TOLERANCE` 命令路径（DXF 导入 TOLERANCE 与 MULTILEADER TOLERANCE 未接矢量映射）；字形为原创矢量近似，非 `gdt.shx` 笔画。
  Fields 其它 AcVar/AcObjProp/AcDiesel/AcExpr 仍拒绝；cad-app UPDATEFIELD 中视口 `\AcObjProp AnnotationScale` 因 db 无 per-viewport scale 链接恒 `updatefield.not_evaluated`。
  CPSNID 不解析/应用 CTB/STB 颜色/线宽/alpha，无完整 plot 导出/渲染；`import.plot_style_unsupported` 保留给布局/CTB/STB/shade plot。
  动态块参数仅导入期定义默认值只读投影（实例级缓存/动作求值/编辑/几何改变未实现）；前端属性面板未显示参数列表。
  WBLOCK 仅 typed 形式；快照/文档不变；DWG 为实验性有损 writer；独立文件含块基点 INSERT；同步路径无进度通道；材质/纹理未带；裸形式仍拒绝。
  ViewCube 边/角映射仅 7 个既有标准视图（不新增视角枚举/后端命令）；边/角命中手感与 16px 观感未做真实指针验收；无参考截图逐像素 diff。
- **clippy 边界**：`--all-targets` 下 `cad-db`/`cad-ui-core`/`cad-app` 仍有合并前既有的测试 lint（R54 已记录，未改）；本轮新增测试代码在
  connector `--all-targets` 与其余 crate `--lib` 范围内干净（`--tests` 未单独全量跑，受既有 lint 阻挡）。
