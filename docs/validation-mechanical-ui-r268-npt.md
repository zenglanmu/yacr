# 机械设计域能力复刻第 268 轮 lane 记录（`npt`，2026-12-28）

分支 `solidworks/r268-npt`（基于 main `75be0d9dc`，含前 267 轮全部工作）。
本文件是子智能体 lane 的实现与测试设计记录；**本轮 lane 未运行任何 cargo test / cargo build /
cargo check / cargo fmt / clippy / npm test / npm run build / tsc / 门禁 / 截图命令，所有验证均为
NOT RUN**，由主控在工作树运行后回填结果。

## 1. 目标与实现

`HOLE ... THREAD` 的标准螺纹表从 67 项（26 公制 + 23 英寸 + 9 BSPP/ISO 228 平行管螺纹 G +
9 BSPT/ISO 7-1（BS 21）锥管螺纹 R）增至 **76 项**（26 公制 + 23 英寸 + 9 BSPP `G` +
9 BSPT `R` + 9 NPT/ASME B1.20.1 锥管螺纹）；自定义 `M<major>x<pitch>` /
`Tr<major>x<pitch>` 行为保持不变。无新命令 ID、无 schema / `.ymodel` minor 变更、无插件 /
依赖新增、i18n 键数保持 **11106**。

### 1.1 NPT（ASME B1.20.1）表数据

| 规范名 | 公称外径 nominal mm | 推荐底孔 tap_drill mm |
|---|---:|---:|
| `NPT1/8` | 10.287 | 8.334 |
| `NPT1/4` | 13.716 | 11.113 |
| `NPT3/8` | 17.145 | 14.684 |
| `NPT1/2` | 21.336 | 18.259 |
| `NPT3/4` | 26.670 | 23.416 |
| `NPT1` | 33.401 | 29.369 |
| `NPT1-1/4` | 42.164 | 38.1 |
| `NPT1-1/2` | 48.260 | 44.45 |
| `NPT2` | 60.325 | 56.356 |

- Host 单源：`crates/cad-app/src/app_hole/thread.rs` 新增
  `NPT_THREADS: [PipeThread; 9]`（复用既有 `PipeThread{name, nominal, tap_drill}` 结构，
  不新增类型）与 `npt_thread` 查询；`thread_standard` 依次查公制 → 英制 → BSPP `G` 表 →
  BSPT `R` 表 → NPT 表，返回 `(canonical name, nominal, tap_drill)`。`G`、`R`、`NPT` 三表
  **分开**：同公称/近公称但底孔不同（如 `G1/2` 19.0、`R1/2` 18.5、`NPT1/2` 18.259）。
- 匹配规则：所有表均 `eq_ignore_ascii_case(name.trim())`；`NPT`/`npt` 大小写不敏感
  （`npt1/2`、`npT1/2`、`Npt3/4` → `NPT1/2`/`NPT3/4`），仅接受规范斜杠/连字符拼写。
  `NPT1/16`、`NPT1/2x`、`NPT`、`NPT1.1/4`、`NPT1.1/2`、`NPT1/2-14`、`NPTx1`、
  `NPT1/2x1`、`NPT-1/2` 不在表中，`thread_standard` 返回 `None`，custom 解析（`M`/`Tr`
  前缀）也不命中，得到 `hole.thread`；NPT 名不进入自定义 M/Tr 解析，M/Tr/G/R/NPT 互斥。
  名称无空格（`NPT 1/2` 不是合法 token）。
- 底孔校验：主孔直径必须等于 `tap_drill`（容差 `1e-6`），否则 `hole.thread_standard`
  （文案沿用 `"{canonical} needs the {:.2} tap-drill hole diameter, got {:.2}"`，如
  `NPT1/2` 报 `18.26`）；校验先于选择/内核调用，零写入零 kernel 调用。
- 装饰构造圆：半径 = `nominal / 2`，仍为孔顶面世界 +Z 的构造 `CIRCLE`，装饰
  `hole.thread` 诊断文案不变（`cosmetic thread Ø{nominal} (construction circle) at the hole top`）。
