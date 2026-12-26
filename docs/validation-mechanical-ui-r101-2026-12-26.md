# 机械设计域 UI / 能力复刻第 101 轮验收（2026-12-26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复跨 lane 测试问题并验收。本轮交付：

1. **配置描述（description）**：`-PARAMETERS CONFIGDESC <name> [<description...>]`；存
   `tables/configurations.json` 行 `description`；`.ymodel` minor **82**；ConfigurationManager
   显示/内联编辑；`cad_param_list` 返回 description（`9389a7ea5` + 修复 `1b645646f`）。
2. **锥形沉头（countersink）**：`HOLE ... [CSINK <diameter> <angle>]`（与 CBORE 互斥），
   `Primitive(Cone)` 锥台两次布尔切除；Hole 面板新增互斥的“锥形沉头”复选框/输入
   （`f9cba08f9`）。
3. **插入零部件统一缩放**：`INSERTCOMPONENT ... [SCALE <factor>]`（负载 `scale`，传给
   `InsertBlock` 的 `scale:[s,s,s]`）；插入面板新增“统一缩放”输入（`e2f305493`）。
4. **CommandManager 自定义页签**：Customize → 新建页签（出现在现有页签右侧）→ 重命名/删除；
   Commands 页“添加到页签”/拖放到自定义页签行；catalog 命令渲染；chrome-local 持久化；重置清空
   （`b29a55226`）。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `9389a7ea5` | **配置描述**（lane `configdesc`）：`ParamConfig.description: String`（默认空；`set_description`：trim、控制字符/超 256 字节拒绝 `param.config_description`）；持久化 `tables/configurations.json` 行可选 `description`（仅非空写；读侧 `config.description: ...` 校验）；minor **82**（`has_config_descriptions()`、`FORMAT_MINOR_CONFIG_DESCRIPTIONS = 82`、`document_minor` 最前判定、`<82` 读 gate、`FORMAT_MINOR` 81→82、断言链/归档固定值、`crates/cad-store-zip/tests/config_description_minor.rs`）；语法 `-PARAMETERS CONFIGDESC <name> [<description...>]`（`DashParametersOps::ConfigDesc`；name 单 token 或双引号（新 `take_config_name`），描述为原始 tail（含空格、可含引号字面），空 tail=清除；控制字符拒绝；`CONFIGDESC` 大小写不敏感）；`ParamOp::ConfigDesc`（`payload_extra/param.rs`）+ `param_command_2.rs`（未知配置 `param.unknown_config`、可对 active 配置设置、记录 ChangeScope `TableKind::Configurations`，与 CONFIGRENAME 一致、配置表编辑不可撤销）；`cad_param_list`/`CadConfigStatus`/`ParamConfigRow` 加 `description`（缺省 `''`；TS 宽容回退 `''`）；前端 `configDescriptionCommand(name, description)`（raw tail；空=清除）、`argument-extras-grammar.ts` CONFIGDESC 语法；`ConfigurationManager.tsx` 每行显示描述 + 行内“编辑描述”输入（保存/取消、空=清除，走既有 `send` 漏斗/`load()` 重读、宿主拒绝原文）；i18n 4 对键；测试 `crates/cad-domain`/`cad-db` configurations、`cad-host param_list`、`cad-ui-core` 语法/typed/`host_read`、`cad-app` param_configuration、`mechanical-configuration-description.test.ts`。 |
