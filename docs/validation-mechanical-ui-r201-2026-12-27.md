# 机械设计域 UI / 能力复刻第 201 轮验收（2026-12-27）

本轮 1 条 lane（`holenumbersizes`，Rust 宿主/语法 + 前端 hole 面板/语法/i18n：HOLE THREAD 增加 5 个号数统一英寸螺纹标准 `#4-40`/`#6-32`/`#8-32`/`#10-24`/`#10-32`，44→49；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `33cfcec5c`） | **HOLE THREAD 号数英寸标准**（lane `holenumbersizes`，19 文件）：`app_hole/thread.rs` `INCH_THREADS` 18→23（前置 5 项按直径递增）：`#4-40` nominal 2.8448 / pitch 0.635 / tap 2.2606；`#6-32` 3.5052 / 25.4/32 / 2.7051；`#8-32` 4.1656 / 25.4/32 / 3.4544；`#10-24` 4.826 / 25.4/24 / 3.7973；`#10-32` 4.826 / 25.4/32 / 4.0386；`METRIC_THREADS` 26 未动，总数 49；`validate_thread` 错误名单加 5 名；模块文档 49/23/钻头说明；`thread_standard` trim+大小写不敏感、`#` 普通 token；`cad-ui-core` `hole_grammar.rs` `INCH_THREAD_NAMES` 23 项 + 名单 + 文档；`hole_argument.rs`/`hole.rs`/`payload_extra/hole.rs` 注释同步；无新命令 ID/schema/minor/插件/依赖/新诊断码；前端 `hole.ts` `INCH_THREADS` +5、`THREAD_STANDARDS` 自动 49；`argument-hole-grammar.ts` `INCH_THREAD_NAMES` +5；`HolePanel.tsx` 下拉自动含 5 项（无新 i18n 键；仅 `hole.hint` 名单加 5 名，键数仍 11036）；测试新 `hole_thread_sharp.rs` 372 行 5 项（5 名底孔成功+构造圆 radius=nominal/2+`hole.thread`/`hole.applied`；错底孔（公称/跨规格/#10-24↔#10-32）零写入+精确消息；容差/trim/未知 `#12-24`；数值与公制路径不变；POINT/CBORE 集成）+ 旧测试同步（`hole_thread_standard_more` 18/44→23/49、测试名 forty_four→forty_nine；`hole_thread_fine_arguments` 44→49、名单、未知名 `#10-24`→`#12-24`、新增 5 名 × explicit/POINT/FACE + CBORE 语法；`hole_thread_arguments` 错误名单；`hole_thread_fine` 未知名；前端 `mechanical-hole.test.ts` 987→996 行 INCH 深比较/`THREAD_STANDARDS.length` 44→49/`#10-24` 合法化/语法接受 +2/拒绝 `#10-24`→`#12-24`/hint 断言；新 `mechanical-hole-sharp.test.ts` 123 行 5 项表值/49/`threadStandard`/`holeCommand` 各形态 `THREAD #4-40`..`#10-32`/跨规格底孔拒绝/`isHoleArgument` `#` token/面板源断言）。 |
| （fix 提交） | 主控修复：r200 `app_drawing_detail_curves.rs` 经 `cargo fmt` 后 1005 行超限 → 抽 r200 `add_model_sources`+`body_edge_geometry` 到新 `app_drawing_detail_body.rs`（74 行，`lib.rs` 注册），`app_drawing_detail.rs` 改调 `crate::app_drawing_detail_body::add_model_sources`；curves 944 行、detail.rs 995 行；`cargo fmt --all`（`hole_thread_sharp.rs` 换行）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r201-holenumbersizes.md`；本轮无布局/命令 ID 变化，未新增截图探针；`npm test`/`npm run build` 通过。 |

## 2. 本轮用户可见变化

- 孔标注/孔特征的“螺纹规格”（`HOLE ... THREAD <标准>`）新增 5 个号数统一英寸螺纹：`#4-40`、`#6-32`、
  `#8-32`、`#10-24`、`#10-32`；面板螺纹下拉出现这 5 项；主孔径须等于对应标准底孔直径（荣差 1e-6），
  成功后按公称直径画装饰构造圆；`#` 开头的规格名在命令行与面板中均可用；原有 44 个公制/英制规格
  与数值螺纹路径不变；现有“44 标准”相关提示更新为 49 并列出新规格。

## 3. 主控验证（2026-12-27，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked     PASS
cargo test -p cad-app --lib hole_thread_sharp --locked            PASS 5 passed
cargo test -p cad-app --lib hole_thread --locked                  PASS 32 passed
cargo test -p cad-app --lib hole --locked                         PASS 201 passed
cargo test -p cad-ui-core --lib hole --locked                     PASS 34 passed
cargo test -p cad-app --lib detail_body_edges --locked            PASS 9 passed（抽取模块后）
cargo test -p cad-app --lib --locked                              PASS 5259 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1580 passed / 0 failed / 1 ignored
cargo test -p cad-domain --lib --locked                           PASS 403 passed
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-constraint --lib --locked                       PASS 72 passed
cargo test -p cad-connector-acadrust --lib --locked               PASS 712 passed / 1 ignored
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 744 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6618 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS（vite 构建成功）
python3 scripts/check-i18n.py                                     PASS 11036 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7429 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
```

未运行：`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、Rust 10-crate clippy/fmt、库测试与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 208 → **209**）；`.ymodel` minor 保持 **97**。

边界：仍只有 49 个标准规格（无自定义公称/螺距、无管螺纹/梯形螺纹等），THREAD 只做底孔校验+装饰构造圆（不切真实螺旋）；`#` 规格名依赖空白分词（命令管线无 `#` 注释处理，仅活动绘图工具极坐标前缀走别的路径）；pitch 显示值为 25.4/32、25.4/24 的未化简 f64 字面（Rust 表中）；英制钻头值为英寸×25.4 的十进制定值；`mechanical-hole.test.ts` 996 行（距 1000 上限仅 4 行，后续断言需迁入新测试文件）；r200 尺寸超限修复为抽取 `app_drawing_detail_body.rs`（74 行），`app_drawing_detail_curves.rs` 944 行、`app_drawing_detail.rs` 995 行；`command_payload.rs` 999 行、`command_id/extended.rs` 1000 行、`command_id/ids.rs` 998 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
