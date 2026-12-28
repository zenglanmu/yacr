# 机械设计域 UI / 能力复刻第 271 轮验收（lane `holetest`，纯重构，NOT RUN）

分支：`solidworks/r271-holetest`（基于 main `b5dccb0c6`）。

把接近 1000 行上限的 `apps/desktop-ui/test/mechanical-hole.test.ts`（998 行）中两个内聚测试组整块迁到新测试文件，原文件降到 507 行；测试名、断言与覆盖完全保留，未改 src/i18n/行为。

## 1. 搬迁映射

| 原位置（`mechanical-hole.test.ts`） | 测试名 | 新文件 | 新行数 |
|---|---|---|---|
| 197–386 | `the standard metric thread table mirrors the host and fills the tap-drill diameter` | `mechanical-hole-thread.test.ts` | 317（含两测试） |
| 388–494 | `the unified inch thread table mirrors the host and the builder fills its tap drill` | `mechanical-hole-thread.test.ts` | 同上 |
| 595–774 | `the command line admits HOLE with four or seven tokens and the POINT and FACE forms` | `mechanical-hole-command.test.ts` | 188 |

原文件保留其余 14 个 `test(...)`（构造器、点/面形式、面板、域归属、i18n、行数门禁），行数 998 → **507**（≤750）。两个新文件均显式相对 `.ts` 导入所需 `hole.ts` / `gating.ts` 助手，新增头部注释为英文；测试正文与中文断言字符串逐字未改。

## 2. 文件清单

| 文件 | 变化 | 行数 |
|---|---|---|
| `apps/desktop-ui/test/mechanical-hole.test.ts` | 迁出 3 个测试，收敛为 14 个 | 507 |
| `apps/desktop-ui/test/mechanical-hole-thread.test.ts` | 新增，2 个螺纹表测试 | 317 |
| `apps/desktop-ui/test/mechanical-hole-command.test.ts` | 新增，1 个命令行 admission 测试 | 188 |
| `docs/validation-mechanical-ui-r152-2026-12-27.md` | 旧行号引用 `mechanical-hole.test.ts:623` → `:310` | — |
| `docs/validation-mechanical-ui-r163-inchthreads.md` | 补齐拆分后新文件路径说明（英制表 → `mechanical-hole-thread.test.ts`，admission → `mechanical-hole-command.test.ts`） | — |
| `docs/validation-mechanical-ui-r271-holetest.md` | 本文件（NOT RUN） | — |

## 3. 覆盖与数量核对

- 旧文件 + 新文件测试总数：17 → 14 + 2 + 1 = **17**，测试名集合与次序对照无缺无增。
- 搬迁块与旧文件对应行逐字相等（脚本比对），`assert.*` 计数合计不变：`assert.` 249、`assert.equal` 145、`assert.match` 88、`assert.deepEqual` 5、`assert.ok` 7、`assert.doesNotMatch` 4。
- 旧引用同步：仅两处文档引用测试名/行号（见上表）；其它 TS/JSON/Python 文件无 `mechanical-hole.test.ts` 引用，grep 测试名仅命中 r163 文档。
- 未触碰其它边缘行数文件、`AGENTS.md`、`docs/compatibility.md`、`docs/mechanical-command-target.md`（主控维护）。

## 4. 主控验证命令（本 lane **NOT RUN**）

```text
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

本 lane 未运行 cargo test/build/check、npm test/build/tsc、截图或任何门禁；以上均由主控执行。

## 5. 风险点

- 新测试文件由 `node --test test/*.test.ts` 自动纳入，不参与 `tsc`；导入均带显式 `.ts`，使用可剥离语法，无类型注解。
- `mechanical-hole.test.ts` 的顶部 `items` 与 `physicalLines` 仍被保留的面板/行数测试使用；被迁走的 3 个测试不依赖它们。
- 仅移动测试，无源码变化；如主控 `npm test` 出现失败，应优先检查新文件导入路径或行号引用是否遗漏。

## 主控验证（2026-12-29）

- 三条 lane 均在 main 合并后通过：`npm test` 6801 passed / 0 failed（含 tsc）、`npm run build` OK、`cargo check -p cad-app --all-targets --locked`、`cargo test -p cad-app --lib detail` 113 passed、`cad-app --lib` 5541 / 3 ignored、10-crate clippy、`cargo fmt --all -- --check`、门禁（i18n 11115、file-size 7534、architecture 42、file-naming、command-docs 0 mismatches）通过。
