# 机械设计域 UI / 能力复刻第 95 轮验收（2026-12-25/26）

本轮 4 条 lane 并行（worktree 隔离；子智能体只改文件，不运行构建/测试/截图），主控合并、
修复跨 lane 计数/格式/焦点接线并完成验证。本轮同时落地 3 个真实新命令（`HOLE`、
`COMPONENTPATTERN LINEAR`、`WELDCUTLISTEXPORT`）和 Task Pane 真实 Custom Properties 面板；
未新增依赖、未 patch 依赖源码、未改 `.ymodel` 格式 minor/表结构（新能力使用既有实体与命令
通道）。**未伪造**未实现的联网内容（3DEXPERIENCE / Design Library 仍按用户要求不实现）、
Hole Wizard 高级选项或配合翻转对齐。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `2b7d9c2b1` | **Task Pane Custom Properties**：`taskpane.ts` 新增 `custom_properties`（第 5 个官方条目；12 项=11 content+1 action，官方组顺序 Resources→File Explorer→View Palette→Appearance→Custom Properties，其它自有入口在后）；新建 `CustomPropertiesBody.tsx` 复用 `concept/model-info-file.ts` 全部 helper 与 `shell.submitCommand` 的 `DWGPROPS` 行写入，`documentLabel` 变化丢弃草稿并中止在途 Apply；新增机械域作用域 CSS；i18n 各 +1；同步 11 个 taskpane 套件的精确顺序/计数。 |
| `7d5e693b2` | 主控测试失败后 lane 修正：新增测试里两处源码断言改为按 key 字符串检查（body 用变量/JSX 双引号，不是字面 `t('…')`）。 |
| `c5a8c10d3` | **`COMPONENTPATTERN LINEAR <count> <dx> <dy> <dz>`**：新 `CommandId::ComponentPattern` + payload `ComponentPatternInput{count, offset}`；`app_assembly.rs` 仅接受模型空间顶层 `INSERT`，count 2..=64、有限非零步距、重复 ref 去重、副本新 id/继承 layer/space/block/attributes/type_key、`transform = source.transform * translation(i*offset)`、draw_order 追加、一条事务/一步撤销、Viewer 拒绝；refusals `componentpattern.*`；cad-ui-core 解析/命令表/selector/授权；UI Assembly 功能区按钮 + `ComponentPatternPanel`/`component-pattern.ts` 面板（count/dx/dy/dz，本地校验，`cad_command` 派发，原样显示宿主拒绝）；i18n；Rust+TS 合同测试。 |
| `c3bb028d0` | **`WELDCUTLISTEXPORT <path.csv>`**：cad-ui-core session 新模块 `weldcutlist_export.rs`（与纸面 `WELDCUTLIST` 同源的 `cad_app::weldment_cut_rows`，列 `ITEM,SECTION,LENGTH,QTY`、RFC 4180/CRLF、UTF-8 无 BOM；写经 `HostResources::write_named_file`；稳定拒绝 `weldcutlistexport.path`/`no_cutlist`/`write_failed` 与 `unsupported-runtime: weld-cutlist-export`；成功记命令+状态行且不改图纸；Work-only）；`ExtendedCommandId::WeldCutListExport` 全链接线；Drawing Tables 面板加 CSV 路径输入+导出按钮（本地 `.csv` 校验）；i18n；Rust+TS 测试。 |
| `2737d90ba` | **`HOLE <x> <y> <diameter> <depth\|THROUGH>`**：`ExtendedCommandId::Hole`（Work-only）+ `CommandPayload::Hole(HoleInput)`；选中恰好一个顶层精确实体（`FaceEditWords.accepts_sub_elements=false` 拒绝面/边、多选、非 exact、块实例、非模型空间），在 body 显示包围盒 `max.z` 处以 `(x,y)` 为圆心沿世界 -Z 做一次 `ExtrudeProfile`（circle）+ 一次 `Boolean Subtract`，原地替换同一实体行、一事务一撤销、诊断 `hole.applied`；THROUGH 距离 = 高度 + `max(0.25*h, 1.0)` 余量；盲孔大于体高直接切穿；refusals `hole.*`；cad-ui-core `hole_grammar`/`hole_argument`/命令表/selector；UI Features 面板“孔”按钮 + `HolePanel`/`hole.ts` 面板；i18n；Rust（fake modeler 契约）+TS 测试。 |
| `4eb393177` | **主控发现并修复的真实可达性 bug**：机械左托盘按“一次一管理器”渲染后，动作型面板（孔、线性零部件阵列、槽口、3D 变换、特征操作、图纸表格等）虽然 `focusTrayPanel(id)` 设置了焦点请求，但 `DomainTray` 的 `activeId` 只认管理器页签，面板从不显示。现在居中的焦点请求若命中 `layout.tray` 中的面板，则切到该面板（`drawing.*` 切到共享 `__drawing` 页由 Section 自己打开/滚动并消费请求；其它面板切换后由本 effect 消费请求）；`activeId` 允许管理器页签或任一注册托盘面板，未知/隐藏 id 仍回退首个可见 primary。新增合同测试并同步 4 个钉住旧表达式的测试。 |
| `73b6889b8` | 合并计数/黄金/格式/裁剪修正：Help Center 真实行 157→158（pattern action 无 hint + hole action 显式 hint：explicit 34、candidates 124、visible 43、backed 9、hidden 115）；`ui-copy-clean-batch5/10` draw.kind 标签 875→877、draw.kind hint 749→751 与新 label digest；`ARGUMENT_COMMANDS` 全量快照加入 `COMPONENTPATTERN`/`HOLE`（并保留 `WELDCUTLISTEXPORT`）；`snap_grid` `ARGUMENT_SELECTORS` 黄金表加入 `COMPONENTPATTERN`/`HOLE`；`weldcutlist_export.rs` clippy `type_complexity` 用 `WriteLog` 别名修正；`cargo fmt --all`；`cad-app/src/lib.rs` 导出 `ComponentPatternInput`/`HoleInput`。 |
| `90f8190bf` | 插件子模块 `plugins/ai-agent` 的 `MECHANICAL_COMMANDS` 镜像加入 `COMPONENTPATTERN`、`HOLE`、`WELDCUTLISTEXPORT`（子模块内提交 `9da9519`；**未推送到远端**，仅本地 gitlink 更新）。 |
| 本轮验证 | 本文件 + 4 份 lane 验证文档 + `docs/evidence/mechanical-ui-r95-2026-12-25/`。 |

