# 机械设计域 UI / 能力复刻第 184 轮验收（2026-12-27）

本轮 1 条 lane（`holemorethreads`，Rust 单源/语法镜像/前端镜像/i18n 提示/测试：HOLE THREAD 标准规格 30→44；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `218d8e3b5`） | **HOLE THREAD 标准规格 30→44**（lane `holemorethreads`，16 文件）：`app_hole/thread.rs` `METRIC_THREADS` +6（`M24` 24/3.0/21.0、`M24x2` 24/2.0/22.0、`M30` 30/3.5/26.5、`M30x2` 30/2.0/28.0、`M36` 36/4.0/32.0、`M36x3` 36/3.0/33.0）→ 26；`INCH_THREADS` +8（`3/4-10` 19.05/16.66875、`3/4-16` 19.05/17.859375、`7/8-9` 22.225/19.446875、`7/8-14` 22.225/20.6375、`1-8` 25.4/22.225、`1-12` 25.4/23.415625、`1-1/4-7` 31.75/28.178125、`1-1/4-12` 31.75/29.765625）→ 18；`validate_thread` 未知错误消息/文档 44；`hole_grammar.rs` 两数组 26/18 + 解析列表 + 错误 44；前端 `hole.ts`/`argument-hole-grammar.ts` 两数组 +6/+8（`THREAD_STANDARDS` 44）；i18n `hole.hint` 两语言名单更新（键数 11024 不变）；新 `hole_thread_standard_more.rs` 368 行 5 项（全 44 底孔成功+构造圆 nominal/2+诊断；全 44 错底孔 +1e-5 拒绝零写入；14 新名大小写/空格变体；表值精确+长度；`M24` 21.0 通过/21.1 拒/1e-6 边界/未知 `M22` 等拒绝）；`hole_thread_arguments.rs`/`hole_thread_fine_arguments.rs` 同步（10→18、+6 三形式、全 44、旧 M20 说明）；`mechanical-hole.test.ts` 915→987 同步；无 schema/minor/命令 ID/插件/依赖/新诊断码。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r184-holemorethreads.md`；本轮无布局/命令 ID 变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 孔特征的标准螺纹选项扩展为 44 种：公制新增 M24、M24x2、M30、M30x2、M36、M36x3；英制新增
  3/4-10、3/4-16、7/8-9、7/8-14、1-8、1-12、1-1/4-7、1-1/4-12（UNC/UNF）；`HOLE ... THREAD <标准>`
  与面板下拉都可选，底孔钻径按标准校验（不符报 `hole.thread_standard`），孔口仍生成公称直径的螺纹
  装饰构造圆（不改变切削）；大小写不敏感；提示文案与错误信息同步列出新规格。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked     PASS
cargo test -p cad-app --lib hole --locked                        PASS 192 passed
cargo test -p cad-ui-core --lib hole --locked                    PASS 33 passed
cargo test -p cad-app --lib --locked                             PASS 5160 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                         PASS 1578 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                          PASS 403 passed
cargo test -p cad-db --lib --locked                              PASS 608 passed
cargo test -p cad-constraint --lib --locked                      PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked              PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1        PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                       PASS
(cd apps/desktop-ui && npm test)                                 PASS 6605 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                            PASS（vite 构建成功）
python3 scripts/check-i18n.py                                    PASS 11024 keys, 2 catalogs
python3 scripts/check-file-size.py                               PASS 7405 files, limit 1000
python3 scripts/check-file-naming.py                             PASS
python3 scripts/check-command-docs.py                            PASS 0 mismatches
python3 scripts/check-architecture.py                            PASS 42 packages
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 10-crate clippy/fmt、库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 192 → **193**）；`.ymodel` minor 保持 **97**。

边界：公制 6 个为 ISO 不常用粗/细牙底孔（M24/M24x2/M30/M30x2/M36/M36x3）；英制 8 个 drill 按标准钻头英寸×25.4（21/32、45/64、49/64、13/16、7/8、59/64、1-7/64、1-11/64）精确小数，旧英制表值保持历史 4 位四舍五入（新旧舍入风格并存）；仍只支持这 44 个标准（无自定义公称/螺距、无 `#`号规格、无 STI/管螺纹）；螺纹仍仅底孔校验+装饰构造圆（无螺纹几何/深度）；`mechanical-hole.test.ts` 987 行接近 1000 上限；i18n 键数不变（仅 `hole.hint` 文案变长）。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
