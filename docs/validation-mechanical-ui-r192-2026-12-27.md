# 机械设计域 UI / 能力复刻第 192 轮验收（2026-12-27）

本轮 1 条 lane（`featureopsrealkernel`，真实 solidcore 内核：特征历史 `FEATURESUPPRESS`/`UNSUPPRESS`/`ROLLBACK`/`ROLLFORWARD`/`FEATUREDELETE`/`FEATUREREORDER` 端到端体积/历史/undo/快照测试；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `e9caf305b` | **真实内核特征历史操作契约测试**（lane `featureopsrealkernel`，4 文件，未改 src）：新 `crates/cad-cli-tools/tests/solid_feature_ops.rs` 764 行 8 项 + `tests/common/solid_feature_ops_helpers.rs` 619 行 + `tests/common/mod.rs` 注册 + 验证文档。fixture：40×30×20 base（24000）+ 盲切 8（24000−200π）+ 第二刀 r=4 depth 5（24000−280π）。**实际语义（与任务预期不同、未改期望迁就）**：① `FEATURESUPPRESS 1` 是显示/树操作，不重建几何：body 透明度 `Explicit(0.0)`、行 `suppressed=true`、`live_feature_history` 过滤后续行，存储 B-rep 不变、体积仍 24000−200π（≠24000）；revision+1/undo+1；undo 恢复 ByLayer/标志、体积不变；`FEATUREUNSUPPRESS 1` 恢复 ByLayer、体积不变；重复 unsuppress 为 `feature.suppress_unchanged` no-op；② `ROLLBACK 1` 在 base+cut 链被拒 `feature.rollback_tail`（marker 须严格早于最后一行）；用 `ROLLBACK 0` → 仅基体 24000、历史 2 行保留、marker=[{body,0}]；`ROLLFORWARD` → 24000−200π、marker 清空；各 revision/undo +1；快照重开保留 marker 与 24000，重开后 ROLLFORWARD 恢复 24000−200π；③ `FEATUREDELETE 1`：删 cut 行、历史仅 base、体积 24000；undo 恢复删除前 B-rep（24000−200π）但历史行不恢复；④ `FEATUREREORDER 2 1`：交换两非 base 行 order/inputs（[1].order=2 inputs=first value=8，[2].order=1 inputs=second value=5），单壳/kernel_record、体积 24000−280π；undo 恢复 B-rep 但保留交换；`FEATUREREORDER 1 2` 换回；⑤ 快照：SUPPRESS 1 / ROLLBACK 0 各自 snapshot/install 后历史/标志/隐藏/体积保持，重开后 UNSUPPRESS/ROLLFORWARD 真实内核成功；⑥ 非法（SUPPRESS/UNSUPPRESS 99、DELETE 99、REORDER 0 1、REORDER 1 9、ROLLBACK 9、ROLLBACK 1 tail、无 marker ROLLFORWARD）对应 `feature.*` 码全部零写入；`REORDER 1 1` 为 `feature.reorder_unchanged` 成功 no-op。 |
| （fix 提交） | 主控修复：`assert_history_step` 中 `Revision(before_revision.0 + u64::from(delta))`（Revision 内 u64；原 `u32` 编译错）；`cargo fmt --all`（`solid_feature_ops.rs` import 排序）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r192-featureopsrealkernel.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 无新增控件/命令；真实内核下确认了特征历史各操作的实际行为：抑制/解除抑制目前是显示与树过滤
  （隐藏实体/过滤下游行，几何不变）；回滚 `ROLLBACK 0` 只重算基体、`ROLLFORWARD` 恢复整链；删除切除
  行移除其几何（撤销只恢复几何、不恢复历史行）；重排两刀顺序交换历史顺序并保持各自切除；这些状态
  保存/重开保持且重开后仍可继续解除抑制/前进（真实内核）。若产品需要“抑制特征即从几何中移除”，
  需另开实现（当前文档化边界）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-cli-tools --all-targets --locked              PASS
cargo test -p cad-cli-tools --test solid_feature_ops --locked     PASS 8 passed（修复后）
cargo test -p cad-cli-tools --test solid_feature_edit_cut --test solid_blind_cut_rebuild --locked PASS 5 + 5 passed
cargo test -p cad-app --lib --locked                              PASS 5212 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1579 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11028 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7415 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的真实 solidcore 内核集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 199 → **200**）；`.ymodel` minor 保持 **97**。

边界：本轮只加测试未改 src；**抑制/解除抑制是显示/树操作（只隐藏 body 透明度与过滤 live 历史，B-rep 不变），不是几何重算**——与任务简报预期的“抑制即体积回退”不同，按实际实现记录；`ROLLBACK` 的 marker 必须严格早于最后一行（`ROLLBACK 1` 报 `feature.rollback_tail`，`ROLLBACK 0` 可用）；`FEATUREREORDER` 交换相同 order 是 `reorder_unchanged` no-op；undo 只恢复 B-rep/显示，不恢复特征历史行/交换；REORDER 测试用两条不相交切除（体积交换不变），未测非交换顺序（shell+cut 组合）；真实内核测试为同进程 `install_snapshot`（非跨进程 `.ymodel` 文件往返）；新增 `tests/common` 模块供 cli-tools 集成测试共享（`#![allow(dead_code)]`，被所有 `mod common;` 测试编译）；文件 `solid_feature_ops_helpers.rs` 619 行、`solid_feature_ops.rs` 764 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
