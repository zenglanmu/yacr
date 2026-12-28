# 机械设计域 UI / 能力复刻第 234 轮（lane `mechanicalownership`）验证记录（NOT RUN）

本 lane 只编辑父仓库前端名单、测试与文档，**未运行** cargo test/build/check、npm test/build/tsc、
任何截图或门禁；全部验证由主控执行。

## 1. 范围与已推送子模块

- 父仓库提交基线：main `5a954f723`（含前 233 轮与子模块新 gitlink）。
- 子模块 `plugins/ai-agent` 已由主控提交并推送到 GitHub，commit `08e4f68`
  （`feat(ownership): mechanical owns BOM row edits, THICKEN and table CSV exports`）；
  父仓库 gitlink 为 `5a954f723`。本 lane **不改子模块**。
- 父仓库只改：
  - `apps/desktop-ui/src/commands/command-domains.ts`
  - `apps/desktop-ui/test/command-domains.test.ts`
  - `apps/desktop-ui/test/mechanical-catalog.test.ts`
  - `apps/desktop-ui/test/table-list-exports.test.ts`
  - `apps/desktop-ui/test/revision-table-export.test.ts`
  - `AGENTS.md`
  - 本文件
- 无 Rust 改动、无 i18n 键、无命令 ID/schema/`.ymodel` minor/新节点改动。

## 2. `MECHANICAL_COMMANDS` 新集合与子模块一致性

向 `MECHANICAL_COMMANDS` 加入 11 个命令（沿用文件既有注释位置，并为三条导出命令补注释）：

```text
BOMINSERT, BOMCOPY, BOMMOVEUP, BOMMOVEDOWN, BOMSORT, BOMCLEAR, BOMRENUMBER,
THICKEN, MATLISTEXPORT, SHEETLISTEXPORT, REVISIONTABLEEXPORT
```

集合比较（脚本逐项解析两文件 `const *_COMMANDS = set([...])`，去注释后比较，不运行测试）：

```text
bim        frontend 29 / submodule 29   equal True
concept    frontend 25 / submodule 25   equal True
mechanical frontend 83 / submodule 83   equal True
11 个新命令全部在 frontend mechanical 集合: True（missing: []）
```

`agent-plugin.test.ts` 的 `plugin command ownership mirror equals the host domain table`
保持不改；清单与子模块 `08e4f68` 的 `AGENT_DOMAIN_COMMANDS` 排序数组应逐项相等。

## 3. 受影响测试逐条 old → new

- `apps/desktop-ui/test/command-domains.test.ts`
  - 新增测试 `the mechanical BOM row edits, THICKEN and table CSV exports are mechanical-only`：
    - 11 个命令（BOM 行编辑 7 + `THICKEN` + 3 个表格导出）：
      `DOMAIN_COMMANDS.mechanical.has(id)===true`；
      `commandOwnerDomains(id)` 深等于 `['mechanical']`；
      `commandAllowedInDomain(id, 'mechanical')===true`（含小写）；
      `cad2d`/`bim`/`concept` 均为 `false`；
      `commandAllowedInDomain(id, null)` 与 `undefined` 仍为 `true`（未配置调用者规则不变）。
    - 选择器形式（`BOMINSERT PART_A 3`、`BOMCOPY 2`、`BOMMOVEUP 1`、`BOMMOVEDOWN 2`、
      `BOMSORT QTY`、`THICKEN 10`、`MATLISTEXPORT out.csv`、`SHEETLISTEXPORT out.csv`、
      `REVISIONTABLEEXPORT out.csv`）按基名解析为 `['mechanical']`。

- `apps/desktop-ui/test/mechanical-catalog.test.ts`
  - 文件头注释：`BOM row edits and THICKEN stay on the shared base (the plugin command-ownership
    mirror is unchanged)` → `BOM row edits, THICKEN and the drawing-table CSV exports are
    mechanical-only (the plugin command-ownership mirror pins the same sets)`。
  - `NEW_OWNERS` 由 8 项扩展为 11 项，加入
    `['MATLISTEXPORT','MATLISTEXPORT out.csv']`、
    `['SHEETLISTEXPORT','SHEETLISTEXPORT out.csv']`、
    `['REVISIONTABLEEXPORT','REVISIONTABLEEXPORT out.csv']`。
  - 测试名 `the BOM row edits and THICKEN stay on the shared base and admit from the command line`
    → `the BOM row edits, THICKEN and table CSV exports are mechanical-only and admit from the
    command line`。
  - 旧断言：`commandOwnerDomains(id) === []`、四个域 `commandAllowedInDomain(id, domain) === true`；
    新断言：owner 为 `['mechanical']`，`mechanical`（含小写）为 `true`，`bim`/`concept`/`cad2d`
    为 `false`；命令行在 `mechanical` 仍 admitted，在 `bim`/`concept`/`cad2d` 均
    `{kind:'unsupported', reasonKey:'command.domain'}`。

