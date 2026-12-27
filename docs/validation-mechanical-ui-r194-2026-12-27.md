# 机械设计域 UI / 能力复刻第 194 轮验收（2026-12-27）

本轮 1 条 lane（`geotolleader`，Rust 语法/payload/宿主 + 前端符号面板/语法/i18n：`GEOMTOL ... [LEADER <tx> <ty>] <text>` 可选形位公差框引线；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `808181ca1`） | **GEOMTOL 可选引线**（lane `geotolleader`，21 文件）：Rust 语法 `symbols_argument.rs`：仅当文本首 token（tokens[3]）大小写不敏感 `LEADER`、tokens[4]/[5] 有限 f64、tokens[6..] 非空时 `leader: Some([tx,ty])`、`text=tokens[6..].join(" ")`；否则整段回退旧文本规则（`leader: None`，保留原内部空格）；`10 20 LEADER foo`/`10 20 LEADER NaN 220`/`10 20 LEADER 80 220`（无剩余文本）为旧自由文本；缺 x/y → `drawing.geomtol_argument: GEOMTOL takes <x> <y> [LEADER <tx> <ty>] <text>; got ...`、缺文本 → `drawing.geomtol_text`、x/y 非有限 → `drawing.symbol_position`；`GeomTolInput.leader: Option<[f64;2]>`（全仓构造点同步）；`command_id/ids.rs` 1000→999 行注释更新；host `app_drawing_symbols.rs`（891→968 行）：order 831/832/833（避开 811-813/821-823/890/900-940/≥1000）；框沿用 `width=max(chars*2.4,4)`、`half_h=2.5`，射线框边 `reach=min(half_w/|ux|, half_h/|uy|)`；复用 `push_leader`（LINE rim→target + 两段 ±15° 腿长 3.0）；拒绝（零写入，`drawing.symbol_position`）：leader 非有限、中心重合、恰在框边；框内非中心/非边目标接受并从远侧框边起线（示例 center (60,200)、target (100,220)、文本 `0.1 A` → rim=(65,202.5)）；无 leader 旧行为逐字保持（5 实体/810/旧诊断/一步 undo）；有 leader 8 实体 order 810×5+831+832+833，诊断含 `with a leader line and V arrow to (tx , ty)`；同事务一步 undo；无 schema/minor/命令 ID 新 ID/插件/依赖/新诊断码；前端 `symbols.ts` `geomTolCommand(x,y,text,leaderX='',leaderY='')`（空→旧输出；双有限→`GEOMTOL x y LEADER tx ty text`；单边/非法/非有限→null）；`SymbolsPanel.tsx` state `geoTolGuideX/Y` + 两输入（非法复用 `drawing.symbols.invalid`）；`argument-extras-grammar.ts` `isGeomTolArgument` 同规则回退；i18n 新 2 键 `drawing.symbols.geomtol_leader_x`/`geomtol_leader_y`（11030→**11032**）；`pending-copy.test.ts` TOTAL_KEYS 11032 与 `detail-ellipse-panel`/`detail-scale` 断言同步；新 `geomtol_leader.rs` 391 行 5 项（无 leader 旧行为逐字/有 leader 8 实体+rim+箭头+诊断+一步 undo/框内目标远侧起点/非有限+中心+框边（右中点、上中点、角点）拒绝零写入/带与不带共存 order 不冲突）+ `cad-ui-core` geomtol 语法矩阵 + 既有 `symbols.rs` 构造 `leader: None` + 前端 helper/面板/语法/文案测试同步。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r194-geotolleader.md`；本轮无布局/命令 ID 变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 图纸“形位公差框”（`GEOMTOL`）可选带引线：`GEOMTOL <x> <y> LEADER <tx> <ty> <text>` —— 从公差框
  边缘（宽度由文字长度决定，高 5mm）拉引线到目标点，并在目标点画 V 形箭头；同一事务/一步撤销；
  无引线（含文本以 `LEADER` 开头但后跟非数字时）与旧行为完全一致；目标点不能与框中心重合或恰好
  落在框边（拒绝零写入）；面板新增“引线目标 X/Y”两个可选输入（留空=无引线，非法本地提示）；
  中英文提示同步。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked     PASS
cargo test -p cad-app --lib geomtol --locked                      PASS 6 passed
cargo test -p cad-app --lib symbol --locked                       PASS 22 passed
cargo test -p cad-ui-core --lib geomtol --locked                  PASS 1 passed
cargo test -p cad-ui-core --lib symbol --locked                   PASS 15 passed
cargo test -p cad-app --lib --locked                              PASS 5221 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1579 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6612 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11032 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7417 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 10-crate clippy/fmt、库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 201 → **202**）；`.ymodel` minor 保持 **97**。

边界：`LEADER` 解析歧义按“LEADER + 两有限数 + 后续文本非空”才视为引线，否则整段按旧自由文本；引线形式文本经 join 归一化空白；leader 为静态纸张 LINE+V 箭头（无关联/样式选项；`HOLECALLOUT`/`SURFACEFINISH` 仍无 leader/箭头）；框内目标从远侧框边起线；两防御规则（中心重合/恰在框边）拒绝 `drawing.symbol_position`；有 leader 诊断文案替换旧片段（无 leader 旧文案逐字）；未单列保存/重开用例；`app_drawing_symbols.rs` 968 行、`command_id/ids.rs` 999 行、`command_payload.rs` 999 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