- 错误文案：`hole.thread` 的可用名单在既有 M/Tr/G/R 名单后追加
  `an NPT taper pipe thread NPT1/8, NPT1/4, NPT3/8, NPT1/2, NPT3/4, NPT1, NPT1-1/4, NPT1-1/2, NPT2`
  （grammar 与 host 两处）；原 M36x3 / 1-1/4-12 / G 名单 / R 名单 / 自定义 M/Tr 说明保持。

### 1.2 文件改动与行数

| 文件 | 行数 | 改动 |
|---|---:|---|
| `crates/cad-app/src/app_hole/thread.rs` | 836 → **908** | 新增 `NPT_THREADS`（9 项，复用 `PipeThread`）与 `npt_thread`；`thread_standard` 在 `R` 表后查 NPT 表；模块/结构文档 76 项与 G/R/NPT 分表；`hole.thread` 名单加 NPT |
| `crates/cad-app/src/app_hole.rs` | 891（不变） | 仅顶层文档：67→76，说明 `NPT_THREADS` 9 项、NPT 规则、G/R/NPT 分表、NPT 不进自定义 |
| `crates/cad-app/src/command_payload/payload_extra/hole.rs` | 115 → **120** | `HoleInput` 文档：标准表加 9 个 NPT 名与分表规则 |
| `crates/cad-ui-core/src/session/commands/hole_grammar.rs` | 627 → **661** | `NPT_THREAD_NAMES`（9 项）；`npt_thread_name`；`thread_standard_name` 追加 NPT；`parse_thread` 错误名单加 NPT；文档 |
| `crates/cad-ui-core/src/session/drawing_arguments/hole_argument.rs` | 45 → **47** | 顶层文档：标准名加 NPT 9 项与分表规则 |
| `crates/cad-ui-core/i18n/en.json` / `zh-CN.json` | 键数 11106 不变 | 仅 `hole.hint` 名单追加 NPT（英文 `; NPT taper pipe ...`、中文 `；NPT 锥管螺纹 ...`） |
| `apps/desktop-ui/src/domains/mechanical/hole.ts` | 375 → **405** | 新增 `NPT_THREADS`（9 项）、`nptThread`；`THREAD_STANDARDS` 26+23+9+9+9=76；`threadStandard` 通过总表大小写不敏感命中 NPT；`holeCommand` 复用 `threadStandard` 自动校验主孔=tapDrill；注释 |
| `apps/desktop-ui/src/commands/argument-hole-grammar.ts` | 131 → **140** | `NPT_THREAD_NAMES` + `isThreadValue` 接受 NPT（大小写不敏感）；注释 |
| `apps/desktop-ui/src/domains/mechanical/HolePanel.tsx` | 283 → **284** | 仅注释（下拉仍 `THREAD_STANDARDS.map`，自动 76 项；选择标准填 thread=规范名、diameter=tapDrill 的既有逻辑不变） |
| `crates/cad-app/src/tests/drawing/mod.rs` | 738 → **740** | 注册 `mod hole_thread_npt;` |
| `crates/cad-ui-core/src/session/tests/tests_commands.rs` | 128 → **129** | 注册 `mod hole_npt_thread_arguments;` |
| `AGENTS.md` | 1 句 | 第 348 行 HOLE THREAD 句：67→76，追加 NPT 表数据/底孔/NPT 规则/G/R/NPT 分表/NPT 不进自定义 |
| 新 `crates/cad-app/src/tests/drawing/hole_thread_npt.rs` | **418** | Host NPT 合同测试 6 项 |
| 新 `crates/cad-ui-core/src/session/tests/tests_commands/hole_npt_thread_arguments.rs` | **240** | 语法层 NPT 合同测试 5 项 |
| 新 `apps/desktop-ui/test/mechanical-hole-npt-thread.test.ts` | **248** | 前端 NPT 测试 6 项 |

