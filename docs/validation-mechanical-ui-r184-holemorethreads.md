# 第 184 轮机械设计域：`HOLE ... THREAD` 追加 6 个公制 + 8 个英制标准（30→44）

分支：`solidworks/r184-holemorethreads`（工作树
`/home/zenglanmu/sources/rust/yacr-worktrees/r184-holemorethreads`，基于 main
`2a1e0a803`，含第 183 轮全部工作）。第 120/122/134 轮公制 20 个、第 163 轮英制 10 个
保持不变，本轮新增公制 6 个 + 英制 8 个，标准总数 30→**44**。

**本 lane 的编译、测试、check、clippy、前端测试/构建/tsc、截图与门禁脚本全部
NOT RUN**：只编辑了源码、测试、i18n 与本文档，所有验证由主控统一运行。运行事实全部
NOT VERIFIED。

## 范围

- `HOLE ... THREAD <standard>` 追加 14 个标准规格；既有 30 个（20 公制 + 10 英制）
  表值、顺序、校验、诊断与构造圆行为逐字不变。
- 公制 6 个追加在 `M20x1.5` 之后：`M24`、`M24x2`、`M30`、`M30x2`、`M36`、`M36x3`。
- 英制 8 个追加在 `5/8-11` 之后：`3/4-10`、`3/4-16`、`7/8-9`、`7/8-14`、`1-8`、
  `1-12`、`1-1/4-7`、`1-1/4-12`。
- 目录客户端选项 / 语法接受列表 / 错误消息列表顺序统一为「26 公制后 18 英制」。
- 宿主校验顺序不变：标准名解析（未知 → `hole.thread`）→ 主孔 `diameter` 与
  `tap_drill` 差 `> 1e-6`（→ `hole.thread_standard`，在 nominal 校验之前）→ 既有
  nominal 有限/正/`<= 1_000_000`（→ `hole.thread`）与 `nominal <= 主孔直径`
  （→ `hole.thread_diameter`）。数值 `THREAD <nominal>` 行为完全不变
  （`thread_standard = None`，无底孔校验）。
- 无 schema / `.ymodel` minor 变化：`thread_standard` 只存在于进程内 `HoleInput`，不持久化；
  未新增命令名/命令 ID、未新增 i18n 键（键集 **11024** 不变）、未改依赖/patch/诊断码。
- `pitch` 只文档化（公制为给定螺距；英制 `25.4 / TPI`，不参与校验）；`tap_drill` 用
  标准钻头直径换算 mm；构造圆半径 `nominal / 2`、`hole.thread` 成功诊断、事务/撤销均
  沿用既有逻辑，仅扩表。
- `AGENTS.md` 无 HOLE/螺纹数量描述，无需同步；`docs/compatibility.md` 历史行未改。

## 标准表（唯一权威：Rust `crates/cad-app/src/app_hole/thread.rs`）

新增公制 6 行（公称、螺距、底孔钻径单位 mm）：

| 名称 | 公称直径 | 螺距 | 底孔钻径 |
|---|---|---|---|
| M24 | 24.0 | 3.0 | 21.0 |
| M24x2 | 24.0 | 2.0 | 22.0 |
| M30 | 30.0 | 3.5 | 26.5 |
| M30x2 | 30.0 | 2.0 | 28.0 |
| M36 | 36.0 | 4.0 | 32.0 |
| M36x3 | 36.0 | 3.0 | 33.0 |

新增英制 8 行（公称 = 英寸 × 25.4；底孔 = 标准钻头英寸 × 25.4）：

