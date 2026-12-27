# 机械设计域 UI / 能力复刻第 151 轮验收（2026-12-27）

本轮 1 条 lane（`matecopy`，文案/文档审计，无行为变化；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `368387fa1` | **装配配合提示文案与说明审计刷新**（lane `matecopy`，4 文件）：`crates/cad-ui-core/i18n/{zh-CN,en}.json` 仅 6 键值替换（键集/占位符不变）：`draw.kind.mateflip.hint` 重写为当前翻转矩阵（MATEFLIP 可选序号、整组件平行 180°、面/边/线性参考对（两条边、两条轴、轴/边）重合/平行反向、线性重合共线且轴向滑动自由、线性平行偏移不变、两轴线同轴心反向第二轴、含球心同轴心拒绝、相切平面–圆柱/圆锥/球面与圆锥–球面切到另一侧/族、两圆柱/两球（半径不同）外切↔内切、球–圆柱无另一侧、等半径内切退化拒绝、角度/垂直覆盖整组件（局部 X 基准）/面/面/边/边/线性参考对、0°/180° 拒绝、垂直另一侧 90° 解、距离覆盖整组件/面–面/任意线性参考对/平面与平行轴/边/平面与球心/线性参考与球心、两球心与零距离拒绝、对称/锁定/锁定旋转/整组件重合不支持翻转）；`mechanical.pending.assembly` 补为九种配合（加同轴心/相切/对称，保留限制句）；`assembly.mates.hint` 角度基准改整组件/子元素按第一参考量起、距离改“当前一侧”；`assembly.mates.selection_hint` 补对称需三个参考；`assembly.item.more_mates` 去掉过时“（距离/角度）”；`assembly.mates.pending` 经核对与现支持矩阵一致不改；`AGENTS.md` 仅装配句更新；未改 Rust/前端组件/测试（受影响测试子串断言均保留、无精确文案断言被驱动；`ui-copy-clean-batch10.test.ts` DEV 扫描不触发）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r151-matecopy.md`；本轮无布局/命令/行为变化，未新增截图探针；未运行 `npm run build`。 |

## 2. 本轮用户可见变化

- 配合面板/命令行的“翻转配合”提示现在完整准确地说明当前可翻转的配合类型与效果（含轴/边线性参考
  对、相切锥/球组合、距离各组合、对称不支持翻转等）；“更多配合”面板的装配提示补为九种配合；角度/
  距离/对称的选择提示同步；无命令行为变化。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
python3 scripts/check-i18n.py                                     PASS 10997 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7356 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
(cd apps/desktop-ui && npm test)                                  PASS 6557 passed / 0 failed（含 tsc）
cargo test -p cad-ui-core --lib --locked                          PASS 1552 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
```

未运行：Rust 全量测试/clippy/fmt（本轮无 `.rs` 代码改动）；`npm run build`/`cargo build -p app-linux`
（未重建、未做宿主探针）；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；真实
GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、`cad-ui-core`/`cad-domain` 库测试与门禁；不能
推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN
记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数保持 **163**）；`.ymodel` minor
保持 **97**。

边界：仅提示文案/内部说明更新（`draw.kind.mateflip.hint`、`mechanical.pending.assembly`、
`assembly.mates.hint`、`assembly.mates.selection_hint`、`assembly.item.more_mates`、AGENTS.md 装配
句）；无代码/命令/持久化变化；`draw.kind.mateflip.hint` 变长（`ui-copy-clean-batch10.test.ts` 仅检
非空/DEV 词，不检长度）；历史验证文档未改。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/
`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent`
远端发布。
