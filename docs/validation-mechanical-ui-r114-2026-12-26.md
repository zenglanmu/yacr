# 机械设计域 UI / 能力复刻第 114 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复格式并验收。本轮交付：

1. **`SKETCHFILLET`/`SKETCHCHAMFER` 支持非共享端点的延长线角**（修剪/延伸；交叉/T 形拒绝）
   （`db3c01540`）。
2. **Sketch 页签 PIERCE 行转正**（pending → 真实 `GEOMCONSTRAINT PIERCE`；清理 pending 文案/
   键/fixture/计数）（`be0d1f11e`）。
3. **活动配置表编辑立即重算绑定几何**（不再需 `PARAM CONFIG` 往返）（`05b42d44a`）。
4. **ConfigurationManager 父配置 UI**（每行父配置 select → `-PARAMETERS CONFIGPARENT`）
   （`adce6266d`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `db3c01540` | **倒圆/倒角扩展角**（lane `filletgeneral`）：新 `crates/cad-app/src/app_drawing/sketch_corner.rs`（共享角点 helper；经 `#[path="sketch_corner.rs"]` 在 sketch_fillet 内声明、sketch_chamfer 通过 `super::sketch_fillet::sketch_corner` 复用；未改 `app_drawing/mod.rs`）；`sketch_fillet.rs`/`sketch_chamfer.rs` 改用 helper：共享端点走原逻辑（几何/事务/outcome/诊断逐字不变）；无共享端点：无限直线交点 P（叉积容差 1e-9·|u||v|；共线距离≤1e-9 → `collinear`；平行不共线 → `sketchfillet.parallel`/`sketchchamfer.parallel`；交点非有限 → `parallel`）；P 严格在任一线段内部（到两端 >1e-9 且到段 <1e-9，含 T 形）→ `sketchfillet.crossing`/`sketchchamfer.crossing`；否则 near=近端点/far=远端点，`dir=unit(far−P)`，臂长=|far−P|；`t < |far−P|` 严格（`too_large`）——允许延伸（t 可大于近端点距离）；被替换端点=near → `P+dir·t`（倒角各距离，两线）；弧参数公式不变；`not_connected` 不再产生；既有测试 `not_connected` 用例改 parallel；新 `crates/cad-app/src/tests/drawing/fillet_general.rs`（14：扩展角/两端外/端点方向/超过 near 但未过 far/30°/120° 公式/交叉与 T 形/parallel/collinear/前置校验/layer/plane；倒圆+倒角）。 |
