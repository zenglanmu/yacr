# Round 54：acadrust 0.7.0 剩余解锁项落地 + 共享界面彩色图标（2026-12-31）

> 主控（lead）合并 8 条 worktree lane、修冲突、统一构建/测试、截图并推送。全部能力结论仍是
> **合成/契约级**，不是 AutoCAD/ODA/vendor 验收；跨平台运行时未验证。

## 8 条并行 lane

| lane | 分支 | 提交 | 结果 |
|---|---|---|---|
| xclip-export | `r54/xclip-export` | `72e83d4a9` + `673f4541a` | XCLIP 反转裁剪 DXF 导出（stored 补集 + roundtrip），导入导出等价；DWG 具名拒绝 |
| data-fidelity | `r54/data-fidelity` | `84930d99a` | 表格流向/行文字角/边框线型（minor 115）+ ATTDEF/ATTRIB `single_line_value`（minor 116） |
| proxy | `r54/proxy` | `f64a1575b` | 代理图形数据源 `proxy_graphics_bytes()` + cad-proxy 类型化记录（XLine/Ray/LwPolyline/Mesh/Shell/状态保留/失败闭合） |
| xref-export | `r54/xref-export` | `6cbb11426` + `63814ca9c` | 原生 xref 导出（定义/依赖表/INSERT）；xref 块不作 MLEADER block content（保持 flatten） |
| tolerance-leader | `r54/tolerance-leader` | `2f2ab1213` + `5ddb66e62` | TOLERANCE/LEADER 按 DIMSTYLE+DSTYLE 解析尺寸；无样式回落 0.18/0.09 + Partial |
| annotative-tier | `r54/annotative-tier` | `b8f8319f3` | 下存注释分解/underlay 类名/R14 HATCH 合成回归 + annotative XDATA 判定 + MText 上下文 rotation |
| dxf-fidelity | `r54/dxf-fidelity` | `17d80c8bc` | 约束节点 id、损坏 HANDLES 错误分类、POINT/LIGHT/宽折线/DXF 保真回归 |
| ui-icons | `r54/ui-icons` | `b9ee3b829` | 共享 chrome 图标 139 个改为显式多色内联 SVG + 契约测试 |

## 主控修复（合并/编译/测试阶段）

- 合并冲突：`tests_acadrust_070.rs`（tolerance + annotative + proxy 三方追加）——保留全部测试并**拆分**为
  `tests_acadrust_070/{proxy_graphics,reader_rewrites,decomposed_partial}.rs` 子模块（主文件 1348 行超限 → 242 行；
  子模块 269/841/200 行），`reader_rewrites` 的共享 helper 声明 `pub(super)` 供 `decomposed_partial` 使用；补 `ObjectType` 导入。
- `export/tests/xref.rs::loaded_xref_database` 补 `builder.finish()`；`cad-domain` `TableRowStyle.rotation` 字段定义补全、
  `merge_anchor_cell.rs` `borders.clone()`；`cad-app` `tablestyle_border.rs` 两处 `&` 借用（`TableBorder` 去 `Copy` 后）；
  `cad-store-zip` `archive_two_writes_of_one_snapshot_are_byte_identical.rs` 的 `FORMAT_MINOR` 断言 `114→116`。
- cad-proxy clippy `is_multiple_of` 6 处；两处 XCLIP 导出陈旧注释；`cargo fmt --all`。