未触碰 `docs/compatibility.md`、`docs/mechanical-command-target.md`（由主控写）以及
998/999/989/984/968/957/900/859 等边缘文件；`apps/desktop-ui/test/mechanical-hole.test.ts`
996 → **998** 行（仍 ≤1000，距上限 2 行，后续断言应新文件）。

### 1.3 旧测试同步（旧 → 新，逐个）

| 文件 | 旧 | 新 |
|---|---|---|
| `crates/cad-app/src/tests/drawing/hole_thread_standard_more.rs` | 文档 “all 67 ... (26 ... 23 ... 9 BSPP ... 9 BSPT ...)” | “all 76 ... (26 ... 23 ... 9 BSPP ... 9 BSPT ... 9 NPT ...)”，注明 r268 NPT；新增 `NPT` 镜像（9 项） |
| 同上 | `all_sixty_seven_standard_threads_accept_their_tap_drill_and_append_the_nominal_circle`，循环 `METRIC.chain(INCH).chain(PIPE).chain(BSPT)` | `all_seventy_six_standard_threads_accept_their_tap_drill_and_append_the_nominal_circle`，循环再 `.chain(NPT)` |
| 同上 | `all_sixty_seven_standard_threads_refuse_a_wrong_tap_drill_outside_the_tolerance`，循环同上 | `all_seventy_six_...`，循环再 `.chain(NPT)` |
| 同上 | `the_tables_cover_every_listed_addition_with_its_exact_tap_drill` 只查 26/23/9/9 与 67 | 追加 `NPT` 逐项断言、`NPT.len()==9`、`26+23+9+9+9==76` |
| 同上 | `new_standards_are_case_insensitive_and_report_the_canonical_name` 32 组 | 追加 9 个 NPT 大小写/规范名错误文案用例（`npt1/8`→`NPT1/8`、`npT1/2`→`NPT1/2`、`NPT1-1/4`、`NPT2` 等） |
| 同上 | 未知名单 `[M22, 1-1/2-6, 3/4-8, 1-1/4-8, G1/16, G1.1/4, R1/16, R1.1/4, R1/2-14]`；消息只断 M36x3 / 1-1/4-12 / G1-1/2 / R1-1/2 / R2 | 追加 `NPT1/16`、`NPT1.1/4`、`NPT1/2-14`；追加 `text.contains("NPT1-1/2")`、`text.contains("NPT2")`；注释 “three tables” → “five tables” |
| `crates/cad-app/src/tests/drawing/hole_thread_custom.rs` | 文档 “outside the 67-name standard tables” | “outside the 76-name standard tables” |
| `crates/cad-app/src/tests/drawing/hole_thread_trapezoidal.rs` | 文档 “outside the 67-name standard tables” | “outside the 76-name standard tables” |
| `crates/cad-ui-core/.../hole_thread_fine_arguments.rs` | 文档只到 r267；测试名 `...all_sixty_seven_standard_names...`；`assert_eq!(metric.len() + inch.len() + pipe.len() + bspt.len(), 67)` | 文档追加 r268；测试名 `...all_seventy_six_standard_names...`；新增 `npt: [(&str, f64); 9]`，`metric/inch/pipe/bspt/npt.len()` 分别 26/23/9/9/9 且合计 76，循环追加 `npt`；新增最大 `NPT2` 解析断言（`thread_standard=="NPT2"`, `thread_nominal==60.325`） |
| 同上 | 2 处错误消息子串结束于 `... R2` | 2 处子串追加 `, an NPT taper pipe thread NPT1/8, NPT1/4, NPT3/8, NPT1/2, NPT3/4, NPT1, NPT1-1/4, NPT1-1/2, NPT2` |
| `crates/cad-ui-core/.../hole_thread_arguments.rs` | 1 处错误消息子串结束于 `... R2` | 追加 NPT 名单子串 |
| `crates/cad-ui-core/.../hole_custom_thread_arguments.rs` | 1 处错误消息子串结束于 `... R2` | 追加 NPT 名单子串 |
| `apps/desktop-ui/test/mechanical-hole.test.ts` | `THREAD_STANDARDS.length === 67`；名字序列 = metric+inch+PIPE+BSPT；`67-name`；两条 “all 67 standards” 描述 | 导入 `NPT_THREADS`；76（`26 metric plus 23 unified inch plus 9 BSPP plus 9 BSPT plus 9 NPT pipe`）；名字序列追加 `...NPT_THREADS.map(...)`；`76-name`；两条描述改 “the metric and inch standards”（NPT 由新测试断言） |
| `apps/desktop-ui/test/mechanical-hole-pipe-thread.test.ts` | 标题/注释 “67 standards”；`slice(-18, -9)` 取 G；面板标题/断言 67 | 76；`slice(-27, -18)` 断言 G 表位于 metric+inch 与 R/NPT 表之间；面板标题/断言 76 |
| `apps/desktop-ui/test/mechanical-hole-bspt-thread.test.ts` | 标题/注释 “67 standards”；`slice(-9)` 取 R；面板标题/断言 67 | 76；`slice(-18, -9)` 断言 R 表位于 G 与 NPT 之间；面板标题/断言 76 |
| `apps/desktop-ui/test/mechanical-hole-custom-thread.test.ts` | 标题 “stay 67 names”；`length === 67`；面板标题 “67-name” | “stay 76 names”；`length === 76`；面板标题 “76-name” |
| `apps/desktop-ui/test/mechanical-hole-trapezoidal-thread.test.ts` | 同上 67 | 同上 76 |
| `apps/desktop-ui/test/mechanical-hole-sharp.test.ts` | `THREAD_STANDARDS.length === 67` | 76（`... plus 9 BSPP plus 9 BSPT plus 9 NPT pipe`） |

