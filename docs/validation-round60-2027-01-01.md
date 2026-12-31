# Round 60：VIEWBASE、HPGAPTOL、DIMOVERRIDE、MLEADER 多顶点、SLICE 平面选项、DIMJOGLINE/DIMBREAK、AcDiesel、工具参数投影（2027-01-01）

> 主控合并 8 条 worktree lane、解 minor 127/128 与计数冲突、修复、统一构建/测试并推送。全部能力结论为**合成/契约级**，非 AutoCAD/ODA/vendor 验收。

## 8 条并行 lane

| lane | 提交 | 交付 |
|---|---|---|
| viewbase | `86d22f48f` | `VIEWBASE <dir> [SCALE] [HIDDEN]`、`VIEWPROJ <dir> [SCALE] [HIDDEN]`、`VIEWUPDATE`（payload-free）真实闭环：从选中顶层模型精确实体/曲线在活动图纸建 `VIEW_BASE_<n>`/`VIEW_PROJ_<n>` 复制层+paper viewport+标签（HIDDEN 另建 DASHED 隐藏层走 MAKE2D HLR）；记录表 `tables/drawing-view-records.json`（**minor 128**+读门）；`ARGUMENT_COMMANDS` 434→436、`CommandId` 466→469、`RefusalId` 301→298；VIEWDETAIL/VIEWSECTION 仍拒；无自动更新（手动 VIEWUPDATE）；Mesh/块/文本源拒绝；预算 64 源/5000 行；无 catalog/ribbon/i18n 键 |
| hpgaptol | `14320d1c1` | `HPGAPTOL` sysvar（闭集 63→64，默认 0.0，非负十进制，根偏好 `hpgapTol` 20→21，无 minor）；HATCH/HATCHPOINT/Pick points/GRADIENT 创建时 LINE/ARC 开放边链自由端点按 `(gap,node a,node b)` 贪心最小间隙桥接（插入直线段、不改源、不入关联来源；多间隙合环）；超容差保持 `hatch.boundary_open`（消息含 HPGAPTOL 值）；成功 `hatch.gap_bridged`；`HPGAPTOL=0` 旧行为逐字不变；`hatch_rebind` 不读 HPGAPTOL；i18n +1（desc.hpgaptol）→ 11545 |
| dimoverride-grammar | `89f4b6c27` | DIMOVERRIDE 接受快照消费的 21 个 text_format 变量（DIMTOL/DIMLIM/TP/TM/TDEC/TZIN/TFAC/TOLJ/FRAC、DIMALT 系列、DIMAUNIT/ADEC/AZIN）+ 放宽 DIMLUNIT 1..=5、DIMZIN 0..=15；无快照槽变量仍 `dimoverride.unsupported_variable`；`bad_value` 零写入；覆盖后文本实际变化、DIMSTYLE 不变；旧 “renders decimal only” 移除；无计数/i18n/minor |
| mleader-multivertex | `368d24380` | `MLEADER [options] PATH <count> <x1> <y1> ... <landing> [text]`（count 2..=64，中间折点）；LINE 折线/SPLINE 真 B-spline（degree min(3,n-1)）；无显式 PATHTYPE 按样式；旧 4 坐标形式逐字不变；`mleader.vertices` 成功诊断；`point_budget`/`leader_degenerate`/`points_not_finite`/`plane` 拒绝零写入；`MLEADEREDIT ADD` 仍加引线、PATHTYPE 按全部顶点重建；前端 grammar PATH 分支；无 minor/计数/i18n |
| slice-options | `6f5e69d71` | SLICE 捕获首点前 `3|3P|3POINTS`（默认旧三点不变）、`XY|YZ|ZX <点>`、`Zaxis <基点> <轴上点>`、`View <点>`（当前视口视平面）；`Object`/`Surface` 识别但 `slice.option_unsupported`；`DrawIntent::SlicePlane` 规范化三点复用 R58 切分；`cad_status.tool.slicePlane` additive；前端复用既有提示；i18n 仅 hint 值；无 ARGUMENT/ToolParameter/命令计数变更 |
| dim-jog-break | `f06296fe2` | `DIMJOGLINE ADD <x> <y>`/`REMOVE`（线性/对齐维度 `jog{position,height}`；显示切出+3 段折弯；覆盖/幂等）；`DIMBREAK`（1 维度+0/多交叉 LINE/POLYLINE/ARC/CIRCLE → `breaks[{target,start,end}]` 固定宽 1.0 断口，显示 Line 真实切开；仅选维度移除全部）；`cad:Dimension` 稀疏键 `jog`/`breaks`（**minor 127**+读门，`FieldKind::DimensionJog/DimensionBreaks`，`from_persisted` +2 参）；静态（MOVE/ROTATE/SCALE/MIRROR/DIMSPACE 同步，STRETCH 清装饰，交叉移动不重算）；DXF/DWG note `export.dimension.jog_dropped/break_dropped`；两命令 Work-only；无命令表变更 |
| diesel-field | `97d7c32ef` | connector 新 `diesel.rs` 复刻 acadrust 0.7.0 DIESEL 子集（if/nth/index/getvar/getenv/eval/substr/strlen/upper/strfill/eq/比较/and/or/xor/+-*/fix/rtos/angtos/edtime/time；未知函数拼接已求值参数）；`getvar` 映射 metadata/date/cannoscale/header 日期；无源变量 NotEvaluated；显式上限 255 字符/1024 输出/嵌套 16/每宏 9 参/精度 16/宏调用 4096；`UPDATEFIELD` 各 host + 嵌套 FieldChild 求值；与上游公开 `evaluate_code` 约 75 条差分测试；无 minor/命令/i18n |
| tool-param-status | `be64e81d2` | `cad_status.toolParameters`（live 恒输出 Flag 集合：alignScale/arrayRotateItems/hatchDouble/breakFirstPoint/divideUseBlock/divideAlignBlock/interfereCreate；无会话省略）；前端严格解析/缺省容忍；`interfereCreateEnabled(status)` 以投影为权威，未发布回退本地已接受写；SET 后下次快照反映；NEW/CLOSE 回默认；无新 i18n 键/minor |

