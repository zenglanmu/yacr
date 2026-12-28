# 机械设计域 UI / 能力复刻第 267 轮验收（2026-12-28）

本轮 1 条 lane（`rthread`，Rust + 前端 + i18n：`HOLE THREAD` 新增 9 个 BSPT 锥管螺纹标准 R1/8..R2；worktree 隔离，完成后清理），主控合并、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `1cc490fe8`） | **BSPT R 螺纹标准**（28 文件）：host `thread.rs` 836 行新增 `BSPT_THREADS` 9 项（R1/8..R2 公称/底孔；G/R 分表）；错误名单追加 R；`hole_grammar.rs` 627 行 R 名单/规范名；前端 `hole.ts` 375 行 `BSPT_THREADS`/`THREAD_STANDARDS` 67 项、`holeCommand` 校验主孔=底孔、规范名；`argument-hole-grammar.ts` 131 行；`HolePanel.tsx` 283 行（仅注释，下拉自动 67 项）；i18n `hole.hint` 补 BSPT R 名单（键数不变）；标准表 58→67；新测试 host 6 + ui-core 5 + 前端 6；旧计数/消息测试同步；`AGENTS.md`。 |
| 主控修复 | `cargo fmt --all` 格式化 `hole_thread_bspt.rs`/`hole_bspt_thread_arguments.rs`；lane 验证文档追加主控验证节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r267-rthread.md`；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 孔命令和“孔”面板的标准螺纹下拉新增 9 个 BSPT 锥管螺纹：`R1/8`、`R1/4`、`R3/8`、`R1/2`、`R3/4`、
  `R1`、`R1-1/4`、`R1-1/2`、`R2`。选择标准自动填入公称与底孔直径（如 R1/2 公称 20.955、底孔 18.5；
  与 G1/2 的底孔 19.0 区分）；命令行 `HOLE ... THREAD R1/2` 同样支持（大小写不敏感，规范名输出 `R1/2`），
  主孔直径不等于该标准底孔时明确拒绝；装饰螺纹圆直径=公称外径。BSPP G、M/Tr 自定义以及 49 个公制/英制标准保持不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-app --lib hole --locked                          PASS 224 passed
cargo test -p cad-ui-core --lib hole --locked                      PASS 52 passed
cargo test -p cad-app --lib --locked                               PASS 5530 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1632 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6785 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11106 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7521 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控验证节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 272 → **273**）；`.ymodel` minor 保持 **99**；无 schema 变更。

边界：BSPT 仅收录 9 个常用尺寸（R1/8..R2）及所列推荐底孔值；未做真实螺旋/锥度切削几何；R 名仅接受规范斜杠/连字符拼写与 `R`/`r` 大小写变体（`R1.1/4`、`R1/2-14`、`R1/16` 等拒绝）；主孔直径校验容差 1e-6；Host 对标准名仍不校验 `thread_nominal` 是否与表内公称一致（沿用既有标准路径；语法/前端填表内公称）；`mechanical-hole.test.ts` **996 行**（距 1000 仅 4 行，后续断言必须新文件）；`thread.rs` 836 行、`hole_grammar.rs` 627 行、`hole.ts` 375 行、`HolePanel.tsx` 283 行；无渲染/像素验证。
