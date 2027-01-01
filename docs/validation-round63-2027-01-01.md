# Round 63：FLATSHOT 选项/精确曲线、BSAVE/BSAVEAS、MLEADERALIGN 选项、HPGAPTOL UI、COPYHIST/发布菜单、ATTEXT 模板指令、模型视图目录、XLINE/RAY 构造语义往返（2027-01-01）

> 主控合并 8 条 worktree lane、解计数/i18n/minor 冲突、修复、统一构建/测试并推送。全部能力结论为**合成/契约级**，非 AutoCAD/ODA/vendor 验收。本轮按用户要求收尾在 Round 63，未继续后续轮次。

## 8 条并行 lane

| lane | 提交 | 交付 |
|---|---|---|
| flatshot-options | `91c8e2fab` | `FLATSHOT` typed 选项：裸（R62 不变）、`REPLACE`（同事务删源+块+INSERT+层+线型；undo/redo）、`EXPORT <path.dxf>`（只读、host 文件通道、有界 ASCII DXF：HEADER+TABLES 4 LTYPE/3 LAYER+ENTITIES LINE/CIRCLE/ARC/ELLIPSE；无 BLOCKS/句柄；Viewer 合法）、互斥/参数/路径拒绝；精确曲线：B-rep `Circle`/`Arc` 经 `project_geometry` 投影为 `CIRCLE`/`ARC`/`ELLIPSE`（按落在精确边上的显示段 HLR 同款可见性聚合，全可见/全隐藏才精确输出，混合保留采样 LINE + `flatshot.exact_edges_skipped`，剔除精确投影弦段）；`ARGUMENT` FLATSHOT +1 |
| bedit-bsave | `8ac59939c` | `BSAVE`（写回块定义但不关会话；同事务删旧工作副本并重建新副本/更新会话基线；零变化 `bsave.unchanged` 空操作；`bsave.applied`；守卫 `no_session/block_changed/clone_failed/self_reference/order_exhausted/block_missing`；undo/redo reconcile 丢弃派生会话）；`BSAVEAS <new-name>`（typed、Work-only；名字校验/重名 `bsaveas.name_exists`；新 block id 新成员、原块不变、新块无 `dynamic_visibility`、会话切换；一事务/一步撤销；`bsaveas.applied`）；`BSAVEAS` 新 ARGUMENT 选择子；`extended_refusals4` 9→7；无 minor |
| mleaderalign-options | `47c56d66a` | `MLEADERALIGN DISTRIBUTE\|D [spacing]`（按文字 X 升序稳定排序；极值间等距或带间距锚最左；arrow 固定、其余刚性平移；`unchanged`/`spacing` 拒绝）；`COLUMN\|COL <count> <spacing>`（声明扩展，官方无；Y 降序稳定排序、锚点 `(min X, max Y)`、`rank % count`/`rank / count`、行列距=spacing；`count` 1..=n；`column_count`/`spacing`/`payload` 拒绝）；模式互斥不可组合；一事务/一步撤销；无新 ARGUMENT/计数；仅 hint 值 |
| hatch-gap-ui | `36d9cfd33` | HPGAPTOL UI：读 `cad_status.systemVariables` HPGAPTOL 行；写 `SETVAR HPGAPTOL <value>` 经既有命令漏斗（无新 wire/Rust）；三入口：HATCH Options 面板字段、Hatch Creation Ribbon `HATCHCREATIONGAP`（chrome-local action `hatchGapTolerance`→modal 对话框）、HATCHEDIT 对话框 `gapTolerance` 行（`HATCH_EDIT_PENDING` 移除）；本地形状校验同 Rust；`hatch_gap.error.invalid/failed`；禁用门（无文档/无投影/不可 admission）；i18n +5 键（`hatch_gap.*`） |
| clipboard-history-ui | `d5a2fbeca` | `COPYHIST` chrome-local：`history-copy.ts` 与 F2 窗口同一文本（类型化记录 + host echo）经 `writeClipboardText`；成功/空/失败三态 notice（既有 `command.history.copied`/`command.history_empty`/`command.history.copy_failed`）；无文档仍走 `plot.no_document`；未加 CHROME 计数；host 仍 `copyhist.not_tracked` 兜底；F2 窗口 footer 真实「复制全部」按钮（`command.history.copy_all`，空禁用，live region）；布局右键/汉堡 `layout.publish_selected` 由 pending 改真实→`openPublish(preselected)`→PublishDialog 预选并提交 `PUBLISH PDF <path> <layout>`；无新键 |
| attext-template | `ff82dbff9` | 模板 `C:QUOTE <c>`/`C:DELIM <c>`：全局任意位置、ASCII 大小写不敏感、每指令至多一次；恰一非空白非控制 Unicode 标量；缺/空/多字符/尾随/控制/未知 `C:`/重复/quote=delim → `attext.template`；不占字段上限/顺序/“至少一个属性 tag”；CDF 有效引号/分隔符（`C:DELIM` 单字符不加空格；默认 `, `+`'` 逐字不变）、字符字段含生效引号/数值含生效分隔符 `attext.value`、缺 tag 填充随之；无模板 ATTOUT CSV 不变；SDF/DXF 解析后忽略（同字节）；无命令/计数/新键（仅 2 hint 值） |
| viewbase-ui | `28bc7e709` | 5 个模型文档视图命令加入 `catalog-mechanical.ts`（`draw.kind.*` label/icon）、Drawing 选项卡 views 面板 5 个 action + `ModelViewPanel`（5 section、`invoke('cad_command')`、原样显示拒绝）+ `drawing.model_views` 托盘 + `model-view.ts` 纯构造器；`VIEWBASE` 选择最少 1（`draw.kind.viewbase.hint`）；其余 4 个加入 `DOCUMENT_SCOPED_COMMANDS`；Help 条目 181→186/可见 hint 48→53；i18n +13 键；batch5 标签 934→939、batch10 HINT 752→757/LABEL 934→939+摘要重算；**命令归属保持共享基座**（不在 `command-domains.ts` 加 exclusive 所有者，插件 ownership 镜像无需改） |
| xline-ray-io | `66c116440` | `ConstructLine{base,direction(单位),ray}` + 实体行仍有限 `Line`；DB `entity_construct_lines`/`DrawingDatabaseBuilder::set_entity_construct_line`；`.ymodel` `construct` 可选键（严格解码）→ **minor 132**+读门+30 处 minor 断言/archive；创建/通用 `transform_entity`/COPY/undo-redo 同步（`EntityDisplayState.construct_line`）；导入 xline/ray 写记录（`import.construct_line` 文案更新）；导出带记录写真实 `EntityType::XLine/Ray`（无记录有限 LINE + `export.xline_not_written`/`export.ray_not_written`）；诊断更新；`TRIM/EXTEND`/夹点不回写记录（导出以记录为准）为声明边界 |