lane 验证文档：`docs/validation-mechanical-ui-r95-custom-properties.md`、
`docs/validation-mechanical-ui-r95-component-pattern.md`、
`docs/validation-mechanical-ui-r95-hole.md`、
`docs/validation-mechanical-ui-r95-cutlist-export.md`。

## 2. 本轮用户可见变化

- Task Pane 图标栏出现真实“自定义属性”：打开抽屉显示文档摘要字段（标题/作者/主题/关键词/
  备注）与自定义字符串属性，可新增/编辑/删除（应用时以既有 `DWGPROPS` 命令写入宿主）；
  无文档或无 `documentProperties` 块时明确显示“没有可用的文档属性”并禁用表单。官方条目相对
  顺序对齐为 Resources → File Explorer → View Palette → Appearance → Custom Properties，
  自有额外入口排在官方组之后；简化界面 allowed 仍只有 View Palette / Appearance。
- 装配体功能区出现“线性零部件阵列”按钮，打开左托盘面板；选中模型空间 INSERT 后可设置
  实例总数与 (dx,dy,dz) 步距并执行真实 `COMPONENTPATTERN LINEAR …`（无选择/非法输入本地
  拒发，宿主拒绝原样显示）。
- 特征功能区出现“孔”按钮，打开左托盘面板；输入 x/y/直径/深度或勾选通孔，对选中的单个
  精确实体执行真实 `HOLE …`。面板文案明确“仅支持简单竖直孔，不是完整 Hole Wizard”。
- 工程图功能区的图纸表格面板新增“CSV 路径 + 导出切割清单（CSV）”真实导出（`WELDCUTLISTEXPORT`），
  与纸面切割清单同源、输出 RFC 4180 CSV、不改图纸。
- 以上动作型托盘面板现在点击功能区按钮即切到对应面板（主控修复的 `DomainTray` 焦点请求消费；
  此前这些面板只在源码/模型测试里可达，真实界面点击后不显示）。

## 3. 主控验证（2026-12-26，Linux 主开发宿主）

```text
cargo check -p cad-app -p cad-ui-core --all-targets --locked   PASS (Finished dev profile 1m32s)
cargo test -p cad-app --lib --locked                           PASS 4631 passed / 0 failed / 3 ignored
cargo test -p cad-ui-core --lib --locked                       PASS 1430 passed / 0 failed / 1 ignored
cargo test -p cad-app component_pattern --locked              PASS 4 passed
cargo test -p cad-app tests::drawing::hole --locked            PASS (hole 6 tests; 其它二进制 0)
cargo test -p cad-ui-core hole --locked                        PASS
cargo test -p cad-ui-core weldcutlistexport --locked           PASS 6 passed
cargo test -p cad-ui-core command_normalization_covers_every_variant --locked  PASS
cargo test -p cad-ui-core extended_vocabulary --locked         PASS
cargo test -p cad-ui-core the_snapunit_grammar_is_the_documented_one --locked  PASS 1 passed
cargo clippy -p cad-app -p cad-ui-core --all-targets --locked -- -D warnings   PASS
cargo fmt --all -- --check                                     PASS
(cd apps/desktop-ui && npm test)                               PASS 6219 passed / 0 failed（含 tsc）
(cd apps/desktop-ui && npm run build)                          PASS EXIT 0
python3 scripts/check-i18n.py                                  PASS 10685 keys, 2 catalogs
python3 scripts/check-file-size.py                             PASS 7027 files, limit 1000
python3 scripts/check-file-naming.py                           PASS
python3 scripts/check-command-docs.py                          PASS 0 mismatches
python3 scripts/check-architecture.py                          PASS 42 packages
python3 scripts/check-tauri-capabilities.py                    PASS (static text check only)
python3 scripts/check-fixture-manifest.py                      PASS 50 fixtures
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked  PASS
```

