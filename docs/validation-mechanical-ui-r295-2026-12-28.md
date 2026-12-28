# 机械设计域 UI / 能力复刻第 295 轮验收（2026-12-28）

本轮 1 条后端+前端语法 lane：`centermarkslot`（`CENTERMARK SLOT CENTER|ENDS [ARM ...]` 支持选择直槽 4 个实体生成槽中心/端中心十字标记，模型/纸面/视图副本三路径；旧 CENTERMARK 路径逐字不变）；主控修复测试编译/断言并验证。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `5d58f801b`（cherry-pick） | **CENTERMARK SLOT**（21 文件）：`CenterMarkCommand` 增 `slot: Option<SlotCenterMode>`；新 `app_extended_edit4/center_slot.rs` **272**（槽判定/几何）；`insert_similarity_tolerance.rs` **371**、`paper_center.rs` **457** 支持 SLOT；`cad-ui-core/session/annot_arguments.rs` **503** 解析/拒绝原因；`command_payload/basic/m_insert_command.rs` **156**；前端 `argument-shared-grammar.ts` **764** 接受 SLOT；新 host `centermark_slot.rs` **934**（9 项）；`AGENTS.md`；i18n 仅更新 `draw.kind.centermark.hint` 值（11127）。 |
| 主控修复 | `centermark_slot.rs` 测试 `slot_entities` 闭包 `SpaceId` → `space.clone()`（E0507）；ui-core 断言 `typed_command_argument("CENTERMARK SLOT")` 为 `Some(("CENTERMARK","SLOT"))`（解析拒绝由后续 annot_argument 处理）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + lane 验证文档；Rust 测试/clippy/fmt/前端测试/构建/门禁全通过；无截图。 |

## 2. 本轮用户可见变化

- 工程图命令行现在支持 SolidWorks 风格的槽中心标记：先选择直槽的 2 条平行线 + 两端等半径半圆，执行 `CENTERMARK SLOT ENDS` 在两个圆弧中心生成十字标记，或 `CENTERMARK SLOT CENTER` 在槽中点生成标记；`ARM <distance>`/`<factor>x` 继续控制臂长（默认槽半径 10%）。模型空间、纸面、视图副本（可见副本）均可；旧 `CENTERMARK` 对圆/弧的行为不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                                   PASS
cargo check -p cad-ui-core --all-targets --locked                               PASS
cargo test -p cad-app --lib centermark --locked                                 PASS 32 passed
cargo test -p cad-ui-core --lib centermark --locked                             PASS 1 passed
cargo test -p cad-app --lib --locked                                            PASS 5687 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1662 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
(cd apps/desktop-ui && npm test)                                                PASS 6853 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                                           PASS
python3 scripts/check-i18n.py                                                   PASS 11127 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7598 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
```

未运行：其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、前端测试/构建、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 301 → **302**：CENTERMARK SLOT CENTER/ENDS）；`.ymodel` minor 保持 **101**；无 schema 变更；i18n 键数保持 11127（仅 hint 值更新）。

边界：SLOT 模式严格要求恰 4 实体（2 LINE+2 ARC）、弧半径相等且正、法向 |n.z|≈1、|sweep|≈π、圆心同 XY 平面 z 且不重合、LINE 平行于圆心连线/长度≈圆心距/端点无序匹配 c1±n*r 与 c2±n*r（容差 1e-9），否则 `centermark.slot_selection` 零写入；弧起始角/凸向未单独校验；SLOT 须首词，大小写不敏感；`CENTERMARK SLOT` 无子选项通过 typed_command_argument 得到 `("CENTERMARK","SLOT")`，在 annot_argument 阶段按 `centermark.argument` 拒绝零写入；`ENDS` 4 条 LINE（每中心十字），`CENTER` 2 条 LINE（槽中点十字）；臂长 None=10%r / Absolute / Factor；成功复用 `centermark.applied` 旧文案；副本先经 `transform.model_to_paper` 映射再判槽/生成、副本不动，隐藏/未映射/混合空间按旧 `centermark.paper_space`/`not_addressable`；无 `SLOT` 时不自动尝试槽检测，旧 CENTERMARK 路径逐字不变；`center_slot.rs` 272、`insert_similarity_tolerance.rs` 371、`paper_center.rs` 457、`centermark_slot.rs` 934、`tests/drawing/mod.rs` 780；本轮无截图。
