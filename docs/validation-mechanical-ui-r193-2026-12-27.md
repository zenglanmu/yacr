# 机械设计域 UI / 能力复刻第 193 轮验收（2026-12-27）

本轮 1 条 lane（`datumleader`，Rust 语法/payload/宿主 + 前端符号面板/语法/i18n：`DATUMFEATURE ... [LEADER <tx> <ty>]` 可选基准特征引线；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `907cff472` | **DATUMFEATURE 可选引线**（lane `datumleader`，21 文件）：Rust 语法 `symbols_argument.rs`（3 token 旧形式逐字保持；6 token LEADER 大小写不敏感+tx/ty 有限；错误 `drawing.datumfeature_argument: DATUMFEATURE takes <letter> <x> <y> [LEADER <tx> <ty>]; got {text}`）；`DatumFeatureInput.leader: Option<[f64;2]>`；host `app_drawing_symbols.rs`（891 行）：`DATUM_LEADER_ORDER=821`、`DATUM_ARROW_ORDER=822`；抽出共享 `push_leader` 供 BALLOON 与 DATUMFEATURE 共用（BALLOON 811-813/几何/顺序不变）；datum 6mm 方形框（半边长 3.0）：`unit=(target−center)/distance`、`reach=3/max(|ux|,|uy|)`、`rim=center+reach·unit`，LINE rim→target order 821 + 两段 V 箭头（±15°、腿长 3.0、tip target）order 822/823（layer 0 paper）；有 leader 8 实体（4 框线+letter+3 引线行），一步事务/一步 undo；诊断 `drawing.datumfeature_created` 含 `with a leader line and V arrow to (tx , ty)`；无 leader 旧行为逐字保持（5 实体/order 810/旧诊断/undo）；拒绝前置零写入（`drawing.symbol_position`：leader 非有限、target 与中心重合、target 恰在框边）；无新诊断码/命令 ID/schema/minor/插件/依赖；前端 `symbols.ts` `datumFeatureCommand(letter,x,y,leaderX='',leaderY='')`；`SymbolsPanel.tsx` datum 组两个可选输入；`argument-extras-grammar.ts` DATUMFEATURE 接受可选 LEADER；i18n 新 2 键 `drawing.symbols.datum_leader_x`/`datum_leader_y`（11028→**11030**）；`pending-copy.test.ts` TOTAL_KEYS 11030 与 `detail-ellipse-panel`/`detail-scale` 既有目录键数断言同步；测试新 `datum_leader.rs` 345 行 4 项（无 leader 旧行为逐字/有 leader 8 实体/框边起点 (63,201.5)/V 箭头/821-823/诊断/一步 undo/非有限+中心重合+框边（右边中点、上边中点、角点）拒绝零写入/带与不带 leader 共存）+ `cad-ui-core` `drawing_symbol_arguments.rs` datum 语法同步 + 前端测试同步。 |
| （fix 提交） | 主控修复：`SymbolsPanel.tsx` 的 `datumLeaderX/Y` 变量名含 `mLeader` 触发 `mleader-tool.test.ts` “MLEADER 归属列表”源扫描失败 → 改名 `datumGuideX/Y` 并同步 `drawing-symbols-panel.test.ts` 断言；clippy `explicit_auto_deref`（`line_points(*row)`→`line_points(row)`）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r193-datumleader.md`；本轮无布局/命令 ID 变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 图纸“基准特征符号”（`DATUMFEATURE`）可选带引线：`DATUMFEATURE <letter> <x> <y> LEADER <tx> <ty>` ——
  从 6mm 方形符号框边缘（按目标方向求射线与框边交点）拉引线到目标点，并在目标点画 V 形箭头；同一
  事务/一步撤销；无引线时与旧行为完全一致；目标点不能与符号中心重合或恰好落在框边（拒绝并零写入）；
  符号面板新增“引线目标 X/Y”两个可选输入（留空=无引线，非法本地提示）；中英文提示同步。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked     PASS
cargo test -p cad-app --lib datum --locked                        PASS 18 passed（修复后）
cargo test -p cad-app --lib symbol --locked                       PASS 22 passed
cargo test -p cad-ui-core --lib datum --locked                    PASS 5 passed
cargo test -p cad-ui-core --lib symbol --locked                   PASS 15 passed
cargo test -p cad-app --lib --locked                              PASS 5216 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1579 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6611 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11030 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7416 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 10-crate clippy/fmt、库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 200 → **201**）；`.ymodel` minor 保持 **97**。

边界：leader 为静态纸张 LINE+V 箭头（无关联/样式选项）；datum 引线起点为射线与方形框边交点（框内目标时从远侧框边出发，与 BALLOON 圆内目标处理一致）；两条防御规则（中心重合/恰在框边）拒绝 `drawing.symbol_position`；有 leader 诊断文案替换旧片段（无 leader 旧文案逐字）；未单独保存/重开用例（3 行普通纸张 LINE 走既有持久化路径）；`app_drawing_symbols.rs` 891 行；前端新输入复用 `drawing.symbols.invalid`；变量命名需避免与 `mleader` 源扫描冲突（`datumGuideX/Y`）；`command_id/ids.rs` 仍 1000 行、`command_payload.rs` 999 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
