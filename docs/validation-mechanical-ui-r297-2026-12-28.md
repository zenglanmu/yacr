# 机械设计域 UI / 能力复刻第 297 轮验收（2026-12-28）

本轮 1 条后端+UI lane：`ansiformats`（`SHEETFORMAT`/`NEWSHEET`/`MAKEDRAWING` 新增 ANSI A–E 图纸幅面，SheetList 面板 5→10 个格式按钮，模板/迁移/保存/状态投影/解析全部覆盖；旧 A4–A0 逐字不变）；主控 fmt/测试/前端/门禁验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `711ac49f4`（cherry-pick） | **ANSI A–E 幅面**（28 文件）：`sheet_format.rs` 104（枚举/ALL10/尺寸/token）；`app_drawing_sheet/sheet_format.rs` **737**、`sheet_w.rs` **566**、`ids.rs` **999**；`sheet_format_argument.rs` **90**；前端 `sheet-actions.ts` **134**、`SheetList.tsx` **410**、`argument-drawing-sheet-grammar.ts`；新 host `sheet_format_ansi.rs` **506**（8 项）；ui-core parser/projection 测试；前端 4 个测试文件同步；`AGENTS.md`；i18n 仅 hint 值更新（11127）。 |
| 主控修复 | `cargo fmt --all` 格式化 3 个测试文件（无行为改动）。 |
| 本轮验证 | 本文件 + lane 验证文档；Rust 定向/全量、10-crate clippy、fmt、前端测试/构建、门禁全部通过；无截图。 |

## 2. 本轮用户可见变化

- 图纸格式除 ISO A4–A0 外新增 **ANSI A–E**（`ANSI_A`..`ANSI_E`，对应 279.4×215.9 至 1117.6×863.6 mm 横向）；`SHEETFORMAT ANSI_C`、`NEWSHEET ANSI_A`、`MAKEDRAWING ANSI_C` 均可用，SheetList 面板显示 10 个格式按钮（A4/A3/A2/A1/A0/ANSI_A..ANSI_E），`SHEETFORMAT ... ALL` 迁移所有图纸；新格式模板按同一确定性 10mm 边框/视区/120×38mm 标题块生成。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                                   PASS
cargo test -p cad-app --lib sheet_format --locked                               PASS 64 passed
cargo test -p cad-app --lib sheet --locked                                      PASS 153 passed
cargo test -p cad-ui-core --lib sheet --locked                                  PASS 30 passed
cargo test -p cad-app --lib --locked                                            PASS 5701 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1666 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
(cd apps/desktop-ui && npm test)                                                PASS 6853 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                                           PASS
python3 scripts/check-i18n.py                                                   PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7600 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
```

未运行：其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、前端测试/构建、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 303 → **304**：ANSI A–E 图纸幅面）；`.ymodel` minor 保持 **101**；无 schema 变更；i18n 键数保持 11127（仅 `drawing.sheets.hint` 值更新）。

边界：ANSI 尺寸精确横向 mm（A 279.4×215.9 / B 431.8×279.4 / C 558.8×431.8 / D 863.6×558.8 / E 1117.6×863.6）；token 仅 `ANSI_A`..`ANSI_E`（大小写不敏感，不接受 `ANSI A`/`ANSI_F`/`ANSI`）；模板几何按 w/h 通用公式（10mm 内缩边框、视区 (30,60)-(w-20,h-20)、标题块固定 120×38mm 与 left+63/y29 分格），不是 ANSI 现行独立标题栏标准，文档已注明；`SheetFormat::ALL` 5→10；`current_sheet_format` 识别 ANSI 完整/部分边框；`cad_status.rs` 恰好 **1000 行**（门禁上限边界，后续加行需压缩）；`sheet_format.rs` 737、`sheet_w.rs` 566、`ids.rs` 999、`sheet_format_argument.rs` 90、`sheet-actions.ts` 134、`SheetList.tsx` 410、`sheet_format_ansi.rs` 506；未做真实渲染/打印/PDF 验证，无截图。