| 名称 | 公称直径 (mm) | 螺距 | 底孔钻径 (mm) | 标准钻头 |
|---|---|---|---|---|
| 3/4-10 | 19.05 | `25.4 / 10.0` | 16.66875 | 21/32 in |
| 3/4-16 | 19.05 | `25.4 / 16.0` | 17.859375 | 45/64 in |
| 7/8-9 | 22.225 | `25.4 / 9.0` | 19.446875 | 49/64 in |
| 7/8-14 | 22.225 | `25.4 / 14.0` | 20.6375 | 13/16 in |
| 1-8 | 25.4 | `25.4 / 8.0` | 22.225 | 7/8 in |
| 1-12 | 25.4 | `25.4 / 12.0` | 23.415625 | 59/64 in |
| 1-1/4-7 | 31.75 | `25.4 / 7.0` | 28.178125 | 1-7/64 in |
| 1-1/4-12 | 31.75 | `25.4 / 12.0` | 29.765625 | 1-11/64 in |

- 新英制 `tap_drill` 按标准钻头英寸 × 25.4 的精确小数写入（不做 4 位舍入）；
  旧英制表值（如 `1/4-20` 5.1054、`1/4-28` 5.4102）保持原四舍五入值不变。
- 公制旧 20 行（`M3`..`M20x1.5`）与英制旧 10 行（`1/4-20`..`5/8-11`）逐字未变。

## 同步点

### 1. 宿主（`crates/cad-app`）

- `src/app_hole/thread.rs`：`METRIC_THREADS: [MetricThread; 20]` → `[MetricThread; 26]`
  （追加 6 行）；`INCH_THREADS: [InchThread; 10]` → `[InchThread; 18]`（追加 8 行）；
  `INCH_THREADS` 文档注释补全 8 个新钻头说明；模块文档 `20 ISO metric`/`M3..M20x1.5`/
  `10 unified inch`/`1/4-20..5/8-11` 改为 `26`/`M3..M36x3`/`18`/`1/4-20..1-1/4-12`；
  `validate_thread` 未知名称 `hole.thread` 文案列出 44 名（公制追加 `M24, M24x2, M30,
  M30x2, M36, M36x3`；英制追加 `3/4-10, 3/4-16, 7/8-9, 7/8-14, 1-8, 1-12, 1-1/4-7,
  1-1/4-12`）；`hole.thread_standard` 文案格式不变。
- `src/app_hole.rs`：仅模块文档同步（30→44 个标准名；公制 26 = 12 粗牙 + 14 细牙；英制
  18；`1/4-20`..`1-1/4-12`）。
- `src/command_payload/payload_extra/hole.rs`：仅 `HoleInput` 文档同步（26/18 名表与
  8 个新英制名列表）；字段/类型/序列化不变。

### 2. 会话语法（`crates/cad-ui-core`）

- `src/session/commands/hole_grammar.rs`：`METRIC_THREAD_NAMES: [(&str, f64); 20]` →
  `[(&str, f64); 26]`（追加 `M24` 24、`M24x2` 24、`M30` 30、`M30x2` 30、`M36` 36、
  `M36x3` 36）；`INCH_THREAD_NAMES: [(&str, f64); 10]` → `[(&str, f64); 18]`（追加
  `3/4-10` 19.05、`3/4-16` 19.05、`7/8-9` 22.225、`7/8-14` 22.225、`1-8` 25.4、
  `1-12` 25.4、`1-1/4-7` 31.75、`1-1/4-12` 31.75）；`parse_thread` 未知/非数值
  `hole.thread` 错误列表同步为 44 名；模块/函数文档枚举同步。解析逻辑（大小写不敏感、
  canonical 名写回、`thread_nominal` = 公称）不变。
- `src/session/drawing_arguments/hole_argument.rs`：仅模块文档同步（26/18 名表）。

### 3. 前端（`apps/desktop-ui`）

- `src/domains/mechanical/hole.ts`：`METRIC_THREADS` +6、`INCH_THREADS` +8（字段
  `name`/`nominal`/`tapDrill`，顺序同 Rust 表）；`THREAD_STANDARDS` 自动为 44 项；
  注释 `10 unified` → `18`、`All 30` → `All 44`、`any of the 30` → `44`；构建器
  `holeCommand` 逻辑不变（标准名按 1e-6 校验底孔）。
