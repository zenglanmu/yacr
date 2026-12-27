# 机械设计域 UI / 能力复刻第 195 轮验收（2026-12-27）

本轮 1 条 lane（`surfacefinishleader`，Rust 语法/payload/宿主 + 前端符号面板/语法/i18n：`SURFACEFINISH ... [LEADER <tx> <ty>] <text>` 可选表面粗糙度引线；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `6ecb8e1e0`） | **SURFACEFINISH 可选引线**（lane `surfacefinishleader`，21 文件）：语法 `symbols_argument.rs`（同 GEOMTOL 回退：`LEADER`+两有限数+后续文本才生效，否则旧文本）；`SurfaceFinishInput.leader: Option<[f64;2]>`；`command_id/ids.rs` 998 行、`command_payload.rs` 仅变体 doc；host `app_drawing_symbols.rs`（997 行）：`SURFACE_LEADER_ORDER=841`、`SURFACE_ARROW_ORDER=842`（箭头 842/843）；anchor=underline tick 左端 `(x, y−1.2)`；LINE anchor→target + 两段 V 箭头（±15°、腿长 3.0）；校验前置零写入：leader 非有限（`SURFACEFINISH leader coordinates must be finite`）、target 与 anchor 距离 ≤1e-9（`SURFACEFINISH leader target must differ from the surface-finish anchor`）；有 leader 5 实体 text(810)/underline(810)/LINE(841)/两腿(842/843)，一步事务/一步 undo；诊断 `drawing.surfacefinish_created` 含 `with a leader line and V arrow to (tx , ty)`；无 leader 旧行为逐字保持（2 实体/810/旧诊断/undo）；无 schema/minor/命令 ID 新 ID/插件/依赖/新诊断码；前端 `symbols.ts` `surfaceFinishCommand(x,y,text,leaderX='',leaderY='')`；`SymbolsPanel.tsx` state `surfaceGuideX/Y`+两输入（复用 `drawing.symbols.invalid`）；`argument-extras-grammar.ts` 同回退；i18n 新 2 键 `drawing.symbols.surfacefinish_leader_x`/`_y`（11032→**11034**）；`pending-copy` 11034 及既有目录键数断言同步；新 `surfacefinish_leader.rs` 364 行 5 项（无 leader 旧行为逐字/有 leader 5 实体+anchor+V 箭头+诊断+一步 undo/anchor 与文本原点区别/NaN+inf+重合及 5e-10 拒绝零写入/带与不带共存+逐级 undo）+ `cad-ui-core` 语法矩阵 + 前端 helper/面板/语法/文案测试同步。 |
| （fix 提交） | 主控修复：`cargo fmt --all`（`drawing/mod.rs` 模块顺序）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r195-surfacefinishleader.md`；本轮无布局/命令 ID 变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 图纸“表面粗糙度”标注（`SURFACEFINISH`）可选带引线：`SURFACEFINISH <x> <y> LEADER <tx> <ty> <text>` ——
  从标注下划线 tick 左端（锚点 `(x, y−1.2)`）拉引线到目标点，并在目标点画 V 形箭头；同一事务/一步
  撤销；无引线（含文本以 `LEADER` 开头但后跟非数字/无剩余文本时）与旧行为完全一致；目标点不能与
  锚点重合（拒绝零写入）；面板新增“引线目标 X/Y”两个可选输入（留空=无引线，非法本地提示）；中英文
  提示同步。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked     PASS
cargo test -p cad-app --lib surfacefinish --locked                PASS 6 passed
cargo test -p cad-app --lib symbol --locked                       PASS 22 passed
cargo test -p cad-ui-core --lib surfacefinish --locked            PASS 1 passed
cargo test -p cad-ui-core --lib symbol --locked                   PASS 15 passed
cargo test -p cad-app --lib --locked                              PASS 5226 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1579 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6613 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11034 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7418 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 10-crate clippy/fmt、库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 202 → **203**）；`.ymodel` minor 保持 **97**。

边界：`LEADER` 解析歧义按“LEADER + 两有限数 + 后续文本非空”才视为引线，否则整段旧自由文本（`SURFACEFINISH 10 20 LEADER 80 220` 无尾文本按旧文本）；有 leader 文本经 join 归一化空白；引线起点为 underline 左端锚点（target 与 underline 右端重合未拒绝）；leader 为静态纸张 LINE+V 箭头（`HOLECALLOUT` 仍无 leader/箭头）；有 leader 诊断新文案（无 leader 旧文案逐字）；未单列保存/重开用例；`app_drawing_symbols.rs` 997 行、`command_id/ids.rs` 998 行、`command_payload.rs` 999 行（均接近上限）；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
