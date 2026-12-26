# 机械设计域 UI / 能力复刻第 137 轮验收（2026-12-27）

本轮 1 条 lane（`doccleanup`，可读性/死文案清理；worktree 隔离，完成后清理），主控合并、验收。
本轮无新能力、无行为变化：仅陈旧文档/死常量/随之无引用的 i18n 键与测试同步。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `1230bd673` | **陈旧文档/死文案清理**（lane `doccleanup`，8 文件）：`crates/cad-app/src/app_hole.rs` 模块 doc 旧 “9 个公制粗牙” 清单 → 20 个 ISO 公制粗牙/细牙标准名（9 个裸 `M<d>` 粗牙 + 11 个 `M<d>x<pitch>` 细牙，`app_hole/thread.rs` `METRIC_THREADS` 唯一来源；仅模块 doc）；`ribbon.ts` 删除 0 引用的 `const NO_DRAWING = 'mechanical.pending.drawing'` 与陈旧 “no drawing/sheet model” 注释（`NO_ASSEMBLY` 保留）；`mechanical.pending.drawing` 两目录 i18n 键随之无引用删除（10998→10997，键集一致；`assembly.mates.pending` 保留）；`mate-types.ts` 顶部过时注释（“cylinder/plane-only tangent” 等）更新为当前事实；`pending-copy.test.ts` 重写（`TOTAL_KEYS` 10997、`UPDATED` 仅 `assembly.mates.pending` 精确 zh/en + DEV 检查、`DELETED` 8→9 键含 `mechanical.pending.drawing`、源码引用断言仅 `MateList.tsx`、src/test 0 引用检查）；`ui-copy-clean-batch9.test.ts` `KEYS` 116→115 移除该键 6 条正则断言；无 Rust 逻辑/命令/前端行为变化。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r137-doccleanup.md`；本轮无界面/命令变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 无可见功能变化：仅移除不可达/陈旧文案与内部注释（`mechanical.pending.drawing` 已不再渲染；孔螺纹
  规格说明与相切支持注释与当前 20 个标准名和相切支持范围一致）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app --lib --locked                             PASS
cargo test -p cad-app --lib hole_thread --locked                  PASS 18 passed
(cd apps/desktop-ui && node --test test/pending-copy.test.ts test/ui-copy-clean-batch9.test.ts) PASS 12 passed
(cd apps/desktop-ui && npm test)                                  PASS 6557 passed / 0 failed（含 tsc）
python3 scripts/check-i18n.py                                     PASS 10997 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7341 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：Rust 全量测试/clippy/fmt（仅 `.rs` 模块文档一行改动，`cargo check -p cad-app --lib` 通过）；
`npm run build` / `cargo build -p app-linux`（未重建；本轮无行为改动）；`cargo test --workspace --locked`；
web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、`cargo check`/定向测试与门禁；不能推广为真实
GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。
本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数保持 **150**）；`.ymodel` minor 保持 **97**。

边界：`ribbon.ts` 另有 `mechanical.pending.assembly` 的陈旧注释与 `mechanical.pending.material` 键保留
（不在本轮范围）；历史验证文档中的旧键/计数为历史记录未改。`plugins/ai-agent` 本地提交（`7972997`/
`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在
`yacr-ai-agent` 远端发布。