## 2. 新测试矩阵（NOT RUN）

### 2.1 Host `crates/cad-app/src/tests/drawing/hole_thread_npt.rs`（418 行，6 项）

1. `npt1_2_accepts_tap_drill_18_259_and_appends_the_nominal_circle`：
   `NPT1/2` 18.259 成功；revision +1、stored shell 7、内核调用、实体 +1、构造圆半径
   `21.336/2`、outcome objects `[BODY, circle]`、`hole.thread` 对象与逐字文案
   `cosmetic thread Ø21.336 (construction circle) at the hole top`；一次 UNDO 恢复 pre-hole
   体、移除圆、实体数复原、`!can_undo`。
2. `all_nine_npt_pipe_threads_accept_their_tap_drill_and_append_the_nominal_circle`：
   9 项在各自底孔通过并校验 revision/壳/内核调用/构造圆半径/outcome/诊断；再点检
   `NPT1/8` 10.287/8.334、`NPT1-1/4` 42.164/38.1、`NPT2` 60.325/56.356。
3. `npt_threads_refuse_the_wrong_tap_drill_with_zero_writes`：
   9 项底孔 +1e-5 → `hole.thread_standard`、含规范名、无 revision/实体/undo/kernel/circle；
   `NPT1/2` 19.0 → 精确消息
   `hole.thread_standard: NPT1/2 needs the 18.26 tap-drill hole diameter, got 19.00`；
   `NPT1/2` 18.259+5e-7 通过、18.259+2e-6 拒绝（1e-6 容差）。
4. `npt_pipe_names_are_case_insensitive_and_report_the_canonical_name`：
   9 组大小写/空白/混合前缀（`npt1/8`、` npt3/8 `、`npT1/2`、`Npt3/4`、`npt1-1/4` 等）成功；
   错底孔后错误消息报规范名（`npT1/2`→`NPT1/2` 等）并零 kernel/无圆。
5. `npt_unknown_names_are_hole_thread_refusals_and_never_enter_custom_parsers`：
   `NPT1/16`、`NPT1/2x`、`NPT`、`NPT1.1/4`、`NPT1.1/2`、`NPT1/2-14`、`npt1/16`、`NPTx1`、
   `NPT1/2x1`、`NPT-1/2` → `hole.thread:`、含 `unknown thread designation` 与
   `NPT taper pipe thread`/NPT1/8/NPT1-1/2/NPT2，零写入/无 kernel/无 circle。
