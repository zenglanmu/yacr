# 机械设计域 UI / 能力复刻第 137 轮验证 — lane `doccleanup`（2026-12-27）

分支 `solidworks/r137-doccleanup`（基于 main `2ac8197ed`，含第 136 轮全部工作）。
本 lane 只做陈旧文档/死常量/无引用 i18n 键清理，不改任何行为。**所有验证由主控运行；本文件所列命令均由本 lane 标为 NOT RUN**（本 lane 未运行 cargo / npm / tsc / 截图 / check-i18n / check-file-size）。

## 1. 清理清单（旧 → 新）

| # | 文件 | 旧 | 新 |
|---|---|---|---|
| 1 | `crates/cad-app/src/app_hole.rs`（仅模块 doc 第 16 行） | `` `THREAD M3\|M4\|M5\|M6\|M8\|M10\|M12\|M16\|M20` sets `thread_standard` as well ``（旧 9 个粗牙名清单，已与表漂移） | `` A `THREAD <standard>` naming one of the 20 ISO metric coarse/fine designations in `app_hole/thread.rs`'s `METRIC_THREADS` (9 bare `M<d>` coarse names plus 11 `M<d>x<pitch>` fine names; the table is the single source) sets `thread_standard` as well ``；行为句（解析顺序 / tap-drill 1e-6 / `hole.thread_standard` / nominal 携带）保持不变，不逐名列全以免再次与表漂移 |
| 2 | `crates/cad-app/src/app_hole/thread.rs` | — | **未改动**（仅作为事实来源读取：`METRIC_THREADS: [MetricThread; 20]`；9 粗牙 `M3/M4/M5/M6/M8/M10/M12/M16/M20` + 11 细牙 `M3x0.35/M4x0.5/M5x0.5/M6x0.75/M8x1/M10x1.25/M12x1.25/M14x1.5/M16x1.5/M18x1.5/M20x1.5`） |
| 3 | `apps/desktop-ui/src/domains/mechanical/ribbon.ts` 第 58-59 行 | `/** The shared "no drawing/sheet model" sentence. */` + `const NO_DRAWING = 'mechanical.pending.drawing';`（只声明未使用，0 引用；文案对工程图已过时） | 两行删除。`NO_ASSEMBLY`（第 57 行，`mechanical.new_part` 使用）及其注释保持不动 |
| 4 | `crates/cad-ui-core/i18n/zh-CN.json` 第 5704 行 | `"mechanical.pending.drawing": "工程图操作需要一张活动图纸：先用 MAKEDRAWING 创建图纸。",` | 删除该键（仅此一行）；`mechanical.pending.assembly` / `mechanical.pending.kernel` / `mechanical.pending.material` 及其它键不动 |
| 5 | `crates/cad-ui-core/i18n/en.json` 第 5704 行 | `"mechanical.pending.drawing": "Drawing commands need an active sheet: create one with MAKEDRAWING first.",` | 同上，两目录成对删除；键数各 `10998 → 10997`，键集保持完全一致 |
| 6 | `apps/desktop-ui/src/domains/assembly/mate-types.ts` 7-11 行注释（仅注释） | `face/edge lock, cylindrical-or-conical-face concentric, cylinder/plane-only tangent, face/plane-only symmetric` | `face/edge lock, concentric on axes/axis-sphere-centre/sphere-centre-sphere-centre, tangent on planes, cylinders, cones and spheres (see the host validator for the exact supported pairs), and face/plane-only symmetric`（按 `assembly/mate_tangent.rs` 模块 doc：平面–柱/锥/球、柱–柱、柱–球、锥–球、球–球 等；同轴心按 `assembly_mate.rs` 轴–轴/轴–球心/球心–球心；具体对以宿主校验为权威）。无逻辑改动 |

## 2. grep 证据（编辑前）