- `apps/desktop-ui/test/table-list-exports.test.ts`
  - 文件头注释：`stay on the shared base` → `are mechanical-only`。
  - 测试名 `both selectors stay on the shared base and admit in every domain`
    → `both selectors are mechanical-only and admit only from the mechanical domain`。
  - 旧断言：`commandOwnerDomains(id) === []`，四域 `commandAllowedInDomain` 均 `true` 且
    `admitCommandText` 均 admitted。
  - 新断言：`commandOwnerDomains(id)` 与 `commandOwnerDomains(`${id} out.csv`)` 均为
    `['mechanical']`；`mechanical` admitted（含小写路径形式）且 `reasonKey===null`；
    `concept`/`bim`/`cad2d` 的 `commandAllowedInDomain` 为 `false`，`admitCommandText`
    均为 `{kind:'unsupported', reasonKey:'command.domain'}`；`null` 域仍为 `true`。
  - 其余 `ARGUMENT_COMMANDS` 计数（327）、末项 `WELDSYMBOL`、i18n 键数（11091）与
    Drawing Tables 面板接线断言未改。

- `apps/desktop-ui/test/revision-table-export.test.ts`
  - 文件头注释：`stays on the shared base` → `is mechanical-only`。
  - 测试名 `the selector stays on the shared base and admits in every domain`
    → `the selector is mechanical-only and admits only from the mechanical domain`。
  - 旧断言：`commandOwnerDomains(ID) === []`，四域均 `true`/admitted。
  - 新断言：owner 为 `['mechanical']`（含选择器形式），`mechanical` admitted（含小写），
    `concept`/`bim`/`cad2d` 为 `false` 且拒绝键 `command.domain`，`null` 域仍为 `true`；
    其余 i18n/面板/计数断言未改。

- `apps/desktop-ui/test/agent-plugin.test.ts`
  - 未修改；镜像测试比较 `DOMAIN_COMMANDS[domain]` 与
    `AGENT_DOMAIN_COMMANDS[domain]` 排序数组，本轮应与子模块 `08e4f68` 一致通过。

- 未改动但已核对：
  `weldcutlist-export.test.ts`（既有 mechanical-only）；
  `mechanical-domain.test.ts` / `mechanical-entrypoints.test.ts` / `domain-ribbon-placement.test.ts`
  的“mechanical 域准入”断言为 `owners.length === 0 || owners.includes('mechanical')`，
  新归属仍成立；
  `argument-bom.test.ts` 已用 `mechanical` 域验证 admitted 并另行验证 `BOMSET`/`DRAWVIEW` 跨域拒绝；
  `mechanical-help-center.test.ts` / `drawing-domain.test.ts` 只验证帮助/文法，不涉归属；
  `host-names` 词表与命令名拼写未改。

## 4. 新测试矩阵

| 文件 | 覆盖 |
|---|---|
| `command-domains.test.ts` | 11 个机械专属命令的 owner、机械/其它域/大小写/null/undefined、选择器基名解析 |
| `mechanical-catalog.test.ts` | 11 个命令 owner + 命令行 mechanical admitted + 三域 `command.domain` 拒绝；原目录/图标/i18n 断言保留 |
| `table-list-exports.test.ts` | `MATLISTEXPORT`/`SHEETLISTEXPORT` mechanical-only、跨域拒绝与参数文法保留 |
| `revision-table-export.test.ts` | `REVISIONTABLEEXPORT` mechanical-only、跨域拒绝与参数文法保留 |
| `agent-plugin.test.ts`（不改） | 前端/子模块三域集合排序数组镜像比较 |

## 5. 行数

```text
apps/desktop-ui/src/commands/command-domains.ts        179
apps/desktop-ui/test/command-domains.test.ts          270
apps/desktop-ui/test/mechanical-catalog.test.ts        170
apps/desktop-ui/test/table-list-exports.test.ts        156
apps/desktop-ui/test/revision-table-export.test.ts     133
AGENTS.md                                              528
```

均 ≤1000 行；未触碰 `mechanical-help-center.test.ts`（989 行）、`mechanical-hole.test.ts`
（992 行）、`argument-bom.test.ts`（457 行）。

## 6. 主控验证命令（本轮均 NOT RUN）

```bash
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
git -C plugins/ai-agent log --oneline -1
git submodule status
```

预期子模块核对结果：

```text
git -C plugins/ai-agent log --oneline -1  -> 08e4f68 feat(ownership): mechanical owns BOM row edits, THICKEN and table CSV exports
git submodule status                      -> (gitlink) 08e4f687a708f320f4f6c4816edc2ea1a0c326ec plugins/ai-agent
```

## 7. 风险点 / 未验证点

- 本 lane **未运行**任何测试/构建/门禁/截图；`agent-plugin.test.ts` 的镜像结论基于两文件集合
  静态解析（三域 29/25/83 均逐项相等），实际 `npm test` 结果由主控确认。
- 当前 worktree 的 `plugins/ai-agent` 目录尚未 `git submodule update --init`（`git submodule
  status` 显示未初始化前缀 `-`）；主控在本 worktree 跑 `npm test` 前需初始化子模块（仅填充工作树，
  不改 gitlink），或直接在已初始化的主仓库验证。本 lane 未触碰子模块。
- 命令归属按规范改为 mechanical-only 后，跨域（`cad2d`/`bim`/`concept`）的 BOM 行编辑、`THICKEN`
  与表格 CSV 导出会在前端准入（命令行补全/ribbon/快捷键/唯一 IPC 入口）被 `command.domain` 拒绝；
  这是预期行为。未配置域（`null`/`undefined`）仍按历史规则放行。
- 真实宿主运行时、界面视觉、其它平台/GPU 均未验证（非本轮范围）。
