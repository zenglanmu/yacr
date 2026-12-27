# 机械设计域 UI / 能力复刻第 154 轮验收（2026-12-27）

本轮 1 条 lane（`extrudecutpanel-depth`，纯前端：拉伸切除面板深度模式 + 前端命令行 `EXTRUDECUT [<depth>]` 语法；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `a8f55b883` | **拉伸切除面板深度模式 + 前端命令行语法**（lane `extrudecutpanel-depth`，14 文件）：`extrude-cut.ts` `extrudeCutCommand(mode: 'through'\|'blind' = 'through', depth = '')`（导出 `EXTRUDE_CUT_MAX_DEPTH=1_000_000`；through → `EXTRUDECUT`；blind 按宿主 `parse_signed_decimal`+有限/(0,1e6] 校验，合法返回 `EXTRUDECUT <trimmed token>` 保留 `+0.5` 等合法记号，非法 null）；`ExtrudeCutPanel.tsx` 默认 through，新增 fieldset radio（through/blind）+ blind 时 number 深度输入（`step="any"`）+ invalid 提示 + `disabled={locked \|\| invalid}` + run 中 `command===null` 报 `extrudecut.invalid`（`cad_command` 单漏斗/refusalText/role=alert 不变）；新 `commands/argument-extrudecut-grammar.ts` `isExtrudeCutArgument` 镜像宿主规则（1 token、`[+-]?digits[.digits]`、有限、>0、≤1e6）；`commands/argument-commands.ts` 末尾追加 `EXTRUDECUT`（不设 requiresArgument；快照 245→246）；命令行准入链 React → `admitCommandText`（带参行过 `ARGUMENT_COMMANDS.EXTRUDECUT.parse`，非法本地拒绝不发 IPC）→ 宿主词表 → `commandAllowedInDomain('mechanical')`；未新增 selection gate（轮廓/目标语义由宿主 `extrudecut.*` 拒绝）；i18n +5 新键（`extrudecut.mode`/`mode.through`/`mode.blind`/`depth`/`invalid`，总数 11001→**11006**）、更新 `extrudecut.hint`/`draw.kind.extrudecut.hint`（两模式 + ≤1000000）；测试同步：`extrude-cut.test.ts`（helper/面板源扫描/键清单；移除“无 fieldset/无 number 输入”旧断言改正向）、新 `extrudecut-argument.test.ts`（语法/准入/域 3 项）、`zoom-argument.test.ts`/`point-display-sysvar.test.ts`/`zoom-window-previous.test.ts` 快照 245→246、`design-table-import-command.test.ts`（表长 246、末键 EXTRUDECUT）、`pending-copy.test.ts`（TOTAL_KEYS 11001→11006）；未改 Rust。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r154-extrudecutpanel-depth.md`；本轮无命令/布局变化，未新增截图探针；`npm run build` 通过。 |

## 2. 本轮用户可见变化

- “拉伸切除”面板现在可选择 **全部贯通**（默认）或 **盲切** 并输入深度（>0 且 ≤1000000）；非法
  深度本地提示不发送；执行仍经 `cad_command`，宿主拒绝原句显示。
- 命令行可直接键入 `EXTRUDECUT` 或 `EXTRUDECUT <深度>`（前端按宿主语法预校验；非法参数本地拒绝；
  轮廓/目标仍由宿主校验）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)                                  PASS 6568 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7364 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：Rust 全量测试/clippy/fmt（本轮无 `.rs` 代码改动）；`cargo build -p app-linux`/宿主探针截图
（前端已构建，但未重建宿主、未做真实界面探针，UI 像素运行证据 NOT VERIFIED）；`cargo test --workspace --locked`；
web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建与门禁；不能推广为真实 GPU、真机、
物理输入或其它平台验收，UI 像素/真实运行 NOT VERIFIED。子智能体未运行任何测试或构建，lane 文档的
NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 165 → **166**）；
`.ymodel` minor 保持 **97**。

边界：前端语法与宿主 `extrude_cut_grammar.rs` 对齐（plain decimal、`+0.5` 允许、`1e3`/逗号/多 token/
0/负/NaN/inf/超 1e6 拒绝）；面板深度盲切沿法向朝目标体侧（宿主 r153 语义）；无 selection gate（由宿主
拒绝轮廓/目标）；i18n 总数 11006（`pending-copy.test.ts` 已同步）；`ARGUMENT_COMMANDS` 快照 246。
`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/
`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