## 主控修复（合并/编译/测试阶段）

- **minor 127/128 冲突**：dim-jog 占 127、viewbase 原也占 127 → 合并后 viewbase 视图记录改 **128**：`FORMAT_MINOR=128`、`FORMAT_MINOR_DRAWING_VIEW_RECORDS=128`（`== JOG_BREAK + 1`）、`FORMAT_MINOR_DIMENSION_JOG_BREAK=127`、`document_minor` 顺序 128→127→126→…、gate 顺序 view_records→dim_jog→126…；28 个 `*_minor` 全局断言→128；`drawing_view_records_minor` 测试 127→128；`dimension_jog_break_minor` 保留 127（feature stamp）；archive 期望 128 + 描述。
- 合并冲突：`docs/compatibility.md`（R60 diesel/slice 节并存）；`document_minor` 重建后误留重复块已清理；`format_minor_plain` 视图记录常量 128。
- `create_mleader.rs` 成功诊断 format 3 个占位 vs 2 参数 → 补 `shape`。
- `archive_two_writes...` FORMAT_MINOR 126→127→128；`extended_vocabulary`/`the_writing_dimension_edits_require_work_mode` 加 `DimJogLine`/`DimBreak` 到写列表。
- `ARGUMENT_SELECTORS` 末尾追加 VIEWBASE/VIEWPROJ → 18 个 bim_rXX 测试的相对 `len - N` 偏移 +2（含 bim_r52 尾部跨 `[len-2..]`）。
- `parse_source_view_argument`：方向与 SCALE/HIDDEN 任意顺序（Rust）；前端 `isSourceViewArgument` 同步任意顺序；`viewbase_arguments` 测试期望 `{code}.scale`；viewbase 前端测试规范空白期望修正；`viewbase.rs` label draw_order 7100→7101（`VIEW_LABEL_ORDER+1`）。
- cad-app 测试：dimoverride DIMAPOST 用 `<> mm`（DIMOVERRIDE 词值不留前导空格）；dimbreak fixture 补纸面 layout 插入、`AcDbPoint` 断言；hatch 公差测试 `HPGAPTOL is 0.5` 文案、tan(pi/4) 近似断言；dim-jog/`DimJogLine`/`DimBreak` work-mode。
- `vplayer-overrides.test.ts` sysvar 负索引切片 +1；i18n 计数 hpgaptol 11544→11545（44 文件）；viewbase 前端计数 434→436。
- 环境：`target/debug/incremental` 清理；避免并发 cargo/npm。