未运行：`cargo test --workspace --locked` 全量、全量 clippy、web/wasm 构建、Windows/macOS/
Android/iOS 构建、真实 GPU / 真机 / OS 输入验收、像素 diff。上述未运行项全部 **NOT RUN /
NOT VERIFIED**。

## 4. 项目自带截图基础设施 + 真实宿主探针

只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback + WebKitGTK snapshot），
**没有使用系统截图工具**。Weston headless 1600×1000 + lavapipe（软件 Vulkan），内容区
1600×931；页面内合成 DOM 点击/输入由 `YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。
截图为软件渲染证据，不是真实 GPU/物理显示器验收。

证据目录：`docs/evidence/mechanical-ui-r95-2026-12-25/`。

| 运行 | 输入 | 读回结果（真实宿主 `window.__yacr_cad_script`） |
|---|---|---|
| `r95-ui-full.png`（`--at 20 --timeout 120`，probe delay 8s/readback 10s） | 同上 fixture `/tmp/sw26-r94-a.ymodel` | Task Pane 条目顺序 `resources, file_explorer, view_palette, appearance, custom_properties, properties, parameters, fileinfo, recent, options, action_recorder, diagnostics`；`customPropertiesEntry=true`、`customPropertiesBody=true`（正文“没有可用的文档属性。…”）；`assemblyTab=true`、`componentPatternButton=true`、`componentPatternPanel=true`、面板正文含实例总数/步距/创建阵列；`featuresTab=true`、`holeButton=true`、`holePanel=true`、面板正文含 X/Y/直径/深度/通孔/切除孔；`drawingTab=true`、`cutlistButton=true`、`cutlistExportInput=true`、`cutlistExportButton=true`。 |
| `r95-hole-panel.png`（`--at 14 --timeout 100`，delay 8s/readback 4s） | 同上 | `featuresTab=true`、`holeButton=true`、`holePanel=true`、`holeText` 含“仅支持简单竖直孔…”；左托盘显示孔面板。 |
| `r95-pattern-panel.png` | 同上 | `assemblyTab=true`、`componentPatternButton=true`、`componentPatternPanel=true`、`componentPatternText` 含实例总数/步距；左托盘显示线性零部件阵列面板。 |

人工看图（多模态）确认：截图 1 左托盘为图纸表格面板（含“CSV 路径 + 导出切割清单（CSV）”），
右侧 Task Pane 抽屉为“自定义属性”；截图 2 左托盘为“孔”面板（X/Y/直径/深度、通孔、切除孔）；
截图 3 左托盘为“线性零部件阵列”面板，Assembly 功能区页签高亮。探针中两个面板在修复前后
的对比（`componentPatternPanel`/`holePanel` false→true）直接证明 `DomainTray` 焦点接线修复生效。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/Web 运行时；
真实宿主上用鼠标点面板按钮实际执行 `HOLE`/`COMPONENTPATTERN`/`WELDCUTLISTEXPORT` 的端到端
（本轮只验证面板出现、模型/合同测试与命令解析；真实 body 选择/文件系统写入/WCS 方向未在
GUI 点验）；Task Pane 面板在真实带 `documentProperties` 文档上的编辑/应用回读未点验；大文件/
窄屏/滚动/缩放布局未逐项点验；跨平台未验证。

## 5. 与参考的剩余差距（下一轮候选）

1. Context Toolbar：`Show flip alignment and lock rotation after quick mates` 仍未实现
   （需要真实的 mate 对齐翻转持久化/求解语义，纯偏好开关不足以成立）。
2. Simplified Interface：官方 Basic Assembly Tools / Basic Drawing Tools 与按文档类型切换
   CommandManager 页签仍缺（本构建无显式文档类型模型）。3DEXPERIENCE / Design Library 等
   联网内容按用户要求不实现。
3. Task Pane File Explorer 打开/插入文件仍缺（需要跨载体的按路径打开通道）；官方 Custom
   Properties 的 Property Tab Builder 自定义界面未实现（现为真实文档属性的通用表单）。
4. DisplayManager 的 Cameras / Lights / Decals 真实数据仍缺。
5. Hole Wizard 完整能力（草图点/面法向/标准孔规格/特征历史重建）未实现（`HOLE` 是简单
   竖直孔第一片）；零部件阵列的圆周/镜像变体未实现；`WELDCUTLISTEXPORT` 仅 Linux 契约/测试
   证据，其它载体运行时 NOT VERIFIED。
6. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。

## 6. 证据边界

本轮所有“通过”均为 Linux 主开发宿主的源码/合同/单元测试、CLI 构建与 headless Weston +
lavapipe 的软件渲染截图；不能推广为真实 GPU、真机、物理输入或其它平台验收。子智能体未运行
任何测试/构建，lane 文档中的 NOT RUN 记录保持不变；`plugins/ai-agent` 的 gitlink 更新仅在
本地（未 push 远端），若后续推送需先把子模块提交发布到 `yacr-ai-agent` 远端。
