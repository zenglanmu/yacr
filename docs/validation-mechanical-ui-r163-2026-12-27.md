# 机械设计域 UI / 能力复刻第 163 轮验收（2026-12-27）

本轮 1 条 lane（`inchthreads`，Rust + 前端 + i18n：HOLE THREAD 统一英制 UNC/UNF 线程标准；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `acddf680f` | **`HOLE ... THREAD` 支持统一英制 UNC/UNF 螺纹标准**（lane `inchthreads`，15 文件）：`app_hole/thread.rs`（430 行）：`METRIC_THREADS` 20 行逐字不变；新增 `InchThread { name, nominal, pitch, tap_drill }` + `INCH_THREADS: [InchThread; 10]`（`1/4-20` 6.35/1.27/5.1054；`1/4-28` 6.35/25.4÷28/5.4102；`5/16-18` 7.9375/25.4÷18/6.5278；`5/16-24` 7.9375/25.4÷24/6.9088；`3/8-16` 9.525/1.5875/7.9375；`3/8-24` 9.525/25.4÷24/8.4328；`7/16-14` 11.1125/25.4÷14/9.921875；`1/2-13` 12.7/25.4÷13/10.715625；`1/2-20` 12.7/1.27/11.509375；`5/8-11` 15.875/25.4÷11/13.49375；mm；pitch=25.4/TPI、tap_drill=标准钻头英寸×25.4）；统一 `thread_standard(name)`（先公制后英制）；host `validate_thread` 改用统一查找（未知 `hole.thread` 文案更新列出 20 公制 + 10 英制；`hole.thread_standard` 格式/顺序不变；nominal 校验仍其后）；会话语法 `hole_grammar.rs` 新增 `INCH_THREAD_NAMES: [(&str, f64); 10]` + `thread_standard_name`，THREAD 三形式均接受英制单 token，错误文案列 30 名；前端 `hole.ts`：`METRIC_THREADS`(20) 不变、`INCH_THREADS`(10)、`THREAD_STANDARDS`(30)、`inchThread`/`threadStandard`、`holeCommand` 改用 `threadStandard`；`HolePanel.tsx` 下拉 20→30；`argument-hole-grammar.ts` 名称集 20→30；i18n 仅 `hole.hint` zh/en 值更新（公制 20 后追加英制 10 名；键集 11006 不变）；`app_hole.rs`/`payload_extra/hole.rs`/`hole_argument.rs` 仅文档；无 schema/minor/命令/插件变更；测试同步（标准名 20→30、语法未知名列表 20→30；`hole_thread_fine_arguments.rs` 191→313 行新增 3 测试；`hole_thread_fine.rs` 378→616 行新增 4 测试：10 个英制名底孔成功+构造圆半径/诊断/revision/outcome、10 个错误底孔零写入+精确 `1/4-20 needs the 5.11 ... got 5.00`、容差/trim/未知名/nominal=`hole.thread_diameter`/NaN=`hole.thread`、POINT+CBORE 集成；`mechanical-hole.test.ts` 801→915 行新增英制表/`THREAD_STANDARDS`/builder 测试 + `ARGUMENT_COMMANDS.HOLE.parse` 合法 +10/拒绝 +5 + 面板源断言 `METRIC_THREADS.map`→`THREAD_STANDARDS.map`/`metricThread`→`threadStandard` + i18n hint 整段 30 名断言）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r163-inchthreads.md`；本轮无布局/命令变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 孔的螺纹规格除 20 个 ISO 公制粗牙/细牙外，新增 10 个统一英制 UNC/UNF 标准（`1/4-20`、
  `1/4-28`、`5/16-18`、`5/16-24`、`3/8-16`、`3/8-24`、`7/16-14`、`1/2-13`、`1/2-20`、
  `5/8-11`）：命令行 `THREAD <名>`、前端语法准入、孔面板线程下拉与提示列表均支持；选中英制标准时
  孔直径须等于对应标准钻头直径（mm，1e-6 容差）否则提示；装饰螺纹圆半径按标准公称直径/2。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked      PASS
cargo test -p cad-app --lib hole --locked                         PASS 186 passed
cargo test -p cad-app --lib hole_thread --locked                  PASS 22 passed
cargo test -p cad-ui-core --lib hole --locked                     PASS 31 passed
cargo test -p cad-app --lib --locked                              PASS 5071 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1561 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 743 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6569 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11006 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7378 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，但未重建宿主、未做真实界面探针，UI 像素运行证据 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 8-crate clippy/fmt、定向与库测试、门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 174 → **175**）；`.ymodel` minor 保持 **97**。

边界：10 个英制标准名（`1/4-20` 等）为固定表（pitch 仅文档不参与校验；tap_drill 为表值，须与孔主直径 1e-6 匹配）；公制 20 名逐字不变；`thread_standard` 查找先公制后英制；未知标准 `hole.thread` 文案改为列出 30 名（旧测试仅 `starts_with("hole.thread")` 已核对）；i18n 仅 `hole.hint` 值（键集不变）；`mechanical-hole.test.ts` 断言面板用 `THREAD_STANDARDS.map`/`threadStandard`。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