| `f9cba08f9` | **锥形沉头**（lane `holecsink`）：`HoleCountersink { diameter, angle }`；`HoleInput.countersink: Option<HoleCountersink>`；语法 `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE ... | CSINK <diameter> <angle>]`（4 或 7 token，CBORE/CSINK 互斥；`hole.invalid_payload` 消息含 CSINK；`hole.countersink_diameter`/`hole.countersink_angle` 语法层只做有限正数）；宿主校验：互斥 `hole.counterbore_csink`、`hole.countersink_diameter`（有限且 > 主孔）、`hole.countersink_angle`（0<θ<180）、`h=(R_csink−r_hole)/tan(θ/2)` 有限正且 ≤ MAX、盲孔 `h < depth`（`hole.countersink_depth`）、THROUGH 不受体高限制；切割：`Primitive(Cone { origin:(x,y,top_z−h), radius_bottom:r_hole, radius_top:R_csink, height:h })` → Subtract → 主孔 ExtrudeProfile → Subtract（4 次 execute_solid：1 Primitive + 1 Extrude + 2 Subtract；仅最终 body 一次 patch/事务/撤销；无附加/CBORE 路径不变）；抽出 `body_answer`/`subtract_body` helper；前端 `holeCommand(..., counterbore?, countersink?)`（两者同时非空 → null；CSINK 校验）、`HolePanel.tsx` 互斥 CSINK 复选框 + 锥口直径/锥角输入（默认空）、`ARGUMENT_COMMANDS.HOLE.parse` 同步 CSINK；i18n 4 对键 + hint；测试 `crates/cad-app/src/tests/drawing/hole.rs`（FakeHoleModeler 记录 Primitive(Cone) 参数与调用顺序、成功/拒绝/旧路径不变）、`hole_arguments.rs`、`mechanical-hole.test.ts`。无 schema/minor 变更。 |
| `e2f305493` | **插入缩放**（lane `insertscale`）：`parse_insertcomponent_argument` 自末尾剥离可选 `Z`/`ROTATE`/`SCALE` 对（各一次、任意顺序；SCALE 默认 1；语法层只做有限数值形状，正数语义在宿主）；`AssemblyInsertComponent.scale: f64`；`insert_component` 校验 scale 有限 >0（`insertcomponent.scale`；上界由 InsertBlock `insert.scale_too_large` 权威），传 `scale:[s,s,s]`；测试 `assembly_roundtrip_insert_component.rs`（缩放+旋转+Z 组合、拒绝 0/负/NaN/inf/过大）、`assembly_arguments.rs`；前端 `insertComponentCommand(..., scale='')`（默认空/1 省略，输出顺序 ` Z .. ROTATE .. SCALE ..`；`scaleValue` 正数校验，新键 `assembly.insert.invalid.scale`）、`InsertComponentPanel.tsx` 新增“统一缩放”输入（默认 1）、`argument-assembly-grammar.ts` 同步 SCALE；i18n 2 对键 + hint；测试 `mechanical-insert-component.test.ts`（5 个输入等）。 |
| `b29a55226` | **自定义页签**（lane `customtabs`，仅前端）：新 `domains/ui/custom-tabs.ts`（`CustomTab {id,name,commands}`；create（名称 trim 非空、≤40 字符、无控制字符/首尾空白）/rename/delete/addCommand（仅 catalog 存在的 command，重复拒绝、每页签 32 命令、最多 8 页签）/remove；渲染时过滤未知 token；名称校验 key 映射）、`custom-tabs-store.ts`（单 key `yacr.mechanical.customTabs` `{version:1,tabs}`；坏数据→空；冻结快照/订阅；`setCustomTabs`/`resetCustomTabs`（删 key））；`DomainRibbonBand.tsx` 订阅 store：`allTabs = [...tabs, ...customTabRibbonTabs(...)]`（仅 `showCustomTabs`：普通机械 `mechanical && !simplified`），自定义页签追加在注册页签右侧，复用显示/隐藏/顺序/循环/浮动/右键菜单逻辑；`CommandManagerCustomizeDialog.tsx`（781 行）新增 Custom Tabs 区（新建/内联重命名/删除/错误提示/拖放目标）与 Commands 页目标页签下拉 + 每行“添加到页签”按钮 + `draggable`/`drop`（HTML5）；对话框与 band 右键的重置都调用 `resetCustomTabs`；`ribbon-tab-visibility.ts`/`context-menu.ts`/`ContextMenu.tsx` 支持可选字面 `label`；`commandmanager-customize.css` 新增机械作用域样式；i18n 17 对键；测试 `custom-tabs.test.ts` + 10 个既有测试按新事实同步。边界：仅 catalog 命令可加（action 行/未入 catalog 命令禁用“添加到页签”）；简化界面不显示自定义页签；帮助中心静态条目不变。 |
| `1b645646f` | 主控修复：`crates/cad-ui-core/src/session/tests/tests_param/circle.rs` 的 typed CONFIGDESC 测试改为不带引号的描述 tail（描述语义为原始 tail；前端 `configDescriptionCommand` 也不加引号；原测试误用引号导致期望不匹配）。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r101-2026-12-26/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r101-configdesc.md`、
`docs/validation-mechanical-ui-r101-holecsink.md`、
`docs/validation-mechanical-ui-r101-insertscale.md`、
`docs/validation-mechanical-ui-r101-customtabs.md`。

## 2. 本轮用户可见变化

- ConfigurationManager 每行显示配置描述，铅笔按钮打开内联描述编辑（保存/取消，空=清除）；
  `-PARAMETERS CONFIGDESC <name> <description>` 可直接输入；描述随文档保存（`.ymodel` minor 82）。
- Hole 面板新增“锥形沉头”复选框（与“沉头孔”互斥）及锥口直径/锥角输入；`HOLE ... CSINK <diameter> <angle>`。
- 插入零部件面板新增“统一缩放”输入（默认 1）；`INSERTCOMPONENT ... SCALE <factor>`。
- CommandManager 右键 → 自定义 CommandManager…：可“新建页签”（出现在现有页签右侧）、重命名/
  删除；命令页可把 catalog 命令“添加到页签”或拖到自定义页签行；自定义页签以大按钮+文字显示其
  命令；重置清除自定义页签；简化界面不显示。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host --all-targets --locked PASS
cargo test -p cad-app --lib --locked                              PASS 4668 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                          PASS 1449 passed / 0 failed / 1 ignored
cargo test -p cad-db --lib snapshot --locked                      PASS 123 passed
cargo test -p cad-domain --lib param::config --locked             PASS 16 passed
cargo test -p cad-db --lib snapshot::configurations --locked      PASS 16 passed
cargo test -p cad-store-zip --test config_description_minor --locked PASS 4 passed
cargo test -p cad-store-zip --test archive --locked               PASS 18 passed
cargo test -p cad-store-zip --test construction_minor --locked    PASS 4 passed
cargo test -p cad-store-zip --test drawing_revisions_minor --locked PASS 4 passed
cargo test -p cad-host param_list --locked                        PASS 3 passed
cargo test -p cad-ui-core the_configuration_description_grammar --locked PASS 2 passed
cargo test -p cad-ui-core the_typed_configdesc_line_sets_and_clears_a_description --locked PASS 1 passed（修复后）
cargo test -p cad-ui-core hole_arguments --locked                 PASS 5 passed
cargo test -p cad-ui-core insertcomponent --locked                PASS 2 passed
cargo test -p cad-app --lib hole --locked                         PASS 67 passed
cargo test -p cad-app --lib param_configuration --locked          PASS 2 passed
cargo test -p cad-app --test assembly_roundtrip --locked          PASS 25 passed
cargo clippy -p cad-domain -p cad-db -p cad-store-zip -p cad-app -p cad-ui-core -p cad-host --all-targets --locked -- -D warnings PASS
cargo fmt --all -- --check                                        PASS
(cd apps/desktop-ui && npm test)                                  PASS 6334 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                             PASS EXIT 0
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked PASS
python3 scripts/check-i18n.py                                     PASS 10810 keys, 2 catalogs
python3 scripts/check-file-size.py                                PASS 7090 files, limit 1000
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
DOM 点击由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动（非 OS 键鼠）；独立
`XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CACHE_HOME`（`/tmp/r101-xdg`）让应用从默认 UI 状态启动。
截图为软件渲染证据，不是真实 GPU 验收。

证据目录：`docs/evidence/mechanical-ui-r101-2026-12-26/`。

| 证据 | 输入 | 真实宿主读回结果（`window.__yacr_cad_script`） |
|---|---|---|
| `r101-insert-scale.png/.log`（probe `probe-r101-insertscale.js`，`assembly-mechanical.ymodel`） | 点“插入零部件” → 面板 5 个输入（X/Y/Z/旋转/缩放，初始 `0,0,0,0,1`）→ 选 PART_A → “统一缩放”设 2 → 点“插入” | `rows=["PART_A","PART_B","PART_C"]`、`inputs=["0","0","0","0","1"]`、`scaleInput=true`、实体 12→13、`afterError=null`。 |
| `r101-config-description.png/.log`（probe `probe-r101-configdesc.js`，`/tmp/sw26-r94-a.ymodel`） | `-PARAMETERS CONFIGNEW C2` → ConfigurationManager → C2 行“编辑描述” → 输入 `Wall thickness variant` → 保存 | `rowFound=true`、`editButton=true`、`editor=true`、`saveButton=true`；行显示 `descriptions=["Wall thickness variant"]`；`cad_param_list` 读回 `listDescriptions=["C2=Wall thickness variant"]`。 |
| `r101-custom-tab.png/.log`（probe `probe-r101-customtabs.js`，`/tmp/sw26-r94-a.ymodel`） | 页签右键 → “自定义 CommandManager…” → 新建页签 → 重命名 `我的工具` → 命令页选目标页签 → “添加到页签 直线” → 关闭 → 点自定义页签 | `tabsBefore=["特征","草图","评估","视图","选项"]`；`dialog=true`、`newTabButton=true`、`renameButton=true`；`tabsAfter=[...,"我的工具"]`、`customTabAppended=true`；点自定义页签后 `customButtons=["直线"]`。 |

未能验证：
- 真实 GUI 快速点击锥形沉头 CSINK 的系统级 kernel 布尔（cad-app 以 FakeHoleModeler 记录
  Primitive(Cone) 参数与顺序；真实 solidcore 上锥台与主孔共面/同轴/退化边未验证）。
- 配置描述随保存/重开后的 GUI 回读（Rust 持久化/minor 82 测试覆盖；探针只测编辑与
  `cad_param_list` 读回）。
- 自定义页签的 HTML5 真实拖放（探针走了“添加到页签”按钮路径；拖放仅源码断言）；刷新后的
  localStorage 回读（store 测试覆盖）；自定义页签的浮动/循环交互。
- 插入零部件缩放的真实几何结果（探针只验证命令被接受/实体增加；变换断言由 Rust 测试覆盖）。
- 真实 GPU/OS 输入/IME/DPI、Windows/macOS/Android/iOS 运行时仍 NOT VERIFIED。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仍缺 Lights / Decals 真实数据（Cameras 为命名视图）；Quick Mates 无对称配合。
2. 配合：`CONCENTRIC` 仅圆柱面、`TANGENT` 仅圆柱–平面与圆柱–圆柱外切。
3. 构造线暂不能作 SWEEP 路径/引导线；草图中无右键“改为构造线”入口。
4. 孔：无草图点/孔面法向/锥形沉头深度控制之外的螺纹与标准规格。
5. 自定义页签：仅 catalog 命令（action 行不可加）、不能加到内置页签、无页签内分区/分隔线；
   无“Show Text/Text Below/Begin a Group/Delete”按钮级自定义；无右键页签直接“重命名”。
6. 修订表静态；Design Table 未实现；Markup/Layout 页签未实现；3DEXPERIENCE / Design Library
   等联网内容按用户要求不实现；真实 GPU/OS 输入/像素 diff/跨平台运行时验收仍 NOT VERIFIED。

## 6. 证据边界

本轮“通过”均为 Linux 主开发宿主的源码/合同/单元测试、`cargo build` 与 headless Weston +
lavapipe 软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试或构建，lane 文档的 NOT RUN 记录保持。本轮无新增命令名（`-PARAMETERS`/`HOLE`/
`INSERTCOMPONENT` 沿用；自定义页签仅前端），插件 `ai-agent` 所有权镜像无需再改
（此前第 99/100 轮的本地子模块提交 `7972997`/`b8de27e` 仍**只在本地**，推送前需先在
`yacr-ai-agent` 远端发布）。
