# 机械设计域 UI / 能力复刻第 266 轮验收（2026-12-28）

本轮 1 条 lane（`gthread`，Rust + 前端 + i18n：`HOLE THREAD` 新增 9 个 BSPP 圆柱管螺纹标准 G1/8..G2；worktree 隔离，完成后清理），主控合并、修复测试孔径期望、fmt 并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `9d9db6fdf`） | **BSPP G 螺纹标准**（27 文件）：host `thread.rs` 764 行新增 `PIPE_THREADS` 9 项（G1/8..G2 公称/底孔）；`hole_grammar.rs` 593 行 `PIPE_THREAD_NAMES` 接受 G；前端 `hole.ts` 341 行 `PIPE_THREADS`/`THREAD_STANDARDS` 58 项、`holeCommand` 校验主孔=底孔、规范名；`argument-hole-grammar.ts` 122 行；`HolePanel.tsx` 282 行（仅注释，下拉自动 58 项）；i18n `hole.hint` 补 BSPP 名单（键数不变）；标准表 49→58；新测试 host 5 + ui-core 5 + 前端 6；旧计数/消息测试同步；`AGENTS.md`。 |
| 主控修复 | `hole_pipe_thread_arguments.rs` 首个 G1/2 explicit 期望遗漏 `diameter: 19.0`（`..base()` 提供 7.0）已补；`cargo fmt --all` 格式化 `hole_thread_pipe.rs`/`tests_commands.rs`/`hole_pipe_thread_arguments.rs`；lane 验证文档追加修正节。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r266-gthread.md`；本轮无布局 CSS 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 孔命令和“孔”面板的标准螺纹下拉新增 9 个 BSPP 平行管螺纹：`G1/8`、`G1/4`、`G3/8`、`G1/2`、`G3/4`、
  `G1`、`G1-1/4`、`G1-1/2`、`G2`。选标准会自动填入对应公称与底孔直径（如 G1/2 公称 20.955、底孔 19.0）；
  命令行 `HOLE ... THREAD G1/2` 也接受（大小写不敏感，规范名输出 `G1/2`），主孔直径不等于该标准底孔时明确拒绝；
  装饰螺纹圆直径=公称外径。M/Tr 自定义螺纹与 49 个原有公制/英制标准保持不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked       PASS
cargo test -p cad-app --lib hole --locked                          PASS 218 passed
cargo test -p cad-ui-core --lib hole --locked                      PASS 47 passed
cargo test -p cad-app --lib --locked                               PASS 5524 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                           PASS 1627 passed / 0 failed / 1 ignored
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                         PASS
(cd apps/desktop-ui && npm test)                                   PASS 6779 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                              PASS（含插件 bundle）
python3 scripts/check-i18n.py                                      PASS 11106 keys, 2 catalogs
python3 scripts/check-file-size.py                                 PASS 7518 files, limit 1000
python3 scripts/check-file-naming.py                               PASS
python3 scripts/check-command-docs.py                              PASS 0 mismatches
python3 scripts/check-architecture.py                              PASS 42 packages
```

未运行：其他 crate 全量（本轮无改动，沿用上一轮 clippy/各基线）；`cargo build -p app-linux`/宿主探针截图；`cargo test --workspace --locked` 全量；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的 Rust 库测试、10-crate clippy、fmt、门禁与前端测试/构建；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持（主控修正节已追加）。本轮无新增命令名（新命令 ID 计数保持 **36/100**；能力计数 271 → **272**）；`.ymodel` minor 保持 **99**；无 schema 变更。

边界：BSPP 仅收录 9 个常用尺寸（G1/8..G2）及本文档所列推荐底孔值，未做真实螺旋切削/螺距几何；G 名仅接受规范斜杠/连字符拼写与 `G`/`g` 大小写变体（`G1.1/4`、`G1/2-14`、`G1/16` 等拒绝）；主孔直径校验容差 1e-6；Host 对标准名仍不校验 `thread_nominal` 是否与表内公称一致（沿用既有 M/Tr 标准路径；语法/前端会填表内公称）；`mechanical-hole.test.ts` **994 行**（距 1000 仅 6 行，后续断言需新文件）；`thread.rs` 764 行、`hole_grammar.rs` 593 行、`hole.ts` 341 行、`HolePanel.tsx` 282 行；无渲染/像素验证。