6. `bspp_bspt_and_npt_keep_their_own_tap_drills`：
   `G1/2` 19.0 仍成功且半径 `20.955/2`；`R1/2` 18.5 仍成功且半径 `20.955/2`；
   `NPT1/2` 18.259 成功且半径 `21.336/2`；`NPT1/2` 用 19.0/18.5 被拒（各自精确消息）；
   `R1/2` 用 18.259 被拒并报 `R1/2 ... 18.50 ... 18.26`（三表独立、互不串表）。

### 2.2 cad-ui-core `.../hole_npt_thread_arguments.rs`（240 行，5 项）

1. `npt_threads_parse_on_all_three_forms_with_canonical_case`：
   `1 2 18.259 12 THREAD NPT1/2`、`npt1/2` THROUGH、`npT1/2`、CBORE 组合、`POINT`/`FACE`；
   `thread_standard=="NPT1/2"`、`thread_nominal==21.336`、form 标志正确。
2. `all_nine_npt_pipe_names_parse_with_their_nominal_and_form_flags`：
   9 项 × explicit/POINT/FACE；`THROUGH` 保持 `depth=None`；`CSINK 24 90 THREAD npT1/2`
   规范化。
3. `npt_name_case_variants_are_accepted_and_canonicalised`：
   9 组 `npt1/8`/` npt1/4 `…`npT1/2`/`nPt3/4`/`npt2` 在 explicit/POINT 上规范化。
4. `npt_threads_never_enter_the_custom_parsers_and_stay_separate_from_bspp_and_bspt`：
   `NPT1/2` 走表且 nominal 21.336；`G1/2`/`R1/2` 仍各自 20.955；`M20x1.5`/`Tr20x2`
   仍走 custom 且不被破坏。
5. `unknown_and_non_canonical_npt_names_are_hole_thread_refusals`：
   `NPT1/16`、`NPT1/2x`、`NPT`、`NPT1.1/4`、`NPT1.1/2`、`NPT1/2-14`、`npt1/16`、`NPTx1`、
   `NPT1/2x1`、`NPT-1/2` → `hole.thread:` 且含 `NPT taper pipe thread`、NPT1/8/NPT1-1/2/NPT2；
   explicit 与 POINT 均拒绝。

### 2.3 前端 `apps/desktop-ui/test/mechanical-hole-npt-thread.test.ts`（248 行，6 项）

1. `the nine NPT pipe rows mirror the host table and total 76 standards`：
   `NPT_THREADS` 9 行与 Host 表逐值相等；`THREAD_STANDARDS.length===76`；末 9 名为 NPT 表；
   `threadStandard('NPT1/2'/'NPT1/8'/'NPT1-1/4'/'NPT1-1/2'/'NPT2')` 字段；`metricThread`/
   `inchThread`/`pipeThread`/`bsptThread` 对 NPT 返回 null，`nptThread` 命中 NPT、对 G/R
   返回 null；G/R/NPT 分表（G1/2 19、R1/2 18.5、NPT1/2 18.259）。
2. `npt names resolve case-insensitively and refuse non-canonical spellings`：
   9 组大小写/空白命中；`NPT1/16`/`NPT1/2x`/`NPT`/`NPT1.1/4`/`NPT1.1/2`/`NPT1/2-14`/
   `NPTx1`/`NPT1/2x1`/`NPT-1/2` 返回 null；G1/2、R1/2、M/Tr 仍解析；
   `customMetricThread('NPT1/2')`/`customTrapezoidalThread('NPT1/2')` 为 null。
3. `the hole builder accepts npt standards only at their tap drill`：
   9 项 `holeCommand` 输出 `HOLE 0 0 <tapDrill> 5 THREAD <name>`；小写输入写规范名；
   错底孔返回 null；`npT1/2` 规范化为 `NPT1/2`；`NPT1/2` 用 19/18.5 拒绝，
   `G1/2`/`R1/2` 用 18.259 拒绝；`NPT1-1/4` 38.1、`NPT2` 56.356 输出；
   `POINT`/`FACE`/CBORE/CSINK 组合。