- `src/commands/argument-hole-grammar.ts`：`METRIC_THREAD_NAMES` +6、`INCH_THREAD_NAMES`
  +8；模块文档列表同步；`isHoleArgument` 逻辑不变。
- `src/domains/mechanical/HolePanel.tsx`：仅模块文档同步（26 公制 `M3..M36x3` + 18 英制
  `1/4-20..1-1/4-12`）；`<select>` 仍由 `THREAD_STANDARDS.map` 生成，逻辑不变。

### 4. i18n（`crates/cad-ui-core/i18n/{zh-CN,en}.json`）

- 仅 `hole.hint` 值更新（两目录成对）：公制列表追加 `M24、M24x2、M30、M30x2、M36、M36x3`
  / `M24, M24x2, M30, M30x2, M36, M36x3`，英制列表追加 `3/4-10、3/4-16、7/8-9、7/8-14、
  1-8、1-12、1-1/4-7、1-1/4-12` / 对应英文逗号列表；`hole.point_hint`/`hole.face_hint`
  只写 `THREAD <公称直径|标准螺纹>`，无需改。
- 键集不变（两目录各 **11024** 键），无占位符/键变化。

## 测试新增/同步（全部 NOT RUN）

### Rust 应用（`crates/cad-app/src/tests/drawing/`）

- 新增 `hole_thread_standard_more.rs`（368 行，`mod.rs` 注册）5 个测试：
  1. `all_forty_four_standard_threads_accept_their_tap_drill_and_append_the_nominal_circle`：
     26 公制 + 18 英制共 44 个标准逐一以表内底孔成功；构造圆圆心 `(0.5,0.5,1.0)`、半径
     `nominal/2`、`hole.thread` 消息、revision +1、shell id 7、`outcome.objects =
     [body, circle]`；
  2. `all_forty_four_standard_threads_refuse_a_wrong_tap_drill_outside_the_tolerance`：
     44 个标准各用 `tap_drill + 1e-5` 拒绝为 `hole.thread_standard`，revision/实体数/
     undo/内核调用/圆均不变，消息含规范名；
  3. `new_standards_are_case_insensitive_and_report_the_canonical_name`：14 个新名的小写/
     大写 X/前后空格变体成功并规范名写入错误消息（如 `m24` → `M24 needs the 21.00 ...`、
     `M36X3` → `M36x3`）；
  4. `the_new_tables_cover_every_r184_addition_with_its_exact_tap_drill`：新 14 行值在
     两支镜像表中的精确性 + 长度 26/18/44 断言；
  5. `m24_exact_tap_drill_boundary_and_unknown_extended_names`：`M24` 21.0 通过、21.1
     精确拒绝文案 `hole.thread_standard: M24 needs the 21.00 tap-drill hole diameter, got
     21.10`；`21.0 ± 5e-7` 接受、`21.0 + 2e-6` 拒绝；未列名 `M22`/`1-1/2-6`/`3/4-8`/
     `1-1/4-8` 仍 `hole.thread` 且消息列出 `M36x3`/`1-1/4-12`。
- 既有 `hole_thread.rs`、`hole_thread_standard.rs`、`hole_thread_fine.rs` 未改（旧 30 个
  测试保持；新 44 项循环同时覆盖旧标准）。

### Rust 语法（`crates/cad-ui-core/src/session/tests/tests_commands/`）

- `hole_thread_arguments.rs`：`THREAD M7` 未知名消息列表断言同步为 44 名；测试说明文字
  `M20 is the largest` → `M20 remains a supported standard`。
