# 机械设计域 UI / 能力复刻第 240 轮验收（2026-12-28）

本轮 1 条 lane（`interferencemulti`，Rust：`INTERFERENCECHECK` 支持 2–8 个选中体两两检查，最多 4 对精确布尔；worktree 隔离，完成后清理），主控合并、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `bdf207e92`） | **多体 INTERFERENCECHECK**（9 文件）：`app_interference.rs` 619 行（常量 8/4、`PairContext`、`check_interference_pair`、主函数 2..=8、逐行 bounds、逐对 AABB/exact/budget/pair_budget）；新 `interference_multi.rs` 391 行 5 项 fake modeler 测试；`cad-cli-tools/interference_check.rs` 333 行新增真实 solidcore 三体测试（500/300 体积、A-C 分离）；i18n hint 文案 1 条（键数不变 11097）；`AGENTS.md`。 |
| 主控 fmt | `cargo fmt --all` 格式化 `interference_multi.rs`/`interference_check.rs`；lane 验证文档追加修正节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r240-interferencemulti.md`；本轮无前端/布局变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- `INTERFERENCECHECK` 现在可一次选中 **2–8 个**整实体/网格做两两干涉检查（此前仅支持恰好两个）：先为
  每个选中体报告包围盒，再逐对检查——AABB 不相交的对报告“分离，不会干涉”；重叠对在两者都是精确闭合
  实体时计算精确布尔交集体积/表面积/形心（每条命令最多 4 个精确对；之后的重叠对给出候选并说明精确
  相交预算已用完，可用更小选择重跑）；网格/非闭合/无内核载体按既有原因报告候选，不伪造体积；命令只读，
  不改图纸/修订/撤销。恰好选两个时行为和提示与之前完全一致。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-cli-tools --all-targets --locked     PASS
cargo test -p cad-app --lib interference --locked                  PASS 18 passed
cargo test -p cad-cli-tools --test interference_check --locked     PASS 3 passed（真实 solidcore）
cargo test -p cad-cli-tools --locked                               PASS 全部测试二进制（41 个 test result: ok）
cargo test -p cad-app --lib --locked                               PASS 5408 passed / 0 failed / 3 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6761 passed / 0 failed（含 tsc）
python3 scripts/check-i18n.py                                      PASS 11097 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7488 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 `cad-ui-core --lib` 1612 / `cad-host` 744 等基线）；`npm run build`（本轮无前端运行时代码改动，上一轮已构建）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/真实内核测试（cad-cli-tools 用真实 solidcore）、10-crate clippy、fmt、门禁与前端测试（含 tsc）；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控修正节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 244 → **245**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：上限 8 个选中实体与 4 对精确布尔为显式预算；预算只计真正进入精确布尔尝试的对（mesh/非闭合/无 modeler/kernel_busy/pair_budget 不消耗）；同步内核 carve-out 说明更新（最多 4 次布尔+质量积分，仍同步命令线程、`|| false` 取消探针）；两体消息/行为逐字保持；`interference.selection`/payload/多体 `same_entity` 文案与新增 `interference.pair_budget` 已记录；真实三体体积 500.000000/300.000000 测试通过；`app_interference.rs` 619 行、`interference_multi.rs` 391 行、`interference_check.rs` 333 行、`cad-app/src/tests/drawing/interference.rs` 798 行；`app_drawing_detail.rs` 998 行、`argument-commands.ts` 999 行未动；无渲染/像素验证。
