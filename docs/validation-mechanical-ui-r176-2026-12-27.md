# 机械设计域 UI / 能力复刻第 176 轮验收（2026-12-27）

本轮 1 条 lane（`detailsourcefilter`，Rust 图纸修正：`DETAILVIEW` 模型来源排除图纸复制图层 `VIEW_*`/`SECTION_*`/`DETAIL_*`/`DETAILMARK_*`/`CUTMARK_*`；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `da3ac76e1` | **DETAILVIEW 模型来源排除图纸复制图层**（lane `detailsourcefilter`，6 文件）：`app_drawing_detail_curves.rs`（341 行）新增 `VIEW_COPY_LAYER_PREFIXES = ["VIEW_","SECTION_","DETAIL_","DETAILMARK_","CUTMARK_"]`、`is_view_copy_layer(name)`（大小写不敏感前缀）、`is_model_source_layer(drawing, layer)`（未知图层视为普通层）；`app_drawing_detail.rs`（991 行）`detail_view` 源扫描 `entity.space == SpaceId::Model` 且 `is_model_source_layer`；模块文档补排除说明；`DATUM_*` 等参考层不排除；`model_bounds`/`drawing.detail_empty` 语义未改；无 schema/minor/命令 ID/i18n/前端/插件/新诊断码；新 `detail_source_filter.rs` 621 行 7 项（DRAWVIEW 后 DETAIL 与无 DRAWVIEW 对照逐行相等且只复制模型圆/线一次；SECTIONVIEW 后 DETAIL 只含原模型线+边界圆、无 SECTION_/CUTMARK_；DETAIL A 后 DETAIL B 不复制 A 的行/标记/文本；layer 0/SKETCH 正常；大小写变体全排除、SKETCH/DATUM_REF 正常；RECT 边界与对照逐行相等；边界内只有 VIEW_FRONT 副本 → `drawing.detail_empty` 拒绝零写入；保存/重开集成用例加入 `tests/drawing_detail_view.rs` 631→711 行）；`AGENTS.md` DETAILVIEW 句同步排除前缀。 |
| `07178ed8a` | 主控修复：既有 `multisheet.rs` 用例此前靠错误行为通过（模型盒体 + 矩形线均不在 sheet-2 局部视图范围内，DETAILVIEW 实际复制的是 sheet 1 的 `SECTION_` 线）→ 为该用例模型添加真实模型 LINE id 55（(15,15)-(25,25)，位于 detail 圆 r15 内），修复后 detail 复制真实模型几何；clippy 修正（`.map(|e| *e)`→`.copied()`；`detail_source_filter` 循环计数 `id` 改 enumerate）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r176-detailsourcefilter.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 工程图局部放大视图只复制真正的顶层模型几何：之前执行过“模型视图/剖面视图/另一个局部视图”后，
  这些视图的副本（`VIEW_*`/`SECTION_*`/`DETAIL_*`/`DETAILMARK_*`/`CUTMARK_*` 图层）会被再次当作模型
  几何复制进新局部视图（重复线/圆/剖面线/标签）；现在这些保留前缀图层不再进入模型来源，只复制
  原始模型实体（圆/弧/线/折线/点），大小写不敏感；用户普通图层（含 `DATUM_*` 参考几何）照常复制；
  边界内只有视图副本时为 `drawing.detail_empty`（零写入）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib detail --locked                       PASS 54 passed（修复后）
cargo test -p cad-app --test drawing_detail_view --locked         PASS 5 passed
cargo test -p cad-app --lib detail_source_filter --locked         PASS 7 passed
cargo test -p cad-app --lib --locked                              PASS 5129 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1567 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11013 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7396 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数保持 **186**，本轮为正确性修复）；`.ymodel` minor 保持 **97**。

边界：保留前缀 `VIEW_`/`SECTION_`/`DETAIL_`/`DETAILMARK_`/`CUTMARK_`（大小写不敏感）会同时排除用户自建的这些前缀图层（文档化）；`DRAWVIEW`/`SECTIONVIEW` 自身未加同类过滤（它们以模型实体为源，不受本轮影响）；`DATUM_*` 等参考层仍会进入 DETAIL 来源；`app_drawing_detail.rs` 991 行（接近上限）；`multisheet` 用例改为依赖新增模型 LINE（旧通过路径是错误行为）；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