| `be0d1f11e` | **PIERCE 行转正**（lane `piercebutton`，仅前端）：`ribbon.ts` `SKETCH_RELATIONS`：`pending('mechanical.pierce', 'mechanical.item.pierce', 'dot', NO_CONSTRAINT)` → `constraintItem('mechanical.pierce', 'mechanical.item.pierce', 'dot', 'PIERCE')`（真实 `GEOMCONSTRAINT PIERCE`，id/labelKey/icon 不变，无 hintKey）；删除 `NO_CONSTRAINT` 常量与无引用的 i18n 键 `mechanical.pending.constraint`（两目录 10968→10967）；fixture `mechanical-2024.json` `pendingTools` → `["mechanical.new_part"]`；计数同步：帮助中心条目 163→164、候选 129→130、隐藏 120→121（explicit 34/backed 9/visible 43 不变）；`mechanical-copy-clean` KEYS 7→6、`domain-pending-copy` KEYS 8→7、`domain-round50-truth` pending 集合/comment 断言、`mechanical-help-simplified`/`mechanical-simplified-commandmanager` 计数同步。 |
| `05b42d44a` | **配置编辑立即重算几何**（lane `configrederive`）：`cad-db` `set_active_configuration.rs` 抽出 `BoundRederive/BoundRederiveCommit` + `plan_bound_rederive(&self, values, status)`（只读规划：预算/解析/apply_slot/锁定层预检/HATCH 暂存，行为沿用）+ `commit_bound_rederive(&mut self, plan)`（写回几何/hatch、返回 shard scope 与 `ObjectChange::Update(GEOMETRY)`，不 bump revision）；`set_active_configuration` 改 plan→设 active→commit→revision+1（行为/诊断/错误码/scope 等价）；`apply_config_table.rs` 新增 `apply_param_config_table_with_rederive(...) -> ParametricOutcome`（旧 `apply_param_config_table -> ChangeSet` 保留并薄委托）：提交前校验/解析/evaluate/规划全部只读（锁定层或有效表非法零写入）；提交时配置表+几何**同一 revision**（before+1），scope = `TableKind::Configurations` ∪ 重写 shard，changes = 几何 `ObjectChange::Update(GEOMETRY)` 升序，outcome 带 updated/evaluated/diagnostics/values；**effective 未变短路**：仅当“旧表+旧活动名”与“新表+新活动名”的 `resolve_active` 有效 `ParamTable` 不同才重算——`CONFIGNEW/CONFIGDESC/CONFIGRENAME（有效表不变）/非活动编辑/active=None` 保持仅 Configurations、无 shard/objects/changes、仍 +1 revision；活动重命名按 `new_active` 解析；`param_command_2.rs` `param_config_edit` 改调新方法：`objects`=updated id、`diagnostics` 按 `param_config` 同款映射（含 `param.blocked`/`param.suppressed`）、`changes` 合并 ChangeSet；不可撤销语义保持（不压 history）；`apply_config_table.rs`/`param_config_edit` doc 注释更新；测试更新旧“需重新激活”断言（ui-core `circle.rs`/`param_config_parent.rs`/`param_config_suppress.rs`、cad-app `param_config_set.rs`/`param_config_suppress.rs`）+ 新 `crates/cad-app/src/tests/drawing/param/param_config_rederive.rs`（6：活动 CONFIGSET/UNSET 立即重算+一次 revision+scope shard+objects+undo0；SUPPRESS last-good+诊断、UNSUPPRESS 立即生效；CONFIGPARENT 挂接/解除/父配置 CONFIGSET 立即生效；NEW/DESC/活动 RENAME/非活动 SET/DELETE 无几何改动；锁定层拒绝零写入；active=None 不重算）+ 新 `crates/cad-ui-core/src/session/tests/tests_param/param_config_rederive.rs`（3）。 |
| `adce6266d` | **ConfigurationManager 父配置 UI**（lane `configparentui`，仅前端）：`params.ts` 新增 `configParentCommand(name, parent)`（token 规则复用 `paramTargetToken`+控制字符检查；`null` → 裸 `NONE`；字面父名 `NONE`（大小写不敏感）强制加引号 `"NONE"` 不误清除；空/引号/控制字符 → null）；`ConfigurationManager.tsx`：每行父配置 `<select class="configuration-manager__parent-select" aria-label={t('configurations.edit_parent', {name})}>`（value 来自宿主 `config.parent ?? ''`；选项排除自身并补陈旧父名；空选项→null→清除；`changeParent` 走既有 `send`/`invoke('cad_command')` 漏斗、宿主拒绝原文、`await load()` 刷新；`busy` 禁用行 select、`disabled={documentLabel===null || busy}`；不乐观改值、不改激活配置）；创建区原已接 `createConfigCommand(draftName, parent)`（父 select 保留）；新 `mechanical-configuration-parent.css`（3 条机械作用域规则）；i18n `configurations.edit_parent`（zh“改父配置：{name}”/en 对应）与 `configurations.parent_invalid` 新增，`configurations.parent_none` 文案改 `（无）`/`(None)`（保留 `configurations.parent` 只读行文案）；新 `apps/desktop-ui/test/config-parent-ui.test.ts`（224 行：helper 纯测试/源码断言/i18n）。 |
| `d13ab83b9` | 主控 `cargo fmt --all`（sketch_chamfer 导入顺序、fillet_general/param_config_rederive 等格式）。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r114-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r114-filletgeneral.md`、
`docs/validation-mechanical-ui-r114-piercebutton.md`、
`docs/validation-mechanical-ui-r114-configrederive.md`、
`docs/validation-mechanical-ui-r114-configparentui.md`。

## 2. 本轮用户可见变化

- 草图圆角/倒角可作用于两条没有共享端点、但延长线相交的直线（自动修剪/延伸）；交叉线/T 形
  给出明确拒绝（角点歧义）。
- 草图关系面板的“穿透”不再是 pending 占位，直接按下即可启用 `GEOMCONSTRAINT PIERCE`（需按
  提示选择 1 个点 + 1 条线/圆/圆弧）。
- 在设计表/命令行为活动配置设置覆盖、抑制或父子关系后，绑定几何**立即**更新（以前需切走再
  切回活动配置）。
- 配置管理器每行新增“改父配置”下拉（选即改、可清除为无），并保留创建时的父配置选择。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-db -p cad-app -p cad-ui-core --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4846 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1499 passed / 0 failed / 1 ignored
cargo test -p cad-db --lib --locked                               PASS 608 passed
cargo test -p cad-domain --lib --locked                           PASS 401 passed
cargo test -p cad-db --lib param_config --locked                  PASS 11 passed
cargo test -p cad-app --lib param_config_rederive --locked        PASS 6 passed
cargo test -p cad-ui-core param_config_rederive --locked          PASS 3 passed
cargo test -p cad-app --lib param_config_set --locked             PASS 4 passed
cargo test -p cad-app --lib param_config_suppress --locked        PASS 4 passed
cargo test -p cad-ui-core session::tests::tests_param --locked    PASS 39 passed
cargo test -p cad-app --lib sketch_fillet --locked                PASS 9 passed
cargo test -p cad-app --lib sketch_chamfer --locked               PASS 10 passed
cargo test -p cad-app --lib fillet_general --locked               PASS 14 passed
cargo test -p cad-host --lib --locked -- --test-threads=1         PASS 740 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host -p cad-constraint -p cad-connector-acadrust --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6469 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10969 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7205 files, limit 1000
python3 scripts/check-file-naming.py                              PASS
python3 scripts/check-command-docs.py                             PASS 0 mismatches
python3 scripts/check-architecture.py                             PASS 42 packages
python3 scripts/check-tauri-capabilities.py                       PASS（静态文本检查）
python3 scripts/check-fixture-manifest.py                         PASS 50 fixtures
```

