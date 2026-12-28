# 机械设计域 UI / 能力复刻第 272 轮验收（lane `helptest`，纯重构，NOT RUN）

分支：`solidworks/r272-helptest`（基于 main `5200834bf`）。

把接近 1000 行上限的 `apps/desktop-ui/test/mechanical-help-center.test.ts`（989 行）中 6 个内聚测试整块迁到两个新测试文件：hint 回退（naming fallback）2 项迁到 `mechanical-help-center-fallback.test.ts`，对话框挂载 / F1 快捷键 / F1 监听器 / 样式表 4 项迁到 `mechanical-help-center-dialog.test.ts`。原文件保留 7 个测试，行数 989 → **584**（≤700）；新文件 248 / 266 行（均 ≤800）。测试名、断言、覆盖完全不变，未改 src/i18n/行为。

## 1. 搬迁映射

| 原位置（`mechanical-help-center.test.ts`） | 测试名 | 新文件 | 新位置 |
|---|---|---|---|
| 298–365 | `hint keys prefer the source row, fall back for every label and hide missing keys` | `mechanical-help-center-fallback.test.ts` | 96–163 |
| 367–450 | `the real catalog backs more hint rows through the naming fallback` | `mechanical-help-center-fallback.test.ts` | 165–248 |
| 689–800 | `the Help Center window is mounted once and gated by profile, carrier and open state` | `mechanical-help-center-dialog.test.ts` | 17–128 |
| 802–863 | `F1 opens the mechanical Help Center in the desktop profile and declines viewer, mobile, text, popup and other modals` | `mechanical-help-center-dialog.test.ts` | 130–191 |
| 865–904 | `the Help Center F1 listener is gated to the mechanical desktop profile and cleans up` | `mechanical-help-center-dialog.test.ts` | 193–232 |
| 941–973 | `the Help Center stylesheet is mechanical-scoped, scrollable and keyboard-visible` | `mechanical-help-center-dialog.test.ts` | 234–266 |

原文件保留 7 个测试（`help entries are exactly the real deduplicated command and action rows`、`categories follow the first-use tab/menu label keys and filter the real rows`、`Run enablement uses the shared command admission and leaves real actions enabled`、`the Help Center store is session-only with no-op notifications and a test reset`、`the mechanical Help menu adds Search commands, keeps Help Center and About, and reuses the search action`、`the Help Center copy is bilingual, catalog-backed and resolves every row label`、`the new Help Center files stay under the 1000-line code ceiling`），相对次序不变。

文件顶部 helper/常量处理：

- `fallback` 文件显式相对 `.ts` 导入 `readCatalog`、ribbon/menu/mechanical-help 所需导出；随迁 `localizer`、`catalogs`、`expectedEntries` 三个 helper（与原文逐字相同），`expectedEntries` 依赖的 `MECHANICAL_RIBBON_TABS`/`MECHANICAL_SIMPLIFIED_RIBBON_TABS_BY_KIND`/`MECHANICAL_MENU` 一并显式导入。
- `dialog` 文件显式相对 `.ts` 导入 `readAppSource`、`readModule`、`mechanicalHelpShortcut` 与 help-center-store 的 `closeHelpCenter`/`helpCenterSnapshot`/`openHelpCenter`/`resetHelpCenter`；不依赖原文件顶部 helper。
- 原文件保留仍被其测试使用的全部 imports/helpers；移除仅被迁走测试使用的 `readAppSource`、`mechanicalHelpHintKey`、`mechanicalHelpShortcut` 导入（已分别移入新文件）。

## 2. 文件清单

| 文件 | 变化 | 行数 |
|---|---|---|
| `apps/desktop-ui/test/mechanical-help-center.test.ts` | 迁出 6 个测试，保留 7 个 | 584 |
| `apps/desktop-ui/test/mechanical-help-center-fallback.test.ts` | 新增，2 个 hint 回退测试 | 248 |
| `apps/desktop-ui/test/mechanical-help-center-dialog.test.ts` | 新增，4 个对话框/F1/样式测试 | 266 |
| `docs/validation-mechanical-ui-r272-helptest.md` | 本文件（NOT RUN） | — |

未触碰其它边缘行数文件（`max_entry_bytes.rs` 998、`drawtitle_argument.rs` 984、`balloon_shape.rs` 968、`paper_center_copy.rs` 957、`mechanical-hole.test.ts` 507 等）、`AGENTS.md`、`docs/compatibility.md`、`docs/mechanical-command-target.md`。

## 3. 覆盖与数量核对

- 旧文件 + 新文件测试总数：**13 → 7 + 2 + 4 = 13**，测试名集合逐字一致、无缺无增。
- 13 个测试块与旧文件对应块逐字相等（脚本比对）；每文件内测试相对次序与旧文件一致。
- `assert.` 调用总数：286 → 7 文件块 180 + fallback 47 + dialog 59 = **286**，不变。
- 未改 `apps/desktop-ui/src`、i18n、Rust、命令清单、schema、minor 或行为。

## 4. 旧引用同步（grep 结果）

- 测试/源码中无 `mechanical-help-center.test.ts:<行号>` 形式引用，也无被迁走测试名的引用。
- `apps/desktop-ui/test/mechanical-weldment-panel.test.ts:760` 的行数守卫列表包含 `mechanical-help-center.test.ts`；原文件 584 行仍 ≤1000，无需改动。
- `docs/` 中 60+ 处为历史验收文档的文件名/历史行数（989）记录；其中无指向被迁测试的行号或测试名引用，按历史记录保持不动。主控如需在 r271/r272 汇总文档更新当前行数可一并处理。
- 新测试文件由 `node --test test/*.test.ts` 自动纳入；`test/*.ts` 不参与 `tsc`（见 `test/helpers.ts` 头注释），新文件均使用可剥离语法与显式 `.ts` 相对导入。

## 5. 主控验证命令（本 lane **NOT RUN**）

```text
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-i18n.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

本 lane 未运行 cargo test/build/check、npm test/build/tsc、截图或任何门禁；以上均由主控执行。

## 6. 风险点

- 新测试文件由 `node --test test/*.test.ts` 自动发现，不参与 `tsc`；已确认无类型注解、无 `enum`/`namespace` 等不可剥离语法、导入均带显式 `.ts`。
- `fallback` 文件复制了 `localizer`/`catalogs`/`expectedEntries` helper 以保持两个测试块与旧文件逐字一致；后续如修改机械帮助目录投影逻辑，需同步原文件与 `fallback` 两处 helper（`dialog` 不依赖这些 helper）。
- `mechanical-weldment-panel.test.ts` 的行数守卫只列了原文件，未新增监听两个新文件；新文件 248/266 行均远低于 1000，原文件 584 ≤ 700 目标。
- 仅移动测试、无源码变化；若主控 `npm test` 出现失败，应优先检查新文件导入路径或是否有遗漏的 helper 依赖。

## 主控验证（2026-12-29）

- 主控验证：`cargo test -p cad-app --lib detail` 117 passed、`cad-app --lib` 5545 / 3 ignored、`cad-ui-core --lib` 1637 / 1 ignored、10-crate clippy、fmt、`npm test` 6801 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11115、file-size 7537、architecture 42）通过。
