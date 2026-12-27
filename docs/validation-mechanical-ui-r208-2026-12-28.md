# 机械设计域 UI / 能力复刻第 208 轮验收（2026-12-28）

本轮 1 条 lane（`bomsetcolumns`，Rust 语法/host：`BOMSET <item> <KEY> <value>` 接受额外列键，修复前端/面板已发送但语法拒绝的断点；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `2fda408a5` | **BOMSET 额外列键语法**：`drawtitle_argument.rs`（804 行）新增纯 `parse_bomset_argument`；field 大写；`QTY` 数值校验不变；`PART` 原样；其它符合 `1..=16` 的 `A-Z0-9_` 键形状（允许首字符数字/下划线）dispatch 给 host，是否已定义/derived/空值清除/128 字节文本由 host 判定；形状非法 `drawing.bom_field: expected QTY, PART or an extra column key, got {field}`；缺段文案加 `<item> <KEY> <value>`；host 未知字段文案改 `expected QTY, PART or a defined extra column`（逻辑未改）；前端未改（面板正则更严）；`AGENTS.md` BOMSET 句补 `<KEY>`；测试 ui-core `bom_arguments.rs` 155 行 3 项矩阵 + cad-app `column.rs` host 额外列值测试 1 项（未定义/设置/129 字节/控制字符/空值清除/undo 纸面恢复）。 |
| （fix 提交） | 主控修复：未知字段断言改为分三段 contains（`format!("{error}")` Display 包装转义引号，原整句含引号子串不匹配；保留 `unknown BOM field`/`MATERIAL`/`expected QTY, PART or a defined extra column` 精确片段）；`cargo fmt --all`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r208-bomsetcolumns.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 图纸 BOM 的额外列值现在可以直接从命令行设置：`BOMSET <item> <KEY> <value>`（如 `BOMSET 1
  MATERIAL AL 6061`）写入该行额外列并重绘表格；键名大小写不敏感（转大写）；值两端空白去除、
  内部空格保留；空值（`BOMSET 1 MATERIAL `）清除该格覆盖；派生列被拒绝（`drawing.bom_derived`）、
  未定义列被拒绝（`drawing.bom_field`）、超过 128 字节或含控制字符被拒绝（`drawing.bom_column`）；
  BOM 面板中的额外列编辑（原本已发送该命令）现在可正常生效。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked     PASS
cargo test -p cad-ui-core --lib bom --locked                      PASS 9 passed
cargo test -p cad-app --lib bom --locked                          PASS 48 passed（修复后）
cargo test -p cad-app --lib bom_rollup --locked                   PASS 25 passed
cargo test -p cad-app --lib --locked                              PASS 5299 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1583 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
python3 scripts/check-i18n.py                                     PASS 11036 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7438 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：前端 `npm test`/`npm run build`/`cargo build -p app-linux`（本轮无前端/i18n 变化）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库/集成测试、10-crate clippy、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 215 → **216**）；`.ymodel` minor 保持 **97**。

边界：语法允许首字符数字/下划线的键（与 host `BomColumn` 一致），前端面板 helper 更严（要求首字母）——命令行可用但面板不会生成这类键；命令行支持 `<KEY> ` 空值清除，前端面板 `bomSetValueCommand` 对空值返回 null（既有 UI 准入未改）；`ITEM` 等形状合法的保留词通过语法后由 host 按未知字段 `drawing.bom_field` 拒绝；未知但形状合法键由 host 判未定义（`drawing.bom_field`）；BOM 行值写入仍不进 undo（纸面几何 undo 语义既有）；`drawtitle_argument.rs` 804 行、`app_drawing_bom_edit.rs` 740 行、`bom_arguments.rs` 155 行、`column.rs` 511 行；`command_payload.rs` 999 行、`command_id/extended.rs` 1000 行、`command_id/ids.rs` 999 行、`app_drawing_detail.rs` 995 行、`mechanical-hole.test.ts` 996 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
