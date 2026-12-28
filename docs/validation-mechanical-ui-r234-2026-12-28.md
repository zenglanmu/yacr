# 机械设计域 UI / 能力复刻第 234 轮验收（2026-12-28）

本轮 1 条 lane（`mechanicalownership`，前端 + 测试 + 文档：把 BOM 行编辑、`THICKEN`、表格 CSV 导出 11 命令改为 mechanical 专属；worktree 隔离，完成后清理），主控先更新并推送子模块，再合并、验证、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `5a954f723`（主控） | 子模块 `plugins/ai-agent` 提交 `08e4f68`（`feat(ownership): mechanical owns BOM row edits, THICKEN and table CSV exports`，已推送 GitHub `b70ad82..08e4f68`）；父仓库 gitlink 更新。 |
| `0eedfee12`（cherry-pick lane `d955a8b7b`） | **前端机械域归属**（7 文件）：`command-domains.ts` 179 行 `MECHANICAL_COMMANDS` 加 `BOMINSERT`/`BOMCOPY`/`BOMMOVEUP`/`BOMMOVEDOWN`/`BOMSORT`/`BOMCLEAR`/`BOMRENUMBER`/`THICKEN`/`MATLISTEXPORT`/`SHEETLISTEXPORT`/`REVISIONTABLEEXPORT`（与子模块集合逐项相等：mechanical 83）；`command-domains.test.ts` 新增 11 命令机械专属矩阵（含选择器基名、null/undefined 域）；`mechanical-catalog.test.ts` NEW_OWNERS 8→11 与机械专属断言；`table-list-exports.test.ts`、`revision-table-export.test.ts` shared base→mechanical-only；`AGENTS.md` 更新。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r234-ownership.md`；本轮无 Rust/布局变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- BOM 行编辑命令（插入/复制/上移/下移/排序/清空/重编号）、`THICKEN`、材料/图纸/修订表 CSV 导出命令
  现在只在**机械设计**应用域可用（与其它机械命令一致）：在机械域命令行/面板照常工作；在 BIM、概念、
  CAD2D 域命令行补全、快捷键与唯一 IPC 入口按“命令不属于当前域”拒绝，不再作为通用命令出现。
  未配置应用域的调用与测试（`null`/`undefined`）保持历史行为；机械域文档内的相关按钮/面板不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)          PASS 6758 passed / 0 failed（含 tsc；较上轮 +1）
(cd apps/desktop-ui && npm run build)     PASS（含 build:plugins 重新生成插件 bundle）
python3 scripts/check-i18n.py             PASS 11091 keys, 2 catalogs
python3 scripts/check-file-size.py        PASS 7482 files, limit 1000
python3 scripts/check-file-naming.py      PASS
python3 scripts/check-command-docs.py     PASS 0 mismatches
python3 scripts/check-architecture.py     PASS 42 packages
python3 scripts/test-pre-push-submodules.py PASS 7 tests
git -C plugins/ai-agent status -sb        ## main...origin/main（08e4f68 已在 GitHub）
git submodule status                      ai-agent 08e4f68 / tch 42baabe（均在 origin/main）
```

未运行：Rust `cargo check`/`cargo test`/clippy/fmt（本轮无 Rust 改动，沿用上一轮 5382/1611 等基线）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主，UI 观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建（含插件 bundle 重新生成）、门禁、子模块 pre-push 契约测试与前端/子模块归属集合静态比对；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 239 → **240**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：本次仅改变命令的**应用域归属**（前端共享基座 → mechanical 专属），不改变命令语法/行为/面板；子模块 `plugins/ai-agent` 是归属镜像权威（commit `08e4f68` 已推 GitHub）；`plugins/tch` `42baabe` 已与远端同步无需推送；`.githooks/pre-push`（→ `scripts/pre-push-submodules.py`）已安装（`core.hooksPath=.githooks`），父仓库推送前自动推送被 gitlink 引用的两个子模块提交并复查可达性（fail-closed，`SKIP_SUBMODULE_PUSH_CHECK=1` 逃生口会警告）；工作树 lane 的子模块目录未初始化，验证在主仓库完成；`command-domains.ts` 179 行、`command-domains.test.ts` 270 行、`mechanical-catalog.test.ts` 170 行、`table-list-exports.test.ts` 156 行、`revision-table-export.test.ts` 133 行；`mechanical-help-center.test.ts` 989 行、`mechanical-hole.test.ts` 992 行、`argument-commands.ts` 999 行、`app_drawing_detail.rs` 998 行未动；无渲染/像素验证。
