# 机械设计域 UI / 能力复刻第 211 轮验收（2026-12-28）

本轮 1 条 lane（`casepreservemechanical`，前端命令行：机械域 16 个带文本命令的尾部大小写保留（`CASE_PRESERVING_ARGUMENTS`），避免命令行把用户文本整行大写；worktree 隔离，完成后清理），主控合并、修复并验收。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| （cherry-pick `d9570f83b`） | **机械域文本尾部大小写保留**（4 文件）：`command-text.ts`（239→**315 行**）：helper `leadingWord`/`hasThirdToken`/`bomSetCarriesText`；`CASE_PRESERVING_ARGUMENTS` 追加 16 选择子：`BOMSET`（≥3 段且字段大写非 QTY 且为 PART 或 `[A-Z0-9_]{1,16}`；QTY/两段清除 false）、`BOMINSERT`、`BOMCOLUMN`（ADD）、`BOMDERIVED`（ADD）、`BOMTEMPLATE`（HEADER）、`BOMTEMPLATESAVE`/`APPLY`/`DELETE`、`DRAWTITLE`、`DRAWNOTE`、`GEOMTOL`、`SURFACEFINISH`、`HOLECALLOUT`、`DATUMPLANE`/`DATUMAXIS`（有 name 时）、`WELDPROFILE`；`commandTextForHost` 返回 selector 大写 + tail 原样（host 关键字大小写不敏感、文本/名称原样存）；无 Rust/i18n 改动（11036）；新 `case-preserving-mechanical.test.ts` 170 行（`commandTextForHost` 正反例、`splitCommandText` 仍大写规范形、`admitCommandText` 机械域准入与发出文本断言）；`argument-bom.test.ts` 4 条 ADMITTED 断言同步。 |
| 主控修复 | 两处 `bomset 2 material Al` 的期望按实际改为 `BOMSET 2 material Al`（原期望 `BOMSET 2 MATERIAL Al` 想只大写 field；tail 原样策略下 field 也保留键入大小写，由 host 大写 field 后查表，语义不变）；同步 `argument-bom.test.ts` 与 `case-preserving-mechanical.test.ts`。 |
| 本轮验证 | 本文件 + `docs/validation-mechanical-ui-r211-casepreserve.md`；本轮无布局/命令 ID 变化，未新增截图探针。 |

## 2. 本轮用户可见变化

- 命令行键入带文本的机械命令时，文本内容保持所键入的大小写（此前会被整行转成大写）：BOM 的
  `PART` 值、额外列值、插入零件名、额外列/派生列表头、表头文本、模板名；图纸标题文本、注释文本、
  形位公差框/表面粗糙度/孔标注文本；基准平面/轴名称；焊件型材名。命令名与纯数字/关键字参数仍
  按规范大写在本地校验后发送；关键字在宿主侧大小写不敏感，语义不变。

## 3. 主控验证（2026-12-28，Linux 主开发宿主）

```text
(cd apps/desktop-ui && npm test)          PASS 6674 passed / 0 failed（含 tsc；较上轮 +14）
(cd apps/desktop-ui && npm run build)     PASS（vite 构建成功）
cargo fmt --all -- --check                PASS（Rust 未改）
python3 scripts/check-i18n.py             PASS 11036 keys, 2 catalogs
python3 scripts/check-file-size.py        PASS 7442 files, limit 1000
python3 scripts/check-file-naming.py      PASS
python3 scripts/check-command-docs.py     PASS 0 mismatches
python3 scripts/check-architecture.py     PASS 42 packages
python3 scripts/check-fixture-manifest.py PASS 50 fixtures
```

未运行：Rust `cargo check`/`cargo test`/clippy（本轮无 Rust 改动，沿用上轮 5299/1583/403/608/72/712/744 基线证据）；`cargo build -p app-linux`/宿主探针截图（前端已构建，未重建宿主、未做真实界面探针，UI 像素/面板观感 NOT VERIFIED）；`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；其它平台交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 证据边界

本轮“通过”为 Linux 主开发宿主的前端测试（含 tsc）、桌面 UI 构建、fmt 与门禁；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（新命令 ID 计数保持 **33/100**；能力计数 218 → **219**）；`.ymodel` minor 保持 **97**。

边界：谓词接收 `split.argument`（已大写）用于形状判断，但发出的是原文 tail；本轮只改发出文本、不改准入；`BOMSET 1  MATERIAL x`（双空格空字段）本地语法仍拒；两段式清除仍按规范形大写（`BOMSET 1 MATERIAL`）；`BOMCOLUMN/BOMDERIVED ADD`、`WELDPROFILE ADD`、`DATUMPLANE/AXIS` 有 name 时整条 tail（含动作/轴/种类关键字）保留键入大小写，host 对关键字大小写不敏感、无害；`BOMSET` 字段（如 `material`）也随 tail 保留小写，host 大写后查表；`DRAWTITLE` 空文本/单字段同前；`WELDSYMBOL`/`DRAWVIEW`/`FEATURE*` 等无文本命令仍全大写规范形；`command-text.ts` 315 行、`case-preserving-mechanical.test.ts` 170 行、`argument-bom.test.ts` 419 行；`argument-commands.ts` 999 行（仅余 1 行）；无渲染/像素验证。`plugins/ai-agent` 本地提交（`7972997`/`b8de27e`/`948b5d3`/`1d2056c`/`fdbfe9b`/`fba61ff`/`084d1c7`/`b70ad82`）仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
