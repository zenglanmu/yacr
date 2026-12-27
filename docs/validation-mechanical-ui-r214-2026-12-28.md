# 机械设计域 UI / 能力复刻第 214 轮验收（2026-12-28）

本轮 1 条 lane（`sharedgrammars`，前端命令行准入：为 44 个 shared/基座带参命令补齐 `ARGUMENT_COMMANDS` 语法，镜像 Rust 会话解析器；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `799386581`） | **44 个 shared 命令前端语法**（9 文件）：新 `argument-shared-grammar.ts` 757 行；`argument-commands-core.ts` 441→446 行末尾 spread（`argument-commands.ts` 保持 999 行）；44 个谓词逐条镜像 Rust 解析器（ARRAY/-ARRAY/ARRAYCLASSIC、HATCH/-HATCH、ACADINFO、ALIGNSPACE、AUDIT、BASE/LIMITS、CAMERA、CENTERMARK/CENTERLINE、CHAMFER/FILLET/JOIN/OFFSET/MIRROR/EXPLODE、CVPORT/ELEV/FSMODE/MSTRETCH/VPSYNC、LAYFRZ/VPLAYER、DIMSPACE/QDIM、DIST/PROTRACTOR、FLIP、JULIAN、MINSERT/SHAPE、MLEADER、OVERKILL/WIPEOUT/TEXTMASK/TXT2MTXT、WALK/LOOKAROUND、TEXT3D、REFSET/REFCLOSE）；`ARGUMENT_COMMANDS` 280→**324**（3 个精确列表测试 324；design-table 计数 324 末键 `WELDSYMBOL`）；`helpers-host-names-b.ts` 462→467 补 `CVPORT`/`FLIP`/`FSMODE`/`REFCLOSE`/`REFSET`/`SHAPE`；新 `argument-shared.test.ts` 316 行（44 选择子矩阵 + 端到端 admitted/malformed）；无 Rust/i18n 改动。 |
| 主控修复 | `mleader-tool.test.ts` 归属列表加 `argument-shared-grammar.ts`；`text-commands.test.ts` 旧的 `TXT2MTXT === undefined` 断言按实际改为镜像语法断言（Rust `UNIFORM` 是 signed decimal，`UNIFORM -1` 合法，拒例改 `UNIFORM x`/`ORDER SIDE`）。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r214-sharedgrammars.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 命令行现在可以带参键入基座/共享绘图与编辑命令并通过本地准入（此前只有面板/选择工具可用，
  键入参数会被本地 `command.unsupported` 拒绝）：阵列（矩形/环形）、填充图案/图案文件、审计、
  对齐空间、基点/图形界限、相机、中心标记/中心线、倒角/圆角/合并/偏移/镜像/分解的属性选项、
  视口编号/标高/填充模式/多重拉伸/视口同步/图层冻结/视口图层、尺寸间距/QDIM、距离/量角器、翻转、
  Julian 日期、块阵列插入/形、多重引线选项、清理优化/区域覆盖/文字遮罩/文字转换、行走/环视、
  三维文字、参照编辑保存与选项；参数格式按宿主实际语法在本地先行校验（非法仍本地提示不支持，
  其余语义由宿主决定）。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)          PASS 6724 passed / 0 failed（含 tsc；较上轮 +47）
(cd apps/desktop-ui && npm run build)     PASS（vite 构建成功）
cargo fmt --all -- --check                PASS（Rust 未改）
python3 scripts/check-i18n.py             PASS 11079 keys, 2 catalogs
python3 scripts/check-file-size.py        PASS 7446 files, limit 1000
python3 scripts/check-file-naming.py      PASS
python3 scripts/check-command-docs.py     PASS 0 mismatches
python3 scripts/check-architecture.py     PASS 42 packages
python3 scripts/check-fixture-manifest.py PASS 50 fixtures
```

未运行：Rust `cargo check`/`cargo test`/clippy（本轮无 Rust 改动，沿用上轮 5299/1583/403/608/72/712/744 基线证据）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 221 → **222**）；`.ymodel` minor 保持 **97**。

边界：前端谓词严格镜像 Rust 解析器内部 Err 判定，原先由 host 给具名错误的部分行（ARRAY 计数/间距、未知 HATCH pattern、非法 JULIAN 日期、CVPORT 0、QDIM 非法选项等）会本地 `command.unsupported`；文件范围不含 `command-text.ts`，`ACADINFO <path.json>`/`HATCH PATTERNFILE`/`MLEADER`/`TEXT3D` 文本尾/`SHAPE` 名/`MINSERT` block 名未加入 `CASE_PRESERVING_ARGUMENTS`（键入仍会整行大写，路径/名称大小写可能变化，需后续接线）；`TXT2MTXT` 旧测试断言（无参数语法）已按实际改写（Rust 确接受 COMBINE/ORDER/UNIFORM 等）；`MLEADER` 归属列表新增 `argument-shared-grammar.ts`；`-HATCH` 补入（r210 清单含、摘要漏列）；`argument-shared-grammar.ts` 757 行、`argument-shared.test.ts` 316 行、`argument-commands-core.ts` 446 行、`argument-commands.ts` 999 行、`helpers-host-names-b.ts` 467 行；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