## 实际执行（Linux）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-domain` | **470 passed** + 集成 2/9/14/3/3/9/3 |
| `cargo test -p cad-connector-acadrust` | **906 passed / 1 ignored**；集成 1+1+1+3（2 ignored） |
| `cargo test -p cad-db` | **724 passed** + 集成 13 + 5 |
| `cargo test -p cad-store-zip` | **49 passed** + 全部集成套件 passed（含 `drawing_view_records_minor`、`dimension_jog_break_minor` 等） |
| `cargo test -p cad-ui-core -- --test-threads=1` | **1954 passed / 1 ignored** + 1 + 6 |
| `cargo test -p cad-host -- --test-threads=1` | **764 passed**（含 `settings_hpgap_tol`） |
| `cargo test -p cad-app -- --test-threads=1` | **6600 passed / 3 ignored** + 全部集成套件 passed |
| `cargo test -p cad-platform` / `cad-representation` / `cad-proxy` | **101+1 / 435 / 26+6** passed |
| `cargo check --workspace --all-targets --locked --offline` | 通过 |
| `(cd apps/desktop-ui && npm test)` | **8248 passed / 0 failed**（含 `tsc --noEmit` + 插件 tsconfig） |
| clippy（connector `--all-targets`；domain/db/store-zip/app/ui-core/platform/representation/history/host `--lib`） | 通过（见修复） |
| `cargo fmt --all -- --check` | 通过 |
| 静态门禁：file-size / i18n（11545）/ command-docs（0）/ file-naming / architecture（42）/ fixture-manifest（51） | 通过 |

## 边界 / NOT RUN

- **NOT RUN**：全量 `cargo test --workspace`（未触及 crate 沿用上轮）、wasm 目标（本轮未改 app-web）、Android/iOS/Windows/macOS、真实 vendor 样本、AutoCAD/ODA 对照、真实 GPU 性能、真实宿主截图（本轮无 UI 截图）。
- **VIEWBASE/VIEWPROJ/VIEWUPDATE**：无自动关联更新；HLR 基于显示三角化非精确 B-Rep；不接受 Mesh/块/注释源；`VIEWBASE`/`VIEWPROJ` 无 ROTATE；非 source-view 布局直接拒绝；记录 map 不随 undo/redo 打补丁（陈旧记录被命令与保存过滤）；`VIEWDETAIL`/`VIEWSECTION` 不委托；未加 catalog/ribbon/`draw.kind.*` i18n 键（共享基座命令）。
- **HPGAPTOL**：仅新建 hatch 生效（HATCHEDIT/关联重建不桥接）；仅 LINE/ARC 开放边链；无 `$HPGAPTOL` 头/DXF 往返；无 Ribbon gap 控件；桥接为贪心最小间隙（非全局最优）。
- **DIMOVERRIDE**：无快照槽变量仍拒绝；`DIMLUNIT 6`/`DIMALTU 8` 被 `bad_value` 拒绝；单对 `<VAR> <value>`（无多对）；DIMJUST/DIMTIH/TOH/DIMCLR*/DIMLWD/LWE 等 unsupported。
- **MLEADER 多顶点**：交互工具仍 2 点捕获；`MLEADEREDIT` 无逐顶点 add/remove；`PATH count` 64 上限、`PATHTYPE INVISIBLE` 仍拒绝；`draw.kind.mleader.hint` 键不存在。
- **SLICE 平面选项**：`Object`/`Surface` 未实现；`View` 依赖当前视口相机；选项为单次捕获态（不持久化）；仅 Linux tick 与 Web direct sink 消费 typed tool-input（其它载体未接）。
- **DIMJOGLINE/DIMBREAK**：仅线性/对齐；jog 为 3 段抬高矩形近似（无 DIMJOG 样式字段）；break 宽固定 1.0、静态（交叉移动不重算）；STRETCH 清装饰；DXF/DWG 仅 note（记录不写）；无交互提示；GRIP 不适用时整次拒绝。
- **AcDiesel**：`ctab`/`loginname` 等无源变量 NotEvaluated；`getenv` 空；`AcDiesel.N` 仍拒绝；`\f` 不应用；上限为本仓显式；表格单元格 AcDiesel 被 AcExpr 引用仍 Unresolved。
- **工具参数投影**：仅 7 个保留 Flag；数值参数仍只在 `tool.params`；无真实截图。
