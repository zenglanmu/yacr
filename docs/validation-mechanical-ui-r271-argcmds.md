# 机械设计域 UI / 能力复刻第 271 轮 lane `argcmds` 验证（2026-12-28）

> 状态：**NOT RUN**（lane 只编辑文件；所有编译/测试/门禁/截图由主控执行）。
> 工作树：`/home/zenglanmu/sources/rust/yacr-worktrees/r271-argcmds`，分支
> `solidworks/r271-argcmds`（基于 main `b5dccb0c6`）。无依赖或 Cargo patch 变更，
> 无 `.ymodel` 格式/持久化变更，无 i18n/文案/命令变化。

## 1. 纯结构拆分

`apps/desktop-ui/src/commands/argument-commands.ts` 从 999 行拆成 3 个同目录模块，
主文件 530 行，两个新模块均 ≤800 行：

| 文件 | 行数 | 内容 |
|---|---:|---|
| `commands/argument-commands.ts` | 530 | 保留原有导出 `ARGUMENT_COMMANDS` 与 `export type { ArgumentSpec }`；按原顺序 spread `ARGUMENT_COMMANDS_CORE` → `VIEWPORT_ARGUMENT_COMMANDS` → `ANNOTATION_ARGUMENT_COMMANDS` → 其余既有条目（`ADDSELECTED` … `MECHANICAL_DRAWING_ARGUMENT_COMMANDS`）。 |
| `commands/argument-command-viewport.ts` | 279 | 原 `splitPsetupinTokens` / `isPsetupinArgument` / `isPolygonCoordinateTail` 辅助函数，以及 `PAN`/`-PAN` … `-VPORTS` 的视口、布局、页面设置、LINETYPE 条目；导出 `VIEWPORT_ARGUMENT_COMMANDS`。 |
| `commands/argument-command-annotation.ts` | 225 | `DIMSTYLE`/`-DIMSTYLE` … `MATCHCELL` 的尺寸样式/编辑、比例列表、单位、组、引线、阵列路径、图像、裁剪、表格条目；导出 `ANNOTATION_ARGUMENT_COMMANDS`。 |

拆分方式：

- 条目、注释、`Object.freeze` 与谓词逻辑逐字搬移，未改任何语法规则、顺序、文案或边界行为。
- 仅主文件的 import 按职责迁移到新模块（显式相对 `.ts`）；新模块不反向依赖
  `argument-commands.ts`，无循环依赖。
- 未新增/删除命令，未新增桶式导出；外部 `./argument-commands.ts` / `./gating.ts`
  导入路径与导出名保持不变。
- 新文件无硬编码 CJK，无 `part<数字>` 路径段。

## 2. 既有测试/源断言同步

本轮**未修改任何测试文件**，两个读取源文本的既有断言保持原样且仍成立：

- `apps/desktop-ui/test/weldcutlist-export.test.ts`：`commands/argument-commands.ts`
  行数 ≤1000 断言；新行数 **530 ≤ 1000**（旧 999 → 新 530）。
- `apps/desktop-ui/test/mleader-tool.test.ts`：全源码 `mleader` 归属文件名精确列表；
  主文件仍保留 `argument-mleader-grammar.ts` import 与 `MLEADERALIGN`/`MLEADEREDIT`/
  `MLEADERSTYLE` 等条目，两个新模块源码经 grep（大小写不敏感）不含 `mleader`，
  所以 owner 列表仍是 `'argument-commands-core.ts', 'argument-commands.ts',
  'argument-mleader-grammar.ts', ...`，旧断言无需改动。
- 其余测试只通过 `import { ARGUMENT_COMMANDS }` 使用运行时表，导出对象内容/键序保持，
  无需同步。

未新增测试（拆分 smoke 测试为可选项）。

## 3. 主控验证命令（NOT RUN）

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

本 lane 未运行：上述命令、`cargo test`/`cargo build`/`cargo check`、`npm test`/
`npm run build`/`tsc`、截图或任何真实宿主运行。以上全部留给主控执行。

## 4. 风险点

- `ARGUMENT_COMMANDS` 的键插入顺序依赖三个 spread 的先后；当前顺序与原文件条目顺序
  一致（`CORE` → 原 156–348 行 → 原 350–551 行 → 原 553–998 行），重复键的覆盖语义不变。
- 新模块导入 `argument-spec.ts` 的 `ArgumentSpec` 类型；主文件仍保留原有
  `export type { ArgumentSpec } from './argument-spec.ts'`，外部类型导入路径不变。
- 若主控 `tsc` 或测试因 import 迁移报错，只需核对新模块 import 列表与主文件未使用
  import 的差异；运行时/导出表未变。

## 主控验证（2026-12-29）

- 三条 lane 均在 main 合并后通过：`npm test` 6801 passed / 0 failed（含 tsc）、`npm run build` OK、`cargo check -p cad-app --all-targets --locked`、`cargo test -p cad-app --lib detail` 113 passed、`cad-app --lib` 5541 / 3 ignored、10-crate clippy、`cargo fmt --all -- --check`、门禁（i18n 11115、file-size 7534、architecture 42、file-naming、command-docs 0 mismatches）通过。