4. `the hole argument grammar admits npt names and refuses damaged ones`：
   10 个接受输入（含小写、`npT1/2`、POINT/FACE/CBORE/CSINK）、7 个拒绝输入
   （NPT1/16、NPT1/2x、NPT、NPT1.1/4、NPT1/2-14 等）。
5. `the hole tray panel select covers 76 names and fills the tap drill`：
   源码仍 `THREAD_STANDARDS.map`、option、`setThread(standard.name)`、
   `setDiameter(String(standard.tapDrill))`；面板不直接引用 `NPT_THREADS`；76 项。
6. `the hole hints mention the NPT taper pipe names without new keys`：
   英/中 `hole.hint` 含完整 NPT 名单；双语键集合相等且键数各为 11106。

## 3. 主控验证命令（NOT RUN）

```bash
cargo test -p cad-app --lib hole
cargo test -p cad-ui-core --lib hole
cargo check -p cad-app -p cad-ui-core --all-targets --locked
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust -p cad-kernel-solidcore -p cad-cli-tools --all-targets --locked -- -D warnings
cargo fmt --all -- --check
(cd apps/desktop-ui && npm test && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
python3 scripts/check-command-docs.py
python3 scripts/check-architecture.py
```

## 4. 风险点 / 边界

- `thread.rs` 836→908 行、`hole_grammar.rs` 627→661、`hole.ts` 375→405、
  `mechanical-hole.test.ts` 996→**998**，均 ≤1000 但后者距上限仅 2 行；后续轮次断言应进新测试文件。
- 新增 `NPT_THREADS` 复用 `PipeThread` 结构，与 `PIPE_THREADS`/`BSPT_THREADS` 分表；
  G/R/NPT 底孔不同（`G1/2` 19.0、`R1/2` 18.5、`NPT1/2` 18.259）由各自表项独立校验，
  无合并/覆盖。
- NPT 表与 BSPP/BSPT 表的公称值不同（例如 `NPT1/2` 21.336 vs `G1/2`/`R1/2` 20.955，
  `NPT1/8` 10.287 vs 9.728），装饰构造圆半径均为 `nominal/2`；测试以精确圆半径与
  `hole.thread` 消息验证表项不被复用。
- 错误消息两处（host `thread.rs` 与 grammar `hole_grammar.rs`）已同步追加 NPT 名单；测试断言
  保持旧 M/Tr/G/R 子串并追加 NPT，避免遗漏任一处的文案偏差。
- 本轮未运行任何验证命令；`cargo fmt --check` 的最终格式与 `clippy -D warnings` 由主控确认。
- `NPT 1/2`（带空格）不是合法标准名（名称无空格；语法按 whitespace 拆 token，会落到
  `hole.invalid_payload` 或多余的 THREAD 参数，而不是 `hole.thread`）；本轮测试只覆盖
  无空格的未知拼写 `NPT`/`NPT1/16` 等为 `hole.thread`。
- Host 对标准名仍不校验 `thread_nominal` 是否与表内公称一致（沿用既有标准路径；语法/前端
  填表内公称）；`NPT` 名字仅接受规范斜杠/连字符拼写与 `NPT`/`npt` 大小写变体。

## 主控验证（2026-12-29）

- `cargo fmt --all` 格式化 `hole_thread_npt.rs`/`hole_npt_thread_arguments.rs`；`cargo fmt --all -- --check` 通过。
- 主控验证：`cad-app --lib hole` 230 passed、`cad-ui-core --lib hole` 57、`cad-app --lib` 5536 / 3 ignored、`cad-ui-core --lib` 1637 / 1 ignored、10-crate clippy、fmt、`npm test` 6791 / 0 failed（含 tsc）、`npm run build` OK、门禁（i18n 11106、file-size 7524、architecture 42）通过。