## 主控集成与修复（本轮收尾）

- **先合并 7 条 lane**（到 `r63-wip-integration`），再合并 `flatshot-options`；解冲突：
  - i18n 计数：hatch +5（11559）、viewbase +13（11572）；其余 lane 仅改 hint 值；44 个 i18n 计数断言文件统一 **11572**；`ui-copy-clean-batch5/10` 标签 939/hint 757 与摘要按合并后 catalog 重算（`zh-CN ecaedd2e…`、`en 1e9abc11…`，包含 clipboard 对 `COPYHIST` label 的变动）。
  - ARGUMENT 计数：bedit `BSAVEAS` +1、flatshot `FLATSHOT` +1 → 前端 `ARGUMENT_COMMANDS` **446**（23 个计数文件/3 个完整 key 快照合并：`BSAVEAS` 在 `BCLOSE` 后、`FLATSHOT` 在 `HATCHEDIT` 后）；Rust `ARGUMENT_SELECTORS` **328**（黄金列表同序）；`CommandId` 475、`RefusalId::ALL` 294、`DrawToolKind` 82。
  - `FORMAT_MINOR` **132**（仅 xline 构造记录；读门 `construct_line_gate` 最前）。
  - `docs/compatibility.md` Round 62 的 FLATSHOT 旧 bullet 用 R63 更新替换，保留 ATTEXT R62 bullet（带 R63 注记）；后续加 Round 63 总览。
