# 机械设计域 UI / 能力复刻第 152 轮验收（2026-12-27）

本轮 1 条 lane（`extrudecutpanel`，纯前端：EXTRUDECUT 专用托盘面板；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `36f6cc007` | **拉伸切除专用参数面板**（lane `extrudecutpanel`，22 文件）：宿主 `EXTRUDECUT` 为全部贯通（`extrude_cut_selected.rs:20` `require_none_payload`，深度由目标包围盒+轮廓平面计算，无深度参数；`EXTRUDECUT <depth>` 以 `extrudecut.payload` 拒绝）；新增 `ExtrudeCutPanel.tsx`（hint + 无文档提示 + 执行按钮，`invoke('cad_command',{command:'EXTRUDECUT'})`、拒绝原文、busy/error，无深度输入/fieldset）；`extrude-cut.ts` helper `extrudeCutCommand()` 返回 `'EXTRUDECUT'`；接线：ribbon `mechanical.extrude_cut`/menu `mechanical.menu.extrudecut` → `SHELL_ACTIONS.extrudeCut` → `panel-actions.ts` focusTrayPanel → `tray.ts` `feature.extrudeCut`/kind `extrudeCut`（末尾）→ `tray-body.tsx` case + `slots.ts` TrayPanelKind + `registry.ts` known kinds + `ribbon/actions.ts`；i18n 新增 4 键（`extrudecut.panel.title`/`extrudecut.hint`/`extrudecut.apply`/`extrudecut.no_document`，10997→11001）；测试同步：`pending-copy.test.ts` TOTAL_KEYS、`mechanical-help-center.test.ts`（`action:extrudeCut` 计数不变）、托盘末尾偏移（insert/weldment/fillet/chamfer/mirror 断言）、`fixtures/mechanical-2024.json` tray 末尾追加、新 `extrude-cut.test.ts`（helper、接线、面板源扫描、i18n、行数）；未改 Rust/命令清单/CSS。 |
| `fix` | 主控修复：`mechanical-hole.test.ts:310` registry kind 顺序断言 `/ 'sketchSlot', 'hole', 'transform3d' /` → 加 `'extrudeCut'`（lane 未同步该既有测试；`npm test` 首次失败后修复；第 271 轮拆分后行号由 623 更新为 310）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r152-extrudecutpanel.md`；本轮无布局/命令语法变化，未新增截图探针；`npm run build` 通过（vite 构建成功，仅既有 chunk 大小提示）。 |

## 2. 本轮用户可见变化

- 功能区/菜单的“拉伸切除”现在打开 **拉伸切除参数面板**（托盘）：显示说明与“拉伸切除”执行按钮，
  无文档时提示先打开或新建文档；点击执行发 `EXTRUDECUT`（按当前草图轮廓全部贯通切除），宿主
  拒绝原句显示。宿主当前不支持指定切除深度（全部贯通）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)                                  PASS 6564 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11001 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7359 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
python3 scripts/check-tauri-capabilities.py                       PASS 5 hosts
```

未运行：Rust 全量测试/clippy/fmt（本轮无 `.rs` 代码改动）；`cargo build -p app-linux`/宿主探针截图
（前端已构建，但未重建宿主、未做真实界面探针，UI 像素运行证据 NOT VERIFIED）；`cargo test --workspace --locked`；
web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建与门禁；不能推广为真实 GPU、真机、
物理输入或其它平台验收，UI 像素/真实运行 NOT VERIFIED。子智能体未运行任何测试或构建，lane 文档的
NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 163 → **164**）；
`.ymodel` minor 保持 **97**。

边界：宿主 `EXTRUDECUT` 为全部贯通（无深度参数）→ 面板只有执行按钮与说明；若后续给宿主加深度
payload，需扩展 `extrudeCutCommand` 与面板并同步测试；未改 Rust/命令清单/CSS；i18n 总数 11001
（`pending-copy.test.ts` 已同步）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/
`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
