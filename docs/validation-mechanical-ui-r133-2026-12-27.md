# 机械设计域 UI / 能力复刻第 133 轮验收（2026-12-27）

本轮 1 条 lane（`pendingcopy`，i18n + 前端文案测试；worktree 隔离，完成后清理），主控合并、验收。
本轮为“陈旧用户文案清理”轮：无 Rust/命令/逻辑改动（组件源码不改），只改 i18n 文案与测试，
并同步 AGENTS.md 中过时的配合类型描述。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `28c3ebc85` | **停用陈旧 pending 文案**（lane `pendingcopy`，6 文件）：`mechanical.pending.drawing` → zh“工程图操作需要一张活动图纸：先用 MAKEDRAWING 创建图纸。”/en "Drawing commands need an active sheet: create one with MAKEDRAWING first."（`ribbon.ts:59` `NO_DRAWING` 只声明未使用，实际不渲染）；`assembly.mates.pending` → zh“相切配合支持平面与圆柱面、圆锥面或球面，以及两个圆柱面、圆柱面与球面、圆锥面与球面、两个球面；同轴心配合支持两条轴线、轴线与球心或两个球心对齐。”/en 对应（按 `mate_tangent.rs`/`mate_tangent_cone.rs`/`assembly_mate.rs` 实际支持：平面–柱/锥/球、柱–柱、柱–球、锥–球、球–球；锥–锥/锥–柱不支持未提及；同轴心 轴–轴/轴–球心/球心–球心；`MateList.tsx` 仅 `PENDING_MATE_KINDS.length>0` 时渲染，当前为空不渲染）；删除 8 个无引用陈旧 pending 键：`mechanical.pending.configurations`、`drawing.pending.{projected_view,smart_dimension,model_items,bom,weld_symbol,properties}`、`assembly.pending.more_mates`（删除前 grep src 0 引用、crates 除 i18n 0 引用、仅 batch4/batch9 测试引用；删除后全量 grep 0 命中；两目录一致，总数 11006→10998）；同步 `ui-copy-clean-batch4.test.ts`（`drawing.*` 9→3、`KEYS.length` 35→29、删除旧 pending 断言）、`ui-copy-clean-batch9.test.ts`（KEYS 118→116、旧断言改为新文案断言，两键仍在 KEYS 中做 DEV 检查）；新 `pending-copy.test.ts` 5 项（键集一致+总键数 10998、两键 zh/en 精确文案+DEV 词检查、源码仍引用两键、8 删键目录不存在且 src/test 全量 0 引用）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r133-pendingcopy.md`；另同步 AGENTS.md 配合类型句（九种已实现配合）。本轮无界面布局/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- “尚未支持/没有工程图模型/相切配合仅限圆柱面与平面”等陈旧提示不再出现：相关提示改为当前真实的
  操作前提与相切/同轴心支持范围；无引用的旧提示文案从语言目录中移除。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
(cd apps/desktop-ui && node --test test/pending-copy.test.ts test/ui-copy-clean-batch4.test.ts test/ui-copy-clean-batch9.test.ts) PASS 18 passed
(cd apps/desktop-ui && npm test)                                  PASS 6557 passed / 0 failed（含 tsc）
python3 scripts/check-i18n.py                                     PASS 10998 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7338 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：Rust 测试/clippy（本轮无 Rust/宿主改动）；`npm run build` / `cargo build -p app-linux`
（仅 i18n 文本与测试变化，未重建；前端 tsc 由 `npm test` 覆盖）；`cargo test --workspace --locked`；
web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）与门禁；不能推广为真实 GPU、真机、物理输入或
其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名
（新命令 ID 计数保持 **33/100**；能力计数保持 **147**）；`.ymodel` minor 保持 **97**。

边界：两条更新后的键仍因源码字符串引用保留（实际当前不渲染：`NO_DRAWING` 未使用、
`PENDING_MATE_KINDS` 为空）；组件源码注释（如 `ribbon.ts` 的 “no drawing/sheet model” 旧注释）未改；
历史 `docs/validation-*.md` 中的旧键文字保留。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/
`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在
`yacr-ai-agent` 远端发布。
