# 机械设计域 UI / 能力复刻第 191 轮验收（2026-12-27）

本轮 1 条 lane（`balloonleader`，Rust 语法/payload/宿主 + 前端符号面板/语法/i18n：`BALLOON ... [LEADER <tx> <ty>]` 可选序号引线；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `65acc05ee`） | **BALLOON 可选引线**（lane `balloonleader`，21 文件）：Rust 语法 `symbols_argument.rs`（3 token 旧形式逐字保持；6 token LEADER 大小写不敏感+tx/ty 有限；错误 `drawing.balloon_argument: BALLOON takes <item> <x> <y> [LEADER <tx> <ty>]; got {text}`）；`BalloonInput.leader: Option<[f64;2]>`；host `app_drawing_symbols.rs`（800 行）：校验顺序 x/y→leader 有限（`drawing.symbol_position`）→ target 中心距离≤1e-9 拒绝（`target must differ from the balloon centre`）→ target 恰在圆周拒绝（`...from the balloon rim`）→ item/layout/layer 0，全部零写入；几何 `rim=center+5·unit`、LINE rim→target order 811、两段 V 箭头（target ±15°、腿长 3.0）order 812/813（同 DRAWNOTE 规则，常量本文件复制未改 note 模块）；有 leader 5 实体（circle810/text810/leader811/arrow812/arrow813）同事务/一步 undo；无 leader 2 实体/order 810/诊断逐字旧行为；有 leader 诊断 `drawing.balloon_created` 含 `with a leader line and V arrow to (tx , ty)`；无新诊断码/命令 ID/schema/minor/插件/依赖；前端 `symbols.ts` `balloonCommand(item,x,y,leaderX='',leaderY='')`（两者空→旧 3 token；两者有限→` LEADER <tx> <ty>`；仅一/非法→null）；`SymbolsPanel.tsx` 两个可选输入（空=无引线；非法复用 `drawing.symbols.invalid`）；`argument-extras-grammar.ts` BALLOON 接受可选 LEADER；i18n 新 2 键 `drawing.symbols.balloon_leader_x`/`_y`（11026→**11028**）；`pending-copy.test.ts` TOTAL_KEYS 11028 与既有目录总数断言同步；测试新 `balloon_leader.rs` 310 行 4 项（无 leader 精确旧行为/有 leader 5 实体+几何+undo/非有限+重合+圆周目标零写入/共存与 undo）+ `cad-ui-core` `drawing_symbol_arguments.rs` 语法同步 + 前端面板/语法/文案测试同步。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r191-balloonleader.md`；本轮无布局/命令 ID 变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 图纸“零件序号”（`BALLOON`）可选带引线：`BALLOON <item> <x> <y> LEADER <tx> <ty>` —— 从序号圆圈边缘
  （半径 5mm）拉一条引线到目标点，并在目标点画 V 形箭头；同一事务/一步撤销；序号与引线都在纸张
  空间 layer 0；无引线时与旧行为完全一致；目标点不能与序号圆心重合或恰好落在圆周（拒绝并零写入）；
  符号面板新增“引线目标 X/Y”两个可选输入（留空=无引线，非法本地提示）；输入行/中英文提示同步。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked     PASS
cargo test -p cad-app --lib balloon --locked                      PASS 5 passed
cargo test -p cad-app --lib symbol --locked                       PASS 22 passed
cargo test -p cad-ui-core --lib balloon --locked                  PASS 1 passed
cargo test -p cad-ui-core --lib symbol --locked                   PASS 15 passed
cargo test -p cad-app --lib --locked                              PASS 5212 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1579 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6610 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11028 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7413 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 10-crate clippy/fmt、库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 198 → **199**）；`.ymodel` minor 保持 **97**。

边界：leader 是静态纸张 LINE + V 箭头（无关联 BOM 链接、无箭头填充/样式选项）；箭头几何常量（±15°、腿长 3.0）与 DRAWNOTE 同规则但在 `app_drawing_symbols.rs` 复制；两条防御规则（目标与中心重合/恰好落在圆周）拒绝 `drawing.symbol_position`；有 leader 的 `drawing.balloon_created` 文案含 leader 描述（无 leader 旧文案逐字）；未单独新增保存/重开用例（三行普通纸张 LINE 走既有持久化路径）；`app_drawing_symbols.rs` 800 行；`command_id/ids.rs` 仍 1000 行（同行注释更新）；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