- `hole_thread_fine_arguments.rs`（313→434 行）：
  - 两处未知名消息列表断言同步为 44 名；
  - `hole_thread_inch_parses_all_ten_designations_on_all_three_forms` 更名
    `..._all_eighteen...`，列表补 8 个新英制名（三形式逐一验证 canonical/公称）；
  - 新增 `hole_thread_metric_extended_parses_all_six_designations_on_all_three_forms`：
    `M24`/`M24x2`/`M30`/`M30x2`/`M36`/`M36x3` × 原样/小写/大写 X × 三形式；
  - 新增 `hole_thread_accepts_all_forty_four_standard_names_with_their_nominal`：44 名
    逐个解析断言 `thread_standard`/`thread_nominal`；显式断言 `THREAD M36x3` →
    nominal 36、`THREAD 1-1/4-12` → nominal 31.75。

### 前端（`apps/desktop-ui/test/mechanical-hole.test.ts`，915→987 行）

- `METRIC_THREADS` 深比较补 6 行；`metricThread` 新增 `m24`/`M30X2`/` m36x3 `/
  `M24`/`M36` 成功与 `M22`/`M24x1.5` 拒绝；`holeCommand` 新增 `M24` 21 通过、`m36x3`
  33 规范写入、`M36X3` 32 拒绝。
- `INCH_THREADS` 深比较补 8 行；`THREAD_STANDARDS.length` 30→**44**；`threadStandard`
  新增 ` 1-1/4-12 `、公称/底孔、`1-1/4-7`/`3/4-10`/`7/8-14` 与 `1-1/2-6` 拒绝；循环断言
  自动覆盖新 8 行底孔 builder。
- `ARGUMENT_COMMANDS.HOLE.parse` 合法例新增 14 条新标准（显式/POINT/FACE/CBORE/CSINK），
  拒绝例新增 `M22`、`M24x1.5`、`M36x2`、`1-1/2-6`、`1-1/4-8`。
- 面板源断言说明文字 `30-name` → `44-name`；i18n hint 断言新增 `M36x3`/`1-1/4-12` 正则，
  中英整段列表断言由 30 名同步为 44 名（表顺序，说明文字 `30 standards` → `44 standards`）。

## 主控验证命令（全部 NOT RUN）

```text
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
```

- `check-i18n.py` 期望 **11024** 键（本轮不变）。
- `cargo test -p cad-app --test *hole*` 不适用：`crates/cad-app/tests/` 无匹配 `*hole*`
  的集成测试文件；孔契约测试均在 `src/tests/drawing/hole_thread*.rs` 的 lib 测试内。
- 以上全部 NOT RUN；主控运行后若出现格式/断言/编译差异，以主控结果为准。

## 风险点

- 所有验证未运行：新增测试/文案/表值的编译与运行正确性 NOT VERIFIED；尤其需主控运行
  `cargo test -p cad-ui-core --lib hole`、`cargo test -p cad-app --lib hole` 与
  `(cd apps/desktop-ui && npm test)`。
- 钻径数值来源：公制 6 个来自任务给定的 ISO 公制粗/细牙常用底孔钻径；英制 8 个来自标准
  英制钻头英寸 × 25.4 的精确小数（21/32、45/64、49/64、13/16、7/8、59/64、1-7/64、
  1-11/64）。旧英制表值（1/4-20 等 4 位四舍五入）未重算，保持历史值；新旧数值舍入风格
  并存是有意保留。
- `mechanical-hole.test.ts` 987 行、`hole_thread_standard_more.rs` 368 行、`thread.rs`
  520 行，均在 1000 行门禁下；注意后续若继续加测试需拆分。
- 若其它未 grep 到的断言引用旧 30 名列表/`30 standard` 文案，需主控合并时核对；已 grep
  `M20x1.5`/`5/8-11`/`30 standard`/`30 个`/`THREAD_STANDARDS`/`METRIC_THREAD_NAMES`/
  `INCH_THREAD_NAMES`/`INCH_THREADS`/`METRIC_THREADS` 于 crate/前端源与测试，除本轮
  修改点外无遗留旧列表断言。
- 前端下拉选项顺序固定为公制 26 后英制 18；如需全局按公称排序需同步四处表与测试。
- 未运行 `cargo fmt`（门禁 NOT RUN）；主控合并后请先跑 `cargo fmt --all -- --check`。
