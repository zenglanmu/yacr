# 机械设计域 UI / 能力复刻第 215 轮验收（2026-12-28）

本轮 1 条 lane（`casepreserveshared`，前端命令行：8 个 shared 命令的文本/路径尾部大小写保留（`CASE_PRESERVING_ARGUMENTS`），把 r214 风险里未接线的 ACADINFO/HATCH PATTERNFILE/MLEADER/TEXT3D/SHAPE/MINSERT/VPLAYER 路径与名称接上；worktree 隔离，完成后清理），主控合并、验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `885a9e511`） | **8 个 shared 文本谓词**（4 文件）：`command-text.ts`（315→**354 行**）：`ACADINFO: () => true`；`HATCH`/`-HATCH: leadingWord==='PATTERNFILE'`；`MLEADER: () => true`；`TEXT3D: () => true`；`SHAPE: () => true`；`MINSERT: () => true`；`VPLAYER: () => true`（层名）；host 源码逐项确认路径/文本/块名/层名大小写处理（见 compat 第 215 轮段）；无 Rust/i18n 改动（11079）；新 `case-preserving-shared.test.ts` 140 行（正/负例、`splitCommandText`、`admitCommandText` 端到端）；`argument-shared.test.ts` 316→326 行同步 3 个 accepted 期望（`ACADINFO /tmp/acadinfo.json`、`MLEADER 0 0 10 2 Note`、`TEXT3D 0 0 0 5 2 - Hello`）；其余 41 个选择子期望不变。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r215-casepreserveshared.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 命令行键入以下 shared 命令时，路径/名称/文本尾部保持所键入的大小写（不再被整行转成大写）：
  `ACADINFO` 输出路径；`HATCH`/`-HATCH` 的 `PATTERNFILE` 路径与名称；`MLEADER` 样式名/块内容名/注释文本；
  `TEXT3D` 字体与文本；`SHAPE` 形名称；`MINSERT` 块名；`VPLAYER` 图层名。命令关键字与数字仍由宿主
  大小写不敏感解析；`HATCH PATTERN`、`ARRAY`、`AUDIT`、`MIRROR`、`JULIAN` 等纯关键字/数字形式仍按
  大写规范形发送。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)          PASS 6733 passed / 0 failed（含 tsc；较上轮 +9）
(cd apps/desktop-ui && npm run build)     PASS（vite 构建成功）
cargo fmt --all -- --check                PASS（Rust 未改）
python3 scripts/check-i18n.py             PASS 11079 keys, 2 catalogs
python3 scripts/check-file-size.py        PASS 7447 files, limit 1000
python3 scripts/check-file-naming.py      PASS
python3 scripts/check-command-docs.py     PASS 0 mismatches
python3 scripts/check-architecture.py     PASS 42 packages
python3 scripts/check-fixture-manifest.py PASS 50 fixtures
```

未运行：Rust `cargo check`/`cargo test`/clippy（本轮无 Rust 改动，沿用上轮 5299/1583/403/608/72/712/744 基线证据）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 222 → **223**）；`.ymodel` minor 保持 **97**。

边界：`MLEADER`/`TEXT3D`/`VPLAYER`/`MINSERT`/`SHAPE`/`ACADINFO` 整段 tail 保留，关键字随键入大小写发出（host parser 已确认大小写不敏感）；`HATCH PATTERNFILE` 路径仍受单 token 语法限制（含空格路径本身不支持）；`VPLAYER` 层名歧义由 host 报 `vplayer.ambiguous_layer`；`command-text.ts` 354 行、`case-preserving-shared.test.ts` 140 行、`argument-shared.test.ts` 326 行；`argument-commands.ts` 999 行（仅余 1 行）；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
