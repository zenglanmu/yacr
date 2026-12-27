# 机械设计域 UI / 能力复刻第 156 轮验收（2026-12-27）

本轮 1 条 lane（`sheetborder`，Rust 图纸：`sheet_size` 支持任意边框边子集；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `d86d77a39` | **图纸 `sheet_size` 支持任意边框边子集**（lane `sheetborder`，4 文件）：`app_drawing_sheet/frame.rs`（345 行）重写 `sheet_size`：layer 0 paper-space LINE、端点排序、双向兼容、每维取 max：横线 `|y1−y2|≤1e-6`、`min_x≈10`、`max_x>20`：两端 `y≈10`（底边）→ `width=max_x+10`；否则两端 `y>20`（顶边 `y=H−10`）→ `width=max_x+10`、`height=max(y)+10`；竖线 `|x1−x2|≤1e-6`、`low_y≈10`、`high_y>20`：两端 `x≈10`（左边）→ `height=high_y+10`；否则两端 `x>20` 且 `high_y>50`（右边 `x=W−10`）→ `width=max(x)+10`、`height=high_y+10`；回退保持 `match (Some,Some) else (297,210)`（单维缺失 → 整体 A4 回退，不混搭）；防误判（`sheet_format.rs` 模板 14 线：view frame 横线 x=30 起/竖线 y=60 起不满足；标题栏竖线 y=10..48 被 `high_y>50` 排除；标题栏横线 x=W−130 起）；调用方自动受益：`drawing_title::sheet_width`（DRAWTITLE/title_fields/anchor_matches/renumber_sheet_titles/LAYOUT COPY）、`layout_view_region`（DRAWVIEW/SECTIONVIEW/DETAILVIEW）、`DRAWMODELITEMS` 落纸检查；未改锚点/区域算法/`sheet_format.rs`（`current_sheet_format`/SHEETFORMAT 仍要求 4 边）；新测试 `src/tests/drawing/sheet_size_borders.rs` 414 行 9 项（5 种格式 × 删除任一单边；仅顶+右/仅顶/仅右/底+左；全反向/混合方向；单维缺失 A4 回退；视图框/标题栏不干扰（仅底边+标题栏/视图框→A4、完整模板→A3）；删边但模板齐全；杂线/错 layer/Model 空间；`sheet_width`=420 + `layout_view_region`=((30,60),(400,277)) + A3/A4 锚点；DRAWTITLE 在 A3 删底边时成功改写并 `drawing_title_fields` 三项正常）；旧断言无需同步。 |
| `979d8ad02` | 主控：`drawing_title.rs` `sheet_width` 文档注释同步为多边框边检测说明（lane 未改该文件，注明陈旧）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r156-sheetborder.md`；本轮无布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 图纸缺少任一边框线（如底边被删除/移动，或只剩部分边框）时，标题栏编辑/重编号、图纸页号、
  视图放置/视图区域、模型项目落纸范围等仍按图纸实际尺寸（A3/A2…）计算，不再回退 A4 导致锚点
  错位；只有标题栏/视图框/杂线而没有可用边框的布局仍回退 A4；`SHEETFORMAT` 仍要求完整边框
  （缺边按 `drawing.sheet_frame_missing` 拒绝）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                     PASS
cargo test -p cad-app --lib drawing::sheet_size_borders --locked  PASS 9 passed
cargo test -p cad-app --lib drawing --locked                      PASS 2363 passed
cargo test -p cad-app --lib sheet --locked                        PASS 77 passed
cargo test -p cad-app --lib --locked                              PASS 5021 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1555 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7367 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；
`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU /
物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的源码/合同/单元测试、clippy、fmt 与门禁；不能推广为真实 GPU、
真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 167 → **168**）；`.ymodel` minor 保持
**97**。

边界：`sheet_size` 用 layer 0 paper 线的几何启发式（端点内缩 10 网格、每维取最大候选、右边竖线
`high_y>50` 守卫）；手绘静态线若恰落在内缩网格会被视为边框候选（真实边框存在时取大者）；高度
≤60mm 且仅右边可用的小图纸回退 A4（ISO A4+ 不受影响）；单维缺失时整体回退 A4（不混搭）；未改
`sheet_format.rs` 的 `current_sheet_format`/SHEETFORMAT（仍要求 4 边齐全，缺边 `drawing.sheet_frame_missing`）。
`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/
`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
