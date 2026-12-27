# 机械设计域 UI / 能力复刻第 196 轮验收（2026-12-27）

本轮 1 条 lane（`matlisttexture`，Rust 图纸：`MATLIST` 材料表增加 `TEXTURE` 纹理列；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `c24a324f3`） | **MATLIST TEXTURE 列**（lane `matlisttexture`，6 文件）：`app_drawing_paper_tables.rs`（698 行）：`material_list` 第 4 列 header `TEXTURE`、行值 `material.texture.clone().unwrap_or_default()`；前三列宽 `[55,20,25]`（`MATERIAL_WIDTHS`）、行/顺序/`MAT_LIST_ORDER=920`/事务/undo 不变；`render_table` 直接写整串 `AcDbText` 不裁剪 → 与 REVISIONTABLE detail 列同一自适应规则（`cell_text_width`/`REVISION_COLUMN_PADDING`，不改 `write_table`/`render_table`）：`texture_width = clamp(max(24.0, cell_text_width("TEXTURE"), longest_non_empty_key_width + 2.0), 24.0, 80.0)`；无纹理 24mm → 总宽 124mm（右框线 134.0）；canonical 36 字符键 77.6mm → 总宽 177.6mm（右框线 187.6），键逐字完整显示不截断；无纹理写 1 个空 TEXT 单元格；`MAX_WIDTH=400` 不变；无 schema/minor/命令 ID/i18n/前端/插件/新诊断码；材料模型未改；新 `matlist_texture.rs` 340 行 4 项（无纹理性 Red：header 4 列/行 `["Red","#010203","25%",""]`/8 表线/1 空 TEXT/右框线 134.0/undo_depth=1/一步 undo 清空 920 band；带纹理 Wood（`insert_texture(KEY)`+`MaterialDocument::set_texture`）：行 `["Wood","#070809","50%",KEY]`/空 TEXT=0/右框线 187.6；Wood+Red 两行按序列行序/空 TEXT=1/KEY 文本恰 1；两次 MATLIST 实体数稳定/旧 id 全消失/TEXTURE 表头恰 1/一步 undo 恢复前一表（含新列）/再 undo 清空/undo_depth=2）；旧 `weldcutlist.rs` MATLIST 测试 expected 加 `"TEXTURE"` + 空 TEXT=1；`AGENTS.md` MATLIST 句补列名。 |
| （fix 提交） | 主控修复：`cargo fmt --all`（`material_list` 宽度数组换行）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r196-matlisttexture.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 图纸“材料表”（`MATLIST`）增加“纹理”列：有纹理的材质在 `TEXTURE` 列显示其纹理键（完整、不截断，
  列宽按最长键自适应 24–80 mm），无纹理材质显示空白格；`MATERIAL`/`COLOR`/`TRANSPARENCY` 列与行序
  不变；重跑仍替换旧表、一步撤销移除整表（含新列）；表宽随纹理列自适应（无纹理 124 mm，36 字符键
  177.6 mm，仍在 400 mm 上限内）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                      PASS
cargo test -p cad-app --lib matlist --locked                      PASS 5 passed
cargo test -p cad-app --lib weldcutlist --locked                  PASS 5 passed
cargo test -p cad-app --lib material --locked                     PASS 35 passed
cargo test -p cad-app --lib --locked                              PASS 5230 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1579 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11034 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7419 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 203 → **204**）；`.ymodel` minor 保持 **97**。

边界：纹理列显示的是文档纹理键（canonical `<32hex>.png|jpg`）而非纹理缩略图/名称；列宽是声明估计（ASCII 0.6×3.5mm，非字体实测），更长键上限 80mm 后可能视觉略超列宽（与 REVISIONTABLE 同一边界）；行分组/右框线断言依赖现 render_table 布局（ROW_H=8、PAD=1.2、X=列左+PAD、134.0/187.6 数值），共享布局改动需同步；未新增 `.ymodel` 保存/重开用例（通用 paper LINE/TEXT 持久化 + minor 55 texture 行既有路径）；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
