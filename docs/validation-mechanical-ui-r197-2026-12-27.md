# 机械设计域 UI / 能力复刻第 197 轮验收（2026-12-27）

本轮 1 条 lane（`holecalloutleader`，Rust 语法/payload/宿主 + 前端符号面板/语法/i18n：`HOLECALLOUT ... [LEADER <tx> <ty>] <text>` 可选显式引线+V 箭头；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `9b1a797e0`） | **HOLECALLOUT 可选显式引线**（lane `holecalloutleader`，24 文件）：语法 `symbols_argument.rs`（同 GEOMTOL/SURFACEFINISH 回退：LEADER+两有限数+后续文本才生效，否则旧自由文本）；`HoleCalloutInput.leader: Option<[f64;2]>`；`command_id/ids.rs` 998 行/`command_payload.rs` 999 行注释；共享 leader 常量/`paper_line_at`/`push_leader` 抽到新 `app_drawing_symbols_leader.rs`（97 行，`lib.rs` 注册），`app_drawing_symbols.rs` 997→**966 行**（BALLOON/DATUMFEATURE/GEOMTOL/SURFACEFINISH 不变）；HOLECALLOUT：`HOLECALLOUT_LEADER_ORDER=851`、`HOLECALLOUT_ARROW_ORDER=852`（箭头 852/853）；引线起点=文本原点 `(x,y)`；有 leader 4 实体 text(810)+LINE(851)+2 V 箭头(852/853)，同事务/一步 undo；诊断 `drawing.holecallout_created` 新文案含 `leader line with V arrow to (tx , ty) at (x , y); associative hole links and symbol-library frames are NOT IMPLEMENTED`；拒绝前置零写入：leader 非有限（`HOLECALLOUT leader coordinates must be finite`）、target 与 `(x,y)` 距离 ≤1e-9（`HOLECALLOUT leader target must differ from the hole-callout text origin`）；无 leader 旧行为逐字保持（2 实体 text(810)+固定短 LINE `(x,y)→(x+12,y+8)` order 810、旧诊断完整文案、revision+1、一步 undo）；无 schema/minor/命令 ID 新 ID/插件/依赖/新诊断码；前端 `symbols.ts` `holeCalloutCommand(x,y,text,leaderX='',leaderY='')`；`SymbolsPanel.tsx` state `holeGuideX/Y`+两输入（复用 `drawing.symbols.invalid`）；`argument-extras-grammar.ts` 同回退；i18n 新 2 键 `drawing.symbols.holecallout_leader_x`/`_y` + `drawing.symbols.hint` 补五符号可选 leader（11034→**11036**）；`pending-copy` 11036 及既有目录键数断言同步；新 `holecallout_leader.rs` 351 行 4 项（无 leader 旧行为逐字/有 leader 4 实体+orders+起点+V 箭头+诊断+一步 undo/NaN+inf+重合及 5e-10 拒绝零写入/带与不带共存+逐级 undo）+ `cad-ui-core` 语法矩阵 + 旧 `symbols.rs` 构造 `leader: None` + 前端 helper/面板源扫描/语法回退/键集总数更新。 |
| （fix 提交） | 主控修复：`cargo fmt --all`（leader helper import 换行）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r197-holecalloutleader.md`；本轮无布局/命令 ID 变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 图纸“孔标注”（`HOLECALLOUT`）可选带显式引线：`HOLECALLOUT <x> <y> LEADER <tx> <ty> <text>` ——
  从标注文本原点拉引线到目标点，并在目标点画 V 形箭头；同一事务/一步撤销；无引线（含文本以
  `LEADER` 开头但后跟非数字/无剩余文本时）仍与旧行为完全一致（固定 12×8mm 短引线、无箭头）；
  目标点不能与文本原点重合（拒绝零写入）；面板新增“引线目标 X/Y”两个可选输入（留空=无引线，
  非法本地提示）；中英文提示同步（面板提示补五个符号可选引线说明）。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked     PASS
cargo test -p cad-app --lib holecallout --locked                  PASS 5 passed
cargo test -p cad-app --lib symbol --locked                       PASS 22 passed
cargo test -p cad-ui-core --lib holecallout --locked              PASS 1 passed
cargo test -p cad-ui-core --lib symbol --locked                   PASS 15 passed
cargo test -p cad-app --lib --locked                              PASS 5234 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1579 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6614 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11036 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7421 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 10-crate clippy/fmt、库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 204 → **205**）；`.ymodel` minor 保持 **97**。

边界：`LEADER` 解析歧义按“LEADER + 两有限数 + 后续文本非空”才视为引线，否则整段旧自由文本（`HOLECALLOUT 10 20 LEADER 80 220`/`LEADER NaN 220` 为旧文本）；有 leader 文本经 join 归一化空白；引线起点为文本原点（不是固定 12×8 短引线端点）；有 leader 诊断新文案（无 leader 旧文案逐字，含 arrowheads NOT IMPLEMENTED 仅无 leader 时成立）；无关联孔链接/符号库帧（诊断仍声明 NOT IMPLEMENTED）；未单列保存/重开用例；共享 leader helper 抽到 `app_drawing_symbols_leader.rs`（97 行），`app_drawing_symbols.rs` 966 行、`command_id/ids.rs` 998 行、`command_payload.rs` 999 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