## 实际执行（Linux）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-connector-acadrust --locked --offline` | **768 passed / 1 ignored**；集成 `1+1+1+3` passed（另 2 ignored 夹具生成） |
| `cargo test -p cad-domain --locked --offline` | **408 passed** + 集成 2/9/14/3/3/9/3 passed |
| `cargo test -p cad-db --locked --offline` | **710 passed** + 集成 13 + 5 passed |
| `cargo test -p cad-store-zip --locked --offline` | **49 passed** + 全部集成套件 passed（含 archive 18、`*_minor` 115/116 读门） |
| `cargo test -p cad-ui-core --locked --offline` | **1888 passed / 1 ignored** + 1 + 6 passed |
| `cargo test -p cad-host --locked --offline -- --test-threads=1` | **750 passed**（并发跑时 `text3d` 曾一次失败、单跑/串行通过：测试间并行状态问题，非本轮引入） |
| `cargo test -p cad-app --locked --offline -- --test-threads=1` | **6382 passed / 3 ignored** + 集成 7/9/9/5/6/8/8/5/6/7/8/7/7/6/7/10/6/7/7/5/25/8/6/6/7/6/7/7/8 passed |
| `cargo test -p cad-representation --locked --offline` | **427 passed** |
| `cargo test -p cad-proxy --locked --offline` | **26 passed** + 集成 6 passed |
| `cargo check --workspace --all-targets --locked --offline` | 通过（无 error） |
| `(cd apps/desktop-ui && npm test)` | **8183 passed / 0 failed**（含 `tsc --noEmit` + 插件 tsconfig） |
| `(cd plugins/tch && npm test)` | **762 passed / 0 failed**（天正插件回归，按用户要求用于代理图元解码升级验收） |
| `cargo clippy -p cad-connector-acadrust -p cad-proxy --all-targets --locked --offline -- -D warnings -A clippy::module-inception` | 通过（修复 2 个 connector lint + 6 个 cad-proxy `is_multiple_of` 后） |
| `cargo clippy -p cad-domain -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-representation --lib --locked --offline -- -D warnings -A clippy::module-inception` | 通过 |
| `cargo fmt --all -- --check` | 通过 |
| `python3 scripts/check-architecture.py` | 42 packages OK |
| `python3 scripts/check-file-size.py` | 9208 files OK（≤1000） |
| `python3 scripts/check-file-naming.py` | OK |
| `python3 scripts/check-i18n.py` | 11526 keys OK |
| `python3 scripts/check-command-docs.py` | 0 mismatches |
| `python3 scripts/check-fixture-manifest.py` | manifest OK, 51 fixtures |
| 截图证据（项目自带 `scripts/capture-full.sh --no-build`，Wayland + Vulkan Quadro P620） | `docs/evidence/ui-r54-2026-12-31/01-colored-icons.png`（1853×1011, 110826 bytes）；probe：`tabCount=11`、`bestTab="常用"`、`bestCounts={svgs:158,colored:158}`、`error=null`、`done:true`；log `cad command rejected` 0 |

## 边界 / NOT RUN

- **clippy 边界**：全量 `--all-targets` clippy 在 `cad-db`/`cad-ui-core`/`cad-app` 的**合并前即存在**的测试 lint 上失败（`cad-db tests/project_info.rs:362` `useless_vec`；
  `cad-ui-core tests_commands/bim_r14_arguments.rs`/`bim_r27_arguments.rs`/`bim_r3_arguments.rs`；`cad-app tests/drawing/bim_r10_family_type_edit.rs`）——这些文件在 `6ca271b2b..HEAD` 中未改动，本轮未修；
  改动文件所在 crate 的 `--lib` 与 connector/proxy 的 `--all-targets` 均 clean。未跑全量 workspace clippy。
- **NOT RUN**：全量 `cargo test --workspace`（未触及 crate 沿用上轮证据）、wasm32 / Android / iOS / Windows / macOS 构建、
  真实 vendor DWG/DXF 样本回归、AutoCAD/ODA 对照、真实 GPU 性能。
- **能力边界**：XCLIP 反转导出仅 DXF（stored 外框由绘制边界包围盒扩张派生；DWG 具名拒绝）；表格边框线型只存/回写不画虚线；
  R2010/R2013 DXF 属性 down-save 再导入会把 `%%C` 合成成字符；R14–R2016 多行属性保真依赖 `single_line_value`；
  xref 导出的未加载/overlay 标志与依赖表、嵌套 xref 不作宿主附着、镜像/倾斜放置报告不摊平；
  代理图形 `Mesh/Shell` 仅显示网格近似、状态记录保留不应用；`GEODATA`/`GEOMAPIMAGE` 仍未接入。
- **界面**：彩色图标为原创内联 SVG（无外部受版权图片/标志）；未做与参考产品截图的逐像素 diff；16px 小图标观感与禁用态对比度未对照；
  禁用/悬停态不再经由 CSS `color` 改变图标内部颜色（与既有 BIM 彩色图标一致）。
- 主控对 2 个 lane 派发了测试修复（xclip `set_inverted_clip` 传入 `SPATIAL_FILTER` 句柄；tolerance 测试宽度期望；xref 与 MLEADER 的交互），
  其余编译/合并问题由主控直接修复。
