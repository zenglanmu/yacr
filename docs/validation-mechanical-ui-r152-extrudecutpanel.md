# 验证记录：机械 UI 第 152 轮 — EXTRUDECUT 专用参数栏（托盘面板）

分支：`solidworks/r152-extrudecutpanel`（基于 main `9938ddd1d`）
范围：纯前端托盘面板与接线；不改 Rust 源码、命令清单（`command-domains`/`catalog`）、依赖或 CSS。

## 宿主事实核对

- `crates/cad-app/src/app_extrude/extrude_cut_selected.rs:20` 对 `EXTRUDECUT` 调用
  `require_none_payload(command, "EXTRUDECUT")`；`require_none_payload` 定义在
  `crates/cad-app/src/app_extended_edit4/cdorder.rs:332`，非 `CommandPayload::None` 时返回
  `extrudecut.payload` 的 invalid 原因。
- 该命令是 **through-all（全部贯通）**：从选中的闭合平面轮廓与一个精确实体出发，切除距离/方向由
  目标实体的显示包围盒与轮廓平面计算（`extrude_cut_selected.rs:5-13` 与函数体）；同一事务内替换
  目标实体。
- 没有深度参数，也没有深度会话参数。唯一的 EXTRUDECUT 相关会话开关是
  `extrudeSymmetric`（`0` 单侧 / `1` 两侧对称），由状态栏工具参数通道设置，不是面板输入。
- 结论：`EXTRUDECUT <depth>` 语法在当前宿主不存在；`EXTRUDECUT <数字>` 会被
  `extrudecut.payload` 拒绝。因此本轮**不添加可编辑深度输入、fieldset 或 invalid 状态**，
  helper 只返回裸命令 `EXTRUDECUT`；若将来宿主增加深度语法，应扩展
  `extrudeCutCommand` 与面板（保持同一 `cad_command` 漏斗）。

## 改动文件

新增：

- `apps/desktop-ui/src/domains/mechanical/extrude-cut.ts`
- `apps/desktop-ui/src/domains/mechanical/ExtrudeCutPanel.tsx`
- `apps/desktop-ui/test/extrude-cut.test.ts`
- `docs/validation-mechanical-ui-r152-extrudecutpanel.md`

修改：

- `apps/desktop-ui/src/domains/mechanical/tray.ts` — 新增 `feature.extrudeCut`（`kind: 'extrudeCut'`，
  `titleKey: 'extrudecut.panel.title'`），追加在末尾。
- `apps/desktop-ui/src/domains/mechanical/ribbon.ts` — `mechanical.extrude_cut` 由
  `command: 'EXTRUDECUT'` 改为 `action: SHELL_ACTIONS.extrudeCut`（保留 labelKey/icon/hintKey/large）。
- `apps/desktop-ui/src/domains/mechanical/menu.ts` — `mechanical.menu.extrudecut` 同样改为
  `action: SHELL_ACTIONS.extrudeCut`（菜单项 schema 支持 `action`）。
- `apps/desktop-ui/src/domains/ui/tray-body.tsx` — +1 import、+1 `case 'extrudeCut'`。
- `apps/desktop-ui/src/domains/ui/slots.ts` — `TrayPanelKind` union +`'extrudeCut'`（必要：否则 tsc 失败）。
- `apps/desktop-ui/src/domains/ui/registry.ts` — 已知 kind 白名单 +`'extrudeCut'`（必要：插件/托盘校验同源）。
- `apps/desktop-ui/src/chrome/panel-actions.ts` — `extrudeCut: () => focusTrayPanel('feature.extrudeCut')`。
- `apps/desktop-ui/src/ribbon/actions.ts` — `SHELL_ACTIONS.extrudeCut: 'extrudeCut'`（原清单遗漏，必要）。
- `crates/cad-ui-core/i18n/en.json`、`crates/cad-ui-core/i18n/zh-CN.json` — 新增 4 键。
- `apps/desktop-ui/test/pending-copy.test.ts` — `TOTAL_KEYS` 10997 → **11001**（含测试标题字符串同步）。
- `apps/desktop-ui/test/mechanical-mirror-component.test.ts` — 托盘末尾位置断言同步（mirror 现为倒数第 2）。
- `apps/desktop-ui/test/mechanical-help-center.test.ts` — 可见 hint 行 token `command:EXTRUDECUT` → `action:extrudeCut`。
- `apps/desktop-ui/test/fixtures/mechanical-2024.json` — `tray` 末尾加 `feature.extrudeCut`。
- `apps/desktop-ui/test/mechanical-insert-component.test.ts` — 托盘末尾偏移 `-5` → `-6`。
- `apps/desktop-ui/test/mechanical-weldment-panel.test.ts` — 托盘末尾偏移 `-4` → `-5`。
- `apps/desktop-ui/test/mechanical-sketch-fillet.test.ts` — 托盘末尾偏移 `-3` → `-4`。
- `apps/desktop-ui/test/mechanical-sketch-chamfer.test.ts` — 托盘末尾偏移 `-2` → `-3`。

## 新 i18n 键（N = 4，总数 10997 → 11001）

独立 `extrudecut.*` 前缀，不新增 `draw.kind.*` 键；zh-CN/en 键集一致、均无占位符：

| 键 | zh-CN | en |
|---|---|---|
| `extrudecut.panel.title` | 拉伸切除 | Extruded Cut |
| `extrudecut.hint` | 选中一个闭合的平面草图轮廓和一个精确实体后，沿轮廓平面法向一步全部贯通切除。 | Select one closed planar sketch profile and one exact solid: cut through all along the profile plane normal in one step. |
| `extrudecut.apply` | 拉伸切除 | Extruded Cut |
| `extrudecut.no_document` | 请先打开或新建文档。 | Open or create a document first. |