- `NO_DRAWING`：`apps/desktop-ui/src` + `apps/desktop-ui/test` 仅 1 处命中 → `src/domains/mechanical/ribbon.ts:59` 的声明本身（0 引用）。
- `mechanical.pending.drawing`（全仓）：
  - 源码：仅 `apps/desktop-ui/src/domains/mechanical/ribbon.ts:59`（常量声明）；
  - i18n：`crates/cad-ui-core/i18n/zh-CN.json:5704`、`en.json:5704`；
  - 测试：`apps/desktop-ui/test/pending-copy.test.ts`（5/17/59/60/68 行）、`apps/desktop-ui/test/ui-copy-clean-batch9.test.ts`（94/247-252 行）；
  - 文档（历史记录，保留不动）：`docs/compatibility.md`、`docs/mechanical-command-target.md`、`docs/validation-mechanical-ui-r133*.md`。
  - `crates` 下除 i18n 外 0 命中（无 Rust 代码/测试引用该键名）。
- `10998`（测试）：仅 `apps/desktop-ui/test/pending-copy.test.ts`（14/42 行）；`docs/` 历史记录不动。
- 其它测试（`domain-pending-copy.test.ts`、`mechanical-copy-clean.test.ts`）只引用 `mechanical.pending.assembly`，不涉及本键，未改。

## 3. grep 证据（编辑后）

```text
$ grep -rn "mechanical\.pending\.drawing" apps/desktop-ui/src apps/desktop-ui/test crates --include=*.rs --include=*.ts --include=*.tsx --include=*.json
(0 matches)
$ grep -rn "mechanical\.pending\.drawing" crates/cad-ui-core/i18n
0 in i18n
$ grep -rn "NO_DRAWING" apps/desktop-ui
apps/desktop-ui/test/pending-copy.test.ts:9:// `NO_DRAWING` constant in `ribbon.ts` was declared but never referenced) are
（仅注释说明，无代码引用）
$ python3 -c 'json.load(...)'  # 只读解析核对
zh-CN 10997 assembly.mates.pending=True
en    10997 assembly.mates.pending=True
```

- `apps/desktop-ui/src`：0 处 `mechanical.pending.drawing`。
- `apps/desktop-ui/test`：0 处键名文本（`pending-copy.test.ts` 的 `DELETED` 用 `['mechanical.pending', 'drawing'].join('.')` 拼接，避免测试自命中；文件头注释不写完整键名）。
- 两 i18n 文件可解析、键集一致、各 10997 键；`assembly.mates.pending` 保留（两目录）。

## 4. 测试同步（旧 → 新）

### `apps/desktop-ui/test/pending-copy.test.ts`

| 项 | 旧 | 新 |
|---|---|---|
| 头注释 | “两键仍被 UI 命名（`mechanical.pending.drawing` in `ribbon.ts` + `assembly.mates.pending` in `MateList.tsx`）” | 只保留 `assembly.mates.pending`；说明 `NO_DRAWING` 已删且 8 个旧 pending 键 + 该 drawing 键移除 |
| `TOTAL_KEYS` | `10998` | `10997`（两个目录各断言长度） |
| `UPDATED` | `mechanical.pending.drawing` + `assembly.mates.pending` 两项精确文案 | 仅 `assembly.mates.pending` 精确文案（zh/en 原文不变）；DEV 词正则不变 |
| `DELETED` | 8 个键 | 9 个键（新增 `['mechanical.pending', 'drawing'].join('.')`） |
| 测试 1 | `both catalogs keep the same 10998-key set...` | `...10997-key set...`（键集一致 + 各 10997） |
| 测试 2 | `the two still-referenced pending keys state...`（含 `mechanical.pending.drawing` 的 zh `/活动图纸/`、en `/active sheet/` 断言） | `the kept pending key states the real current capability`（只测 `assembly.mates.pending` 精确文案 + DEV + `/同轴心配合支持/`、`/Concentric mates align/`；原 drawing 的两条正则随键删除） |
| 测试 3 | 源码仍引用两键（`ribbon.ts` + `MateList.tsx`） | 源码仍引用 `assembly.mates.pending`（仅 `MateList.tsx`；不再断言 `ribbon.ts`） |
| 测试 4 | 8 个 stale 键在两目录 `undefined` | 9 个 stale 键在两目录 `undefined`（新增 drawing 键） |
| 测试 5 | 8 个 stale 键在 src/test 0 引用 | 9 个 stale 键在 src/test 0 引用（含 drawing 键；断言保留，未放宽） |