- **合并后编译/测试修复**：
  - `HatchGapToleranceField.tsx`：`event.isComposing` → `event.nativeEvent.isComposing`（React.KeyboardEvent 无该属性，TS2339）。
  - xline 与 R62/BEDIT 合并：`EntityDisplayState` 新字段 `construct_line: None` 补入 `app_block_edit/save.rs`（4 处）、`app_block_edit/close.rs` 等（lane 已补）、connector 测试名更新（`a_construct_line_without_a_construct_record_stays_a_line_and_names_the_loss`）；cad-db `construct_line.rs` 测试 `point(x,y,z)` → 本地 `p3` helper。
  - `max_hidden.rs` 合并：`hidden_pass` 返回 3 元组（HiddenLines, Option<CurveOccluders>, Scene edges），补第三项 `scene.edges`。
  - 5+2 个测试期望修复：cad-db `transform_entity_…` 有限段端点按 +90° 旋转（fixture (-10,0)-(10,0) → (0,-10)-(0,10)）；cad-app `xline_is_clipped_…`/`xline_through_a_diagonal_…` 改断言恰好 1 个 `ObjectChange::Insert`（同一事务内另有 display-state/construct 的状态更新）；`bsave_undo_…` 重建副本数 2→3、redo 后块成员 `[100,101,104]`、model_count 4→5；mleaderalign 纸面 leader 用新增 `app_with_paper_layout`（插入 Layout 1）；`flatshot_export_…` DXF 组码右对齐 ` 49`（宽 3，不是 `  49`）。
  - 前端合并修复：`viewbase-ui` 的 `mechanical-drawing-views-buttons.test.ts`（18 行/5 action 用例）、`mechanical-balloon-stack-ui.test.ts`/`mechanical-drawing-annotate-buttons.test.ts`（Help 条目 181→186）在早先冲突解决时误取 ours，已从 `r63/viewbase-ui` 恢复并统一 i18n 计数 11572；`draw.kind.bsave.hint` 去 “no-op”（batch10 DEV_COPY 命中）；VIEW* 恢复共享基座：`command-domains.ts` 不加 mechanical 所有者（插件 ownership 镜像在外部 submodule 无法同步），`viewbase-ui.test.ts`/`mechanical-catalog.test.ts` 改为共享归属断言（4 域均 admitted）。
- **环境**：`target/debug/incremental` 清理（曾因磁盘满中断一次测试，清理后 28G+ free）；`cargo fmt --all`。

## 实际执行（Linux）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-domain` | **481 passed** + 集成 2/9/14/3/3/9/3 |
| `cargo test -p cad-connector-acadrust` | **913 passed / 1 ignored**；集成 1+1+1+3（2 ignored） |
| `cargo test -p cad-db` | **730 passed** + 集成 13 + 5 |
| `cargo test -p cad-store-zip` | **49 passed** + 全部集成套件 passed（含 `construct_line_minor` 等） |
| `cargo test -p cad-ui-core -- --test-threads=1` | **2002 passed / 1 ignored** + 1 + 6 |
| `cargo test -p cad-host -- --test-threads=1` | **767 passed** |
| `cargo test -p cad-app -- --test-threads=1` | **6750 passed / 3 ignored** + 全部集成套件 passed |
| `cargo test -p cad-platform` / `cad-representation` / `cad-proxy` | **101+1 / 435 / 26+6** passed |
| `cargo check --workspace --all-targets --locked --offline` | 通过 |
| `(cd apps/desktop-ui && npm test)` | **8314 passed / 0 failed**（含 `tsc --noEmit` + 插件 tsconfig） |
| clippy（connector `--all-targets`；domain/db/store-zip/app/ui-core/platform/representation/history/host `--lib`） | 通过 |
| `cargo fmt --all -- --check` | 通过 |
| 静态门禁：file-size（9479）/ i18n（11572）/ command-docs（0）/ file-naming / architecture（42）/ fixture-manifest（51） | 通过 |

## 边界 / NOT RUN

