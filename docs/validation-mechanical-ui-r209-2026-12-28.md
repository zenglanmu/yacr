# 机械设计域 UI / 能力复刻第 209 轮验收（2026-12-28）

本轮 1 条 lane（`bomsetcolumns` 后续，`bomsetsclear`：`BOMSET` 两段式清除额外列 + 面板空值清除；最初计划的纸面 `CENTERMARK` 因发现命令名已被 `ExtendedCommandId::CenterMark`（选中圆/弧圆心标记）占用而放弃，未新增命令 ID；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `4904262c5`） | **BOMSET 两段式清除额外列**（8 文件）：`drawtitle_argument.rs`（818 行）：`parse_bomset_argument` 两段 `<item> <KEY>`（KEY 符合额外列键形状）→ value `""`；`1 QTY`/`1 PART`/空字段两段仍 `drawing.bom_argument`；`1 BAD-KEY` 两段 `drawing.bom_field`；缺段文案 `<KEY> [<value>]`；host 未改（已定义列空值 `row.values.remove`）；前端 `bom.ts`（199 行）空/纯空白值 → `BOMSET <item> <KEY>`（两段式清除），非空三段式不变；`BomPanel.tsx` 仅注释；无 BOMSET 前端语法镜像；`AGENTS.md` BOMSET 句补两段式清除；无 schema/minor/命令 ID/i18n 新键；测试：ui-core `bom_arguments.rs`（190 行）`1 MATERIAL` 接受矩阵/新拒绝用例/文案/管线 `typed_command_argument("BOMSET 1 MATERIAL")`/尾空格 trim 断言；前端 `drawing-domain.test.ts` 空值断言更新 + 新 `bom-clear.test.ts` 53 行 4 项（helper 空值/非空/非法 + BomPanel 源扫描）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r209-bomsetclear.md`；本轮无布局/命令 ID 变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- BOM 额外列值可以在 BOM 面板里留空清除，也可以在命令行写两段式 `BOMSET <item> <KEY>`（如
  `BOMSET 1 MATERIAL`）清除该格覆盖；带值的三段式 `BOMSET <item> <KEY> <value>`、`QTY`/`PART`
  行为不变；`QTY`/`PART` 两段仍报缺值错误；非法键名仍报字段错误。表格重绘、撤销纸面几何语义不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked     PASS
cargo test -p cad-ui-core --lib bom --locked                      PASS 9 passed
cargo test -p cad-app --lib bom --locked                          PASS 48 passed
cargo test -p cad-app --lib --locked                              PASS 5299 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1583 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6622 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11036 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7439 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 10-crate clippy/fmt、库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 216 → **217**）；`.ymodel` minor 保持 **97**。

边界：本轮最初计划的新纸面 `CENTERMARK` 命令未实施——`CENTERMARK`/`CENTERLINE` 已作为扩展命令存在（选中几何中心标记/中线），未重复添加选择子；前端命令栏键入 `BOMSET ...` 仍因 `ARGUMENT_COMMANDS` 无 `BOMSET` 行被本地准入拒绝（BOM 面板直发 invoke 正常；本轮未新增前端语法，后续补齐时需同步 ARGUMENT_COMMANDS 键列表/246 计数与三个精确列表测试）；管线 `typed_command_argument` 会 `trim_end()`：`BOMSET 1 QTY `（空值）变成两段 → `bom_argument`，直接解析仍 `bom_quantity`（空值三段 trim 边界）；两段式 `1 BAD-KEY` 为 `drawing.bom_field`；列存在/派生仍由 host 判定；前端 key 正则比 Rust/host 更严（要求首字符大写字母，既有差异）；BOM 行值写入仍不进 undo（仅纸面几何 undo）；`drawtitle_argument.rs` 818 行、`bom.ts` 199 行、`BomPanel.tsx` 659 行、`bom_arguments.rs` 190 行、`bom-clear.test.ts` 53 行；`command_payload.rs` 999 行、`command_id/extended.rs` 1000 行、`command_id/ids.rs` 999 行、`app_drawing_detail.rs` 995 行、`mechanical-hole.test.ts` 996 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