### `apps/desktop-ui/test/ui-copy-clean-batch9.test.ts`

| 项 | 旧 | 新 |
|---|---|---|
| `KEYS` 列表 | 116 项（含 `'mechanical.pending.drawing'`） | 115 项（移除该键，其余 115 项不动） |
| `KEYS.length` 断言 | `116` | `115` |
| “measurement and mechanical-pending copy keeps their real capability limits” 测试 | 6 条针对 `zh/en['mechanical.pending.drawing']` 的正则断言 | 删除这 6 条（键已不存在）；`mechanical.pending.kernel` 与 `assembly.mates.pending` 断言全部保留；键不存在的保证由 `pending-copy.test.ts` 的 DELETED 测试承担（本文件不写完整键名，避免自命中扫描） |

说明：主控任务描述里写 “KEYS 118→117”，实际当前基线（r133 后）为 **116**，故本轮为 **116 → 115**；其它引用键/总数的测试经全量 grep 确认无（仅上述两份）。

## 5. 主控验证命令（全部 NOT RUN，由主控执行）

```bash
cd apps/desktop-ui
node --test test/pending-copy.test.ts test/ui-copy-clean-batch9.test.ts   # NOT RUN
npm test                                                                   # NOT RUN（tsc --noEmit + node --test test/*.test.ts）
npm run build                                                              # NOT RUN
cd ../..
python3 scripts/check-i18n.py                                              # NOT RUN（预期 10997 keys, 2 catalogs）
python3 scripts/check-file-size.py                                         # NOT RUN
```

- 本轮不改 Rust 逻辑：`app_hole.rs` 仅模块 doc，无需重跑 `cargo test -p cad-app`（若要核对文档断言，可 grep `app_hole.rs` 是否被测试按文本扫描；`metric`/`thread` 测试按行为断言，不依赖该清单文本）。
- 本轮不改任何 UI 逻辑/渲染，不需要截图/宿主探针。

## 6. 风险点 / 边界

1. **文档与表漂移**：`app_hole.rs` 模块 doc 改为“20 个标准名并指向 `METRIC_THREADS`”，未逐名列举；若日后表增删条目，doc 中的“20”仍需人工同步（但不会再与具体名单漂移）。`thread.rs` 自身模块 doc 未改动。
2. **`mechanical.pending.assembly` 注释**：`ribbon.ts:56` 仍写 `/** The shared "no assembly model" sentence. */`，而该键文案（r133 起）已表述装配支持零部件/配合；该注释与 `NO_DRAWING` 无关，按本 lane 范围（只清理 NO_DRAWING 相关项）未改，属可选的后续注释清理。
3. **`mechanical.pending.material`**：同文件相邻键仍存在且未在本 lane 范围（不确认是否仍被引用），未动。
4. **历史文档**：`docs/validation-mechanical-ui-r133-pendingcopy.md`、`docs/compatibility.md` 等处仍保留旧键名/旧计数 10998 作为历史记录，未改（范围限制）。
5. **tsc**：`test/*.ts` 不参与 tsc；`pending-copy.test.ts` 为纯 JS 体，改动不含类型语法。
6. **行数/命名**：所有改动文件远低于 1000 行；未新增文件命名问题（仅新增本验证文档）。
7. `apps/desktop-ui/src/domains/assembly/mate-types.ts` 注释只改文案，不改导出/数组/行为；grep `cylinder/plane-only tangent` / `cylindrical-or-conical-face concentric` 在 `apps/` 与 `crates/` 0 命中，仅历史验证文档 `docs/validation-mechanical-ui-r117-sphereconcentric.md` 提及，无需同步测试。
