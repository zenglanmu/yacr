# 机械设计域 UI / 能力复刻第 170 轮验收（2026-12-27）

本轮 1 条 lane（`polishdocs`，轻量打磨：SheetList 复选框样式 + 陈旧源码注释/AGENTS 文档同步；无行为变化；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `c4a716dbb` | **样式与陈旧文档同步**（lane `polishdocs`，8 文件）：`apps/desktop-ui/src/style.css` 在 `.drawing-sheet-format` 规则段新增 scoped 规则 `.drawing-sheet-format__apply { display:inline-flex; align-items:center; gap:4px; color:var(--text-muted); font-size:10px; white-space:nowrap; cursor:pointer; }` 与 `.drawing-sheet-format__apply input { margin:0; }`；`drawing-sheet-apply-all.test.ts` 加 CSS 源扫描断言两条选择器；注释/文档（仅注释/文档）：`command_id/ids.rs` `SHEETFORMAT <A4|A3|A2|A1|A0> [ALL]`、`argument_table.rs` `SHEETFORMAT` 注释补 `[ALL]`、`app_feature_edit.rs` 实际支持 extrude/boolean_subtract/shell 重建（盲切保留 depth/贯通重算 reach/对称 mid-plane total width/shell wall；其它 `feature.edit_unsupported`、行或目标体缺失 `feature.edit_missing`）、`feature_history.rs` value 字段描述（拉伸距离/shell wall/BooleanSubtract 切除量；非对称 Some(depth)=盲切、symmetric=true Some(width)=mid-plane 总宽、None=贯通）、`AGENTS.md` DETAILVIEW 句（现支持圆/RECT/POLY/可旋转 ELLIPSE 边界；精确 ELLIPSE 实体、CIRCLE/ARC 64 弦近似 `drawing.detail_approx`、边界内 POINT；未实现：圆弧/样条/自由手绘/自交边界、从侧视/剖视取局部、关联更新）与 DRAWNOTE 句（现支持可选 `LEADER <tx> <ty>`，纸张 LINE+V 箭头 draw_order 790/791/792；遮罩/符号/关联仍未实现）；`extrude_cut_selected.rs` 文档已含盲切未改；无 Rust/前端逻辑/命令/schema/minor/i18n 键变化（11009 不变）。 |
| `828c39634` | 主控修复：`ids.rs` 两行注释使文件 999→1001 行超 1000 上限（`check-file-size.py` 失败）→ 压缩为单行（1000 行）；`cargo fmt --all -- --check` 通过；`cargo check -p cad-app -p cad-ui-core --all-targets --locked` 通过。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r170-polishdocs.md`；本轮无布局/命令变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 图纸列表面板中“应用到所有图纸”复选框现在与图例/按钮同字号、对齐并有悬停指针（纯样式）。
- 无功能变化；内部文档/注释（`SHEETFORMAT [ALL]`、特征重建支持范围、特征历史 value 语义、DETAILVIEW/DRAWNOTE 现状）与当前实现一致。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)                                  PASS 6579 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
cargo check -p cad-app -p cad-ui-core --all-targets --locked      PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11009 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7385 files, limit 1000（修复后）
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：Rust 测试/clippy（本轮无 `.rs` 逻辑改动，仅注释；`cargo check` 已通过）；`cargo build -p app-linux`/宿主探针截图（前端已构建，但未重建宿主、未做真实界面探针，UI 像素/样式观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、`cargo check`、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数保持 **181**）；`.ymodel` minor 保持 **97**。

边界：CSS 为纯视觉规则（窄面板/禁用态无专门规则，观感未截图验证）；注释以当前源码核对后同步（后续语义变化需再同步）；`feature_edit.rs` 原句收窄为“row or target body is gone”；`AGENTS.md` 仅改 DETAILVIEW/DRAWNOTE 两句（其余未动）；无行为/i18n/schema 变化。另：本轮清理了 `target/debug/incremental` 缓存（39 GB，编译缓存）释放磁盘至约 79 GB，不影响源码。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
