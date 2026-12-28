# 机械设计域 UI / 能力复刻第 258 轮验收（2026-12-28）

本轮 1 条 lane（`interferenceauto`，Rust + 前端 gating + i18n hint：`INTERFERENCECHECK` 空选择自动检查模型空间所有顶层体/网格；worktree 隔离，完成后清理），主控合并、补前端可用性 gating/测试 fixture 布局并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `a4cc7d742`） | **INTERFERENCECHECK 自动收集**（8 文件）：`app_interference.rs` 619→654 行空选择收集 Model 空间顶层 `Body3d`/`Mesh`（id 升序，不做 layer 过滤，排除 Paper/非体），走同一 2..=8 校验与既有逐体/逐对/预算流程；显式选择规则/消息/顺序不变；假 modeler `interference_multi.rs` 604 行新增 auto 两个测试；真实 solidcore 三盒零选择测试 `interference_check.rs` 477 行；`interference.rs` 803 行旧空选拒绝测试更新；i18n hint 更新（键数不变）；`AGENTS.md`。 |
| 主控修复 | 前端 `gating-selection.ts` `INTERFERENCECHECK` count 2→0（否则空选在 UI 仍不可用）；`mechanical-domain.test.ts` 加 count 0 断言并 import `SELECTION_REQUIREMENTS`；两个新 fake 测试 builder 补 `LayoutId(1)` Sheet1（原测试插入 Paper Mesh 导致数据库校验 `entity EntityId(40) references missing layout LayoutId(1)`）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r258-interferenceauto.md`；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 干涉检查不再要求先手动选择两个以上体：没有选择时直接运行 `INTERFERENCECHECK`（ribbon/菜单/命令行）会检查
  当前文档模型空间所有顶层体与网格，按实体 id 升序报告包围盒与两两干涉结果（仍限制 2–8 个，重叠对最多 4 对
  精确求交，其余给出 `interference.candidate`/`interference.pair_budget`）；显式选择 2–8 个时行为与提示完全不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-cli-tools --all-targets --locked     PASS
cargo test -p cad-app --lib interference --locked                  PASS 20 passed
cargo test -p cad-cli-tools --test interference_check --locked     PASS 4 passed
cargo test -p cad-app --lib --locked                               PASS 5479 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1614 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6763 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11105 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7500 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控修正节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 260 → **261**）；`.ymodel` minor 保持 **98**；无 schema 变更。

边界：自动收集不做图层可见性过滤（隐藏层中的体/网格也会参与，与显式选择一致；隐藏体使自动数量 >8 时按 `interference.selection` 拒绝）；自动收集仅含 `SpaceId::Model` 的顶层 `Body3d`/`Mesh`（不收集 Paper/块成员/线/圆等）；`VIEW_*`/`SECTION_*`/`DETAIL_*` 副本当前只写线/圆等，不写体/网格，若未来复制层写体/网格会按“模型空间所有顶层体/网格”被自动收集（未做层名过滤）；空选择先取文档再数量校验（空选+无效文档先报文档错误）；显式选择 1 或 9 仍按原数量错误；前端 gating 为 count 0，数量上限/类型校验完全由宿主负责；`app_interference.rs` 654 行、`interference_multi.rs` 604 行、`interference.rs` 803 行、`interference_check.rs` 477 行；无渲染/像素验证。