未运行：`cargo test --workspace --locked` 全量；全量 clippy；web/wasm 构建；Windows/macOS/
Android/iOS 交叉编译；真实 GPU / 物理显示器 / OS 键鼠验收。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），未用系统
截图工具。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区 1600×931；页面内合成
DOM 事件由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r114-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r114-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r114-config-parent-ui.png/.log`（probe `probe-r114-config-parent-ui.js`，`/tmp/sw26-r94-a.ymodel`） | typed：NEW r 20 → CONFIGNEW Base → CONFIGNEW Child → CONFIGSET Base r 12 → 打开配置管理器 → 读父配置下拉 → 把“改父配置：Child”设为 Base → 读 `cad_param_list` → 改回空 | `managerTab=true`、`parentSelects=[{"label":"改父配置：Base","value":""},{"label":"改父配置：Child","value":""}]`、`createParentSelect=true`；before `configs=["Base<-","Child<-"]`、`rows=["r=20[Base:12:overridden,Child:20:inherited]"]`；设父为 Base 后 `configs=["Base<-","Child<Base"]`、`rows=["r=20[Base:12:overridden,Child:12:overridden]"]`；改回空后 `Child<-` 与 `Child:20:inherited`；`errors=[]`。 |
| `r114-pierce-button.png/.log`（probe `probe-r114-pierce-button.js`，`/tmp/sw26-r94-a.ymodel`） | 切到“草图”页签 → 读关系面板按钮 → 点“穿透”（无选择） | `pierce=[{"label":"穿透","disabled":false}]`、`panelTitles=["绘制","修改","关系"]`、`sketchButtonCount=33`；点击后状态栏 `InvalidInput("constraint.selection_required: PIERCE needs two selected entities (one POINT and one LINE, CIRCLE or ARC)")`。 |

未能验证：
- 倒圆/倒角扩展角的真实 GUI 选择与像素（Rust `fillet_general` 14 + `sketch_fillet` 9 +
  `sketch_chamfer` 10；未做 UI 选择探针）；`app_drawing/mod.rs` 未改，新 helper 经 `#[path]`
  声明（lane 风险 2；后续可正规化）。
- 配置编辑立即重算的真实交互（Rust `param_config_rederive` 6+3 等；探针未构造绑定几何的
  参数）。
- 父配置下拉在宿主拒绝（环/未知父）时的错误显示（前端测试/`configParentCommand` 覆盖；探针只
  走成功路径）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Decals；Lights 仅两真实光源；装配 MATE TANGENT 仍只圆柱面（圆锥相切
   未做）；同心不支持球面；镜像零部件无派生零件/镜像实例标记。
2. 草图：圆角/倒角仅两条 LINE（不支持多段线拐点/保留原线选项）；构造线不能作 LOFT 轴；
   `DRAWSMARTDIM` 不支持 SPLINE/小轴直径/旋转视图；TANGENT side 不持久化；FIX 以当前几何
   为准；MIDPOINT/SYMMETRIC 仅点-线/两点-线；PIERCE 的 ARC 用支撑圆。
3. 孔：`HOLE FACE` 仅平面面，形心为边界取样平均、不校验孔在体内；无线程/标准孔规格；
   `HOLE POINT` 忽略点 z。
4. 图纸：设计表无 Design Table 文件；`DRAWTITLE` 依赖底边图框；`LAYOUTMERGE` 不参与页码维护；
   EXTRUDECUT 无 UI 参数栏；Design Table、Markup/Layout 页签未实现；树选项菜单仅“滚动到选中
   项”一个真实选项；预算超限（>10,000 绑定）未造构造型测试。
5. 真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（`SKETCHFILLET`/
`SKETCHCHAMFER`/`-PARAMETERS`/配置 UI 为既有命令扩展）。行为变更：配置表编辑影响活动配置时
立即重算绑定几何（同一 revision、不可撤销）；`SKETCHFILLET`/`SKETCHCHAMFER` 的
`not_connected` 不再产生（→ `parallel`/`crossing`）。`.ymodel` minor 不变（**89**）。
`plugins/ai-agent` 子模块所有权镜像无需再改；此前本地提交 `7972997`/`b8de27e`/`948b5d3`/
`1d2056c`/`fdbfe9b` 仍未推送，推送前必须先在 `yacr-ai-agent` 远端发布。
