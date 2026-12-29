# 机械设计域 UI / 能力复刻第 303 轮验收（2026-12-28）

本轮 1 条后端+解析+前端目录 lane：`balloonstack`（新增 `BALLOONSTACK` 成组/堆叠零件序号命令；后端几何/事务/诊断、ui-core 解析、前端 grammar/catalog/domain/Help/i18n、旧快照同步；SymbolsPanel UI 下一轮）；主控修复解析尾部错误码、clippy、同步插件子模块镜像并完成全量验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `feaa55480`（cherry-pick） | **BALLOONSTACK**（多文件）：新 `app_drawing_symbols_stack.rs` **199**（后端）；新 host `balloon_stack.rs` **791**（9 项）、ui-core `balloon_stack_arguments.rs` **238**（6 项）、前端 `mechanical-balloon-stack.test.ts` **125**（4 项）；解析/命令 ID/目录/域/i18n（+1 键 `draw.kind.balloonstack`，11128）/旧快照同步；`AGENTS.md`。 |
| 主控修复 | 解析器在 item 列表开始后遇非关键字/非数字尾部 token 按 `drawing.balloonstack_argument` 拒绝（首 item 仍 `drawing.balloon_item`）；`app_drawing_symbols_stack.rs` clippy `contains(&0)`；`plugins/ai-agent` 命令所有权镜像补 `BALLOONSTACK`（本地子模块 commit `f501bed`，未 push）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + lane 验证文档；Rust 定向/全量、10-crate clippy、fmt、前端测试/构建、门禁全部通过；无截图。 |

## 2. 本轮用户可见变化

- 工程图命令行新增 `BALLOONSTACK <x> <y> <item> [<item> ...] [DIRECTION UP|DOWN|LEFT|RIGHT] [SPACING <mm>] [SHAPE <shape>] [SIZE TIGHT|<mm>] [LEADER <tx> <ty> ...]`：一次在活动图纸放置 1–64 个堆叠零件序号，默认向上、气球边缘间隙 2 mm，支持 14 种形状、TIGHT/固定尺寸，可为每个气球按 items 顺序提供引线目标；每项按“半径和+间隙”沿方向排列；单事务/一步撤销，诊断 `drawing.balloon_stack_created`；旧 `BALLOON` 行为/文案不变。SymbolsPanel 的图形化入口下一轮补充，本轮命令行已可用。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app --all-targets --locked                                   PASS
cargo test -p cad-app --lib balloon_stack --locked                              PASS 9 passed
cargo test -p cad-app --lib balloon --locked                                    PASS 60 passed
cargo test -p cad-ui-core --lib balloon --locked                                PASS 13 passed
cargo test -p cad-app --lib --locked                                            PASS 5758 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                                        PASS 1674 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                                      PASS
(cd apps/desktop-ui && npm test)                                                PASS 6857 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                                           PASS
python3 scripts/check-i18n.py                                                   PASS 11128 keys, 2 catalogs
python3 scripts/check-file-size.py                                              PASS 7615 files, limit 1000
python3 scripts/check-file-naming.py                                            PASS
python3 scripts/check-command-docs.py                                           PASS 0 mismatches
python3 scripts/check-architecture.py                                           PASS 42 packages
```

未运行：其他 crate 全量；`cargo test --workspace --locked`；web/wasm 构建；其它平台交叉编译；host 重建/截图；真实 GPU、物理显示器、OS 键鼠验收 NOT RUN。插件子模块本地 commit `f501bed` 未 push（当前 origin/main 仍为 08e4f68）。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt、前端测试/构建、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮新增 1 个命令 ID（新命令 ID 计数 36→**37/100**；能力计数 309 → **310**：BALLOONSTACK 后端/命令行）；`.ymodel` minor 保持 **101**；i18n 键数 11127→**11128**（`draw.kind.balloonstack`）。

边界：`BALLOONSTACK` items 1..64 正整数（重复允许）；方向默认 UP、`SPACING` 默认 2.0（finite 0..1000，为气球边缘间隙）；`SHAPE` 14 种复用旧 `BalloonShape`、`SIZE` 同旧 BALLOON（TIGHT 按 item 位数；None/Underline 几何不变但 stack 间距按 `balloon_radius`、rim 按旧文本盒）；`LEADER` 若出现必须恰 `2*items.len()` 个有限数（每 item 顺序一对），LEADER 太近复用旧 `balloon_leader_rim` 的 `drawing.symbol_position`（文案含 BALLOON 字样）；实体顺序按 items（每项形状行再 leader 行）；layer0/Paper/z0/shape order 810/leader 811-813 沿用旧 helper；单事务/一步 undo/revision+1，失败零写入；诊断 `drawing.balloon_stack_created`；错误码 `drawing.balloonstack_payload`/`no_sheet`/`symbol_position`/`balloonstack_argument`/`balloon_item`/`balloonstack_spacing`/`balloon_size`/`missing_layer`；解析器 `u32::parse` 与旧 BALLOON 一样可能接受前导 `+`，前端 `/^[0-9]+$/` 拒绝（未扩大差异）；Help 条目未新增（无 ribbon/menu 新行，SymbolsPanel UI 下一轮；计数保持 180/explicit 38/candidates 142/visible 48/hidden 132）；`plugins/ai-agent` 命令所有权镜像本地 commit `f501bed` 未 push；`ids.rs` 恰好 1000 行；新文件 `app_drawing_symbols_stack.rs` 199、`balloon_stack.rs` 791、`balloon_stack_arguments.rs` 238、`mechanical-balloon-stack.test.ts` 125；本轮无截图。