现有 `draw.kind.extrudecut`、`draw.kind.extrudecut.hint`、`mechanical.item.extrude_cut` 未改动。

## 接线链

1. Ribbon 行 `mechanical.extrude_cut`（`ribbon.ts`）与菜单行 `mechanical.menu.extrudecut`（`menu.ts`）
   → `action: SHELL_ACTIONS.extrudeCut`（`SHELL_ACTIONS.extrudeCut === 'extrudeCut'`）。
2. `chrome/panel-actions.ts` → `PANEL_ACTIONS.extrudeCut = () => focusTrayPanel('feature.extrudeCut')`。
3. `mechanical/tray.ts` → 托盘条目 `{ id: 'feature.extrudeCut', titleKey: 'extrudecut.panel.title', kind: 'extrudeCut' }`。
4. `domains/ui/slots.ts` 的 `TrayPanelKind` union 与 `domains/ui/registry.ts` 的 known kinds 含 `extrudeCut`。
5. `domains/ui/tray-body.tsx` → `case 'extrudeCut': return <ExtrudeCutPanel />;`。
6. `ExtrudeCutPanel.tsx` → `extrudeCutCommand()` 得到 `'EXTRUDECUT'` → `invoke('cad_command', { command })`；
   `accepted !== true` 时以 `refusalText(answer, command)` 原文显示；`catch` 显示 message；
   无文档时显示 `extrudecut.no_document` 并禁用按钮；`busy` 期间禁用按钮。

## helper 规则与用例

`extrudeCutCommand(): string` 恒返回 `'EXTRUDECUT'`（当前宿主无 payload、无深度参数，选择即全部输入）。
`test/extrude-cut.test.ts` 断言：

- `extrudeCutCommand() === 'EXTRUDECUT'`；
- ribbon/menu 行均为 `action` 且 `command === undefined`；
- 托盘条目、tray-body case、panel-actions action、slots/registry kind；
- 面板源扫描：唯一 `invoke`、`refusalText`、`role="alert"`、无文档分支、`disabled={locked}`、
  无 fieldset / 无 `type="number"`、无 localStorage/sessionStorage；
- 新键在 en/zh-CN 存在且非空、键集一致、`draw.kind.extrudecut` 标签未变；
- 源文件行数 ≤ 1000。

## 测试同步（旧 → 新）

- `pending-copy.test.ts`：`TOTAL_KEYS` `10997 → 11001`；标题字符串同步为 `11001-key`。
- `mechanical-help-center.test.ts`：可见 hint 行 `'command:EXTRUDECUT' → 'action:extrudeCut'`
  （行数 165、显式 hint 35、可见 hint 44 等计数不变，因为 ribbon 与 menu 仍是同一去重 token 行）。
- `mechanical-mirror-component.test.ts`：原“末尾最后一行是 mirror、倒数第二是 sketch.chamfer” →
  现 mirror 为 `length - 2`、sketch.chamfer 为 `length - 3`（新面板 `feature.extrudeCut` 居末）。
- 托盘末尾偏移同步：insert-component `-5 → -6`、weldment `-4 → -5`、sketch-fillet `-3 → -4`、
  sketch-chamfer `-2 → -3`。
- `test/fixtures/mechanical-2024.json` 的 `tray` 末尾追加 `feature.extrudeCut`（`mechanical-domain.test.ts`
  以 fixture 精确比对托盘 id 顺序）。
- 未发现其他断言 ribbon/menu `mechanical.extrude_cut` / `mechanical.menu.extrudecut` 直接以
  `command: 'EXTRUDECUT'` 的测试；`mechanical-tree-feature-tone.test.ts` 的 `'extrude_cut'` 是特征
  操作 token，与本面板无关，未改。

## 边界与风险

- 当前宿主不支持深度；面板不呈现假深度控件。若后续轮次把 `EXTRUDECUT` 改为接受深度 payload，
  需要同时扩展 helper、面板（fieldset/invalid）与测试，并保持 `cad_command` 单一漏斗。
- 未新增命令 id、未改 `commands/command-domains.ts` 与 `commands/catalog.ts`、未改 Rust、
  未改 CSS（复用 `drawing-fields` 与 `assembly-mates__apply-button` 既有类）。
- TS/TSX 仅用可剥离语法，`import type` 未需要；相对导入带显式 `.ts`/`.tsx`；TS/TSX 无硬编码中文。
- 新增 kind 必需的 3 处最小接线（`slots.ts`、`registry.ts`、`ribbon/actions.ts`）超出任务初始
  文件白名单，已由主控确认允许。

## 主控验证命令（全部 NOT RUN）

```bash
cd apps/desktop-ui
node --test test/extrude-cut.test.ts
node --test test/pending-copy.test.ts test/mechanical-mirror-component.test.ts \
  test/mechanical-help-center.test.ts test/mechanical-help-simplified.test.ts \
  test/mechanical-insert-component.test.ts test/mechanical-sketch-fillet.test.ts \
  test/mechanical-sketch-chamfer.test.ts test/mechanical-weldment-panel.test.ts \
  test/mechanical-domain.test.ts test/mechanical-entrypoints.test.ts
npm test
npm run build
cd ../..
python3 scripts/check-i18n.py            # 预期 11001 keys
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py && python3 scripts/test-check-file-naming.py
python3 scripts/check-command-docs.py && python3 scripts/test-check-command-docs.py
```

以上命令**均未运行（NOT RUN）**；本记录仅描述编辑内容与静态核对，不宣称测试/构建通过。
