# 机械设计域 UI / 能力复刻第 165 轮验收（2026-12-27）

本轮 1 条 lane（`sheetlistapplyall`，纯前端：图纸列表面板加“应用到所有图纸”选项，复用 `SHEETFORMAT <格式> ALL`；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `d3fc21bc5` | **图纸列表面板“应用到所有图纸”选项**（lane `sheetlistapplyall`，8 文件）：`domains/drawing/sheet-actions.ts` 新 helper `sheetFormatApplyCommand(format, applyAll)`（有效格式：`SHEETFORMAT <fmt>` / `SHEETFORMAT <fmt> ALL`；非法 null；既有 `sheetFormatCommand` NEWSHEET 行不动）；`SheetList.tsx`（409 行）：`applyAll` 状态默认 false；格式按钮组新增 checkbox（`drawing-sheet-format__apply`、`drawing.sheet.apply_all`）；onClick `run(sheetFormatApplyCommand(option, applyAll))`；disabled `applyAll ? layouts.length === 0 : activeSheet === null`；aria-label 条件 `drawing.sheet.format_action_all` / `drawing.sheet.format_action`；高亮/当前格式/失败提示/NEWSHEET select/行操作不变；注释更新；i18n +2 键（`drawing.sheet.apply_all`、`drawing.sheet.format_action_all`）总数 11006→**11008**；测试：新 `drawing-sheet-apply-all.test.ts`（helper + 源扫描）、`sheet-format-tray.test.ts` 源扫描断言同步（aria 两键、disabled、onClick 走 helper、计数 1、精确文案）、`pending-copy.test.ts` TOTAL_KEYS 11008；`drawing-sheet-format.test.ts` 未改；无 Rust 改动。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r165-sheetlistapplyall.md`；本轮无 Rust 改动，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 图纸列表面板的“图纸格式”按钮组新增“应用到所有图纸”复选框：不勾选时点 A4/A3/… 仍只改活动
  图纸；勾选后点格式按钮弹把文档全部图纸迁移/清理到该格式（r164 `SHEETFORMAT <格式> ALL`，一步
  撤销、任一图纸无图框整条拒绝等）；勾选后不要求当前处于图纸空间，但没有图纸时按钮禁用；当前
  格式高亮仍只反映活动图纸。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)                                  PASS 6573 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
cargo test -p cad-ui-core --lib --locked                          PASS 1561 passed / 0 failed / 1 ignored
python3 scripts/check-i18n.py                                     PASS 11008 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7381 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：Rust 全量测试/clippy/fmt（本轮无 `.rs` 代码改动；仅 i18n JSON/前端改动，`cad-ui-core --lib` 已跑）；`cargo build -p app-linux`/宿主探针截图（前端已构建，但未重建宿主、未做真实界面探针，UI 像素/样式观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、`cad-ui-core` 库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 176 → **177**）；`.ymodel` minor 保持 **97**。

边界：勾选状态本地未持久化（切面板/文档回默认不勾选）；无 DOM 渲染级测试（纯 helper + 源扫描，同仓库现有风格）；checkbox 无专用 CSS 类（沿用既有 flex 行，样式观感未截图验证）；勾选时高亮/当前格式仍只反映活动图纸；勾选且无活动图纸时 `currentFormat` null 不高亮；勾选且无任何图纸时按钮 disabled，空布局宿主拒绝 `drawing.no_sheet`。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