- **NOT RUN**：全量 `cargo test --workspace`（未触及 crate 沿用上轮）、wasm 目标（本轮未改 app-web）、Android/iOS/Windows/macOS、真实 vendor 样本、AutoCAD/ODA 对照、真实 GPU 性能、真实宿主截图（本轮无 UI 截图；剪贴板/对话框/面板仅纯逻辑与源码契约）。
- **FLATSHOT**：精确曲线仅 B-rep `Circle`/`Arc`（直线边仍显示边采样）；可见性为显示三角化采样判定（与 HLR 同网格/epsilon；极小遮挡可能漏判、无匹配显示段时最多 1024 点回退；部分可见一律回退采样 LINE，非解析 HLR）；`EXPORT` DXF 为本仓有界 ASCII（无 BLOCKS/句柄，非完整块定义）；静止同步无进度；`REPLACE` 删除源属于图编辑（Viewer 拒绝）。
- **BSAVE/BSAVEAS**：BSAVE 的写回+重建副本在同一事务/一步撤销；undo/redo 后派生会话被丢弃（不复活，与 BEDIT 先例一致）；`BSAVEAS` 新块为普通块（无动态可见性描述符，原块描述符与只读动态参数留在原块）；BSAVEAS 并入实体引用原块允许、BSAVE 自引用拒绝；无对话框/独立编辑空间。
- **MLEADERALIGN**：`COLUMN` 为**声明扩展**（官方 2026 无此选项）；`DISTRIBUTE` 无交互式两点拾取（端点取选中文字自身）；模式互斥不可组合；DISTRIBUTE 排序按文字 X 升序（同 X 选择顺序），COLUMN 按文字 Y 降序。
- **HPGAPTOL UI**：HPGAPTOL 是会话 sysvar（写入影响后续 HATCH/HATCHEDIT 重建/新建，不立即重算已有填充）；无文档/旧宿主无投影/不可 admission 时禁用；仅纯模型/源码测试，无真实 DOM 挂载/剪贴板/真机验证。
- **COPYHIST/发布菜单**：实际 OS 剪贴板行为未实测（`navigator.clipboard.writeText` 失败不假成功）；COPYHIST 未加入 `CHROME_COMMANDS`/`LOCAL_CHROME_COMMANDS`；host 直连 COPYHIST 仍 `copyhist.not_tracked`；PublishDialog 预选仅当前菜单触发（用户勾选不被覆盖）；真实 WebView 未验证。
- **ATTEXT 模板**：指令只作用 CDF；SDF/DXF 接受但忽略；严格于官方读法（指令字符须独占行、重复/quote=delim 拒绝）；单 Unicode 标量（官方 ASCII）为本仓扩展；无按字段覆盖/注释行/多字符分隔符；`-ATTEXT` 仍拒绝。
- **模型文档视图 UI**：VIEW* 命令归属为**共享基座**（catalog/ribbon/面板在 mechanical UI；插件 ownership 镜像未改）；`VIEWBASE` 需选择 1、其余 4 个 document-scoped；Help/panel 仅纯模型/源码契约；无真实宿主点击/截图。
- **XLINE/RAY**：真无限几何仍不存储/不渲染；显示/拾取/捕捉/测量/TRIM 仍有限裁剪段；TRIM/EXTEND/夹点等只改有限段不走 `transform_entity` 的编辑不回写构造记录（导出以构造记录为准）；无记录的复制路径（剪贴板/ARRAYPATH/装配阵列/site split 等）导出回退有限 LINE + named 诊断；DWG 导出仍实验性；`.ymodel` minor 132（旧档 131 带 construct 拒绝、无键旧档可开）。

## CI 收尾修复（GitHub Actions run 53098925773，命中的是 `core-quality`）

- 逐文件拆分（192db8438）和后续测试改动遗留的 clippy `-D warnings` 失败全部修掉：**不改用 allow 压制，而是把同名嵌套子模块改成描述性名称**（`neutral_tessellator`/`encode_snapshot`/`entity_conversion`/`session_core`/`table_edit_impl`/`overkill_command`/`xclip_command`/`match_prop_command`/`param_command_impl`/`revcloud_command`/`image_command`/`clip_command`；既有的 `payload` → `payload_codec` 同例一并改名，全仓不再有 `clippy::module_inception` 允许），外层再导出路径保持不变；测试里的 `&[x.clone()]`→`std::slice::from_ref`、`vec![…单元素]`→数组、`.err().expect()`→`.expect_err()`、无用变量/多余借用/闭包/`format!`/直 bool 断言/单元素循环等；不改测试语义。
- `scripts/test-capture-full.py` 静态契约跟随拆分后的真实位置（`session/host_read_bim.rs`、`gtk_bridge/capture.rs` + 其 `include!("paint_wait.rs")`），拆分前路径不再被检查。
- 本地实际执行（重命名后）：`cargo fmt --all -- --check` 通过；`cargo clippy --workspace --exclude app-android --exclude app-web --all-targets --locked -- -D warnings` 通过；`cargo check --workspace --all-targets --locked` 通过；core-quality 其余静态门禁（architecture/caps/fixture/file-size/file-naming/command-docs/conformance/capture-full/workflows+packaging）与 `node --test scripts/test-web-pixels.mjs` 全部通过。
- NOT RUN：wasm、Android/iOS、Windows/macOS 目标；全量 `cargo test --workspace`（本轮未改运行语义）。Windows/Linux 发行包由 CI 的 `windows-release`/`linux-release`（`workflow_dispatch`）构建后下载。
