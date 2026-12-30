# BIM 域 R14：设计选项、基点/测量点、范围框、Ribbon 适配、起始页（2026-12-30，总第 321 轮）

本轮 6 个子代理并行（`r14-designoptions`、`r14-designoptionsui`、`r14-datumpoints`、`r14-scopebox`、`r14-ribbonfit`、`r14-startpanel`），`r14-registry` 统一接线。用户可见文案不出现产品名/开发说明；UI 参考官方 2026 帮助页截图（仅 `/tmp` 对照，不复制资源）。

## 1. 本轮新增能力

| 能力 | 行为摘要 |
|---|---|
| 设计选项 `DESIGNOPTIONS <name> [ASSIGN]` | 新文档表 `tables/design-options.json` 单行数组（`active`、`options` 1..=256 唯一规范名、`assignments` 规范十进制 EntityId→option）；无表=None；`.ymodel` 写 minor **106→107**（`FORMAT_MINOR=107`、`FORMAT_MINOR_DESIGN_OPTIONS=107`、表条目 53→54、gate、低 minor 带表拒绝）。命令创建/追加选项并设为 active；`ASSIGN` 把 1..=64 个整顶层实体写入/覆盖 assignments；同内容 no-op；一 revision、不记 undo；诊断 `designoptions.applied`。状态投影 `cad_status.activeDesignOption/designOptions`（camelCase，无表省略；前端解析兼容）。 |
| 设计选项面板 `BimDesignOptions` | 管理 > 项目设置“设计选项”action 打开左托盘面板：选项名称输入、列表（来自 `cad_status.designOptions`，高亮 activeDesignOption，点击填充）、“分配给所选”复选框、“应用”按钮派发 `DESIGNOPTIONS <name> [ASSIGN]`；名称 1..=64 无控制字符、末 token 为 ASSIGN 的名称被禁止（与语法冲突）；7 个 `bim.designoptions.*` 键。 |
| 项目基点 `PROJECTBASEPOINT <x> <y> <z>` | 每个文档最多一个 BIM 标记（category `project_base_point`，固定名 Project Base Point）；以 Model 空间 `AcDbPoint` 位于 (x,y,z)，psets Identity Data X/Y/Z、Dimensions X/Y/Z；首次创建、再次原位更新同一 entity id（保留 layer/draw_order/其它 psets）；一 revision/一步 undo/redo；诊断 `projectbasepoint.applied`；坐标有限 |coord|<=1e6；重复标记取最小 id 更新并保留其余；markers `projectbasepoint.payload/x/y/z/...`。 |
| 测量点 `SURVEYPOINT <x> <y> <z>` | 同契约，category `survey_point`、名称 Survey Point、诊断 `surveypoint.applied`；与项目基点相互独立。 |
| 范围框 `SCOPEBOX <x1> <y1> <x2> <y2> [name]` | 归一化 min/max；xy 相反/零宽零高拒绝；在模型空间 z=0 创建底部闭合 Polyline + 4 条竖向 Line + 顶部闭合 Polyline（共 6 实体，竖向高度=`height=|y2-y1|`），不填充、无 modeler；BIM category `scope_box` 挂首实体，Infos Dimensions MinX/MaxX/MinY/MaxY/Width/Height/Height3D/MinZ/MaxZ + Identity Data；自动名 `Scope Box N` 或显式名（1..=64 无控制字符）；一 revision/一步 undo/redo；诊断 `scopebox.applied`；静态参考边界，不做视图裁剪联动（已文档化）。 |
| Ribbon 适配 | 基于官方 2026 Ribbon 截图：BIM 大按钮图标 CSS 26→**32px**（共享 `RibbonButton` 仍 26px，其它域不变）；大按钮 min-width 64→60px、面板 padding 10→8px、small 列宽 108→104px、small gap 5→4px、padding 7→5px；1920 宽度下 Architecture 页签总宽 ≈1874px（原 ≈1986），修改面板 10 个工具（含特性匹配）完整显示、无 end cue；窄窗口仍溢出分页。 |
| 起始页视觉保真 | 参考官方 2026 Start 选项卡截图：新增 `start-panel.css`（页面灰阶渐变、白色内容卡、品牌 mark/字标/tagline、40px 卡片按钮、Open 主按钮、列表行/pin 卡片、响应式 ≤900/≤640），从 `style.css` 迁出旧 `.start-panel*` 规则；保留 OPEN/NEW/最近文件/固定/恢复快照/viewer 分支行为；无新增 i18n 键/无外链图片。 |

## 2. 注册、计数、i18n 与文案

- 基础 `CommandId` 新增 `DesignOptions`、`ProjectBasePoint`、`SurveyPoint`、`ScopeBox`（**432→436**，均 Work-only）；`ArchCommand` 4 变体 + `DesignOptionsInput{name,assign}`、`DatumPointInput{x,y,z}`、`ScopeBoxInput{x1,y1,x2,y2,name}`；`app_arch.rs` 注册 `design_options`/`datum_points`/`scope_box`；`tests/drawing/mod.rs` 注册 3 个 R14 测试模块。
- cad-ui-core：`command_table/r13.rs` 4 行（`DESIGNOPTIONS/PROJECTBASEPOINT/SURVEYPOINT/SCOPEBOX`）；`ARGUMENT_SELECTORS` +4（`VIEWTEMPLATE` 后）；新 `bim_r13_arguments.rs`（DESIGNOPTIONS 末尾 ASSIGN；PROJECTBASEPOINT/SURVEYPOINT 3 decimals；SCOPEBOX 4 decimals+可选 name）；tests_commands/bim_r13_arguments.rs；`command_vocabulary` +4；`EXPECTED_COMMAND_COUNT` **432→436**；snap_grid selector 列表 +4。
- 前端：`ARGUMENT_COMMANDS` **395→399**（末项 `SCOPEBOX`）；catalog 4 行（DESIGNOPTIONS 用 `bim.designoptions.title`+`bimDomainTray`；PROJECTBASEPOINT/SURVEYPOINT/SCOPEBOX 用新增 `bim.item.*` 键 + 现有 `bimLevel`/`bimGrid`/`bimSection`）；command-domains/grammar/command-text/helpers 同步；精确列表与长度测试（3+3）同步；`bim-r10/r11/r13-registry` 末尾断言同步。
- i18n 新增 10 键（designoptions 7 + `bim.item.project_base_point/survey_point/scope_box` 3），**11373→11383**；20 个计数测试同步。
- 面板/功能区：`BIM_TRAY` 新增 `bim.design_options`（kind `bimDesignOptions`），slots/registry/tray-body 同步；`SHELL_ACTIONS.designOptions`/`PANEL_ACTIONS.designOptions` 聚焦；管理 > 项目设置新增行 `bim.design_options`（icon `bimDomainTray`）；fixture tray 加该项，`pendingTools` 仍 `[]`。
- 插件镜像：`plugins/ai-agent/src/domains/command-ownership.ts` 加入 `DESIGNOPTIONS/PROJECTBASEPOINT/SURVEYPOINT/SCOPEBOX`（子模块提交 + gitlink）。
- 修复：designoptions store-zip top-tier 断言链（DESIGN_OPTIONS=107、VIEW_TEMPLATES=106、WORKSETS=105…）；datumpoints `unused_mut`；ribbonfit 测试 `px()` 兼容裸 `0`/多 token 值；cargo fmt 重排。

## 3. 验证记录（主控，2026-12-30 Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked -- --test-threads=1` | **6098 passed，0 failed，3 ignored** |
| `cargo test -p cad-ui-core --lib --locked` | **1758 passed，0 failed，1 ignored** |
| `cargo test -p cad-db --lib --locked` | **648 passed** |
| `cargo test -p cad-store-zip --locked` | lib **49 passed**；全量集成测试通过（含 design_options_minor 等） |
| `cargo test -p cad-history --lib --locked` | **44 passed** |
| `cargo test -p cad-domain --lib --locked` | **403 passed** |
| `cargo test -p cad-host --lib --locked -- --test-threads=1` | **750 passed** |
| `(cd apps/desktop-ui && npm test)` | **7168 passed / 0 failed**；`npm run typecheck` PASS |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy -p cad-app -p cad-ui-core -p cad-db -p cad-domain -p cad-store-zip -p cad-history -p cad-host -p cad-connector-rvt --lib --locked -- -D warnings -A clippy::module-inception` | PASS |
| `check-i18n.py` | OK，**11383 keys** |
| `check-file-size.py` | OK，**8874 files / limit 1000** |
| `check-command-docs.py` / `check-architecture.py` / `check-fixture-manifest.py` / `check-file-naming.py` | PASS（0 mismatches / 42 packages / 51 fixtures / 无非法命名） |
| `(cd apps/desktop-ui && npm run build)` / `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |

## 4. 真实宿主 GUI 证据（合成 IPC/DOM 点击，非 OS 键鼠）

- 目录 `docs/evidence/bim-r14-2026-12-30/`：`01-main.png`、`02-designoptions.png`、`03-datum.png` + 3 log + README；探针 `scripts/lib/linux-bim/r14-evidence.js`；`scripts/capture-full.sh --no-build`；Wayland + Vulkan Quadro P620；`fixtures/dwg/synthetic-four-lines.dwg`，域 `bim`。
- `01-main.png`：建筑选项卡 32px 大图标；修改面板 10 个工具全部可见（`matchPropertiesVisible=true`，含“特性匹配”）；`ribbon__panels` clientWidth=scrollWidth=1920、`cues=0`（无溢出箭头）；`coloredInline=100`；`cad command rejected=0`。
- `02-designoptions.png`：执行 `DESIGNOPTIONS Main Model`、`DESIGNOPTIONS Architecture` 后管理 > 项目设置 > 设计选项打开面板：显示 Main Model/Architecture 列表且 Architecture 高亮（`activeDesignOption="Architecture"`、`designOptions=["Main Model","Architecture"]`、`panelPresent=true`）。
- `03-datum.png`：执行 `PROJECTBASEPOINT 1 2 0`、`SURVEYPOINT 5 6 0`、`SCOPEBOX 0 0 4 3 Zone A`、`FIT` 全部 `accepted:true`；实体数 12；画面可见范围框矩形线框与基点十字标记；`cad command rejected=0`。
- 起始页样式仅源码测试/静态检查（capture-full 默认启动带草稿文档，未得到欢迎页真机截图）。

## 5. 未运行 / NOT VERIFIED

- 全量 `cargo test --workspace --locked -- --test-threads=1`、wasm/Android/iOS/Windows/macOS 运行时：**NOT RUN / NOT VERIFIED**。
- 设计选项仅存储 active/options/assignments（不实现按选项显示的几何可见性/过滤切换；面板无删除/重命名；表无 undo）；`DESIGNOPTIONS` 缺少交互式删除。
- 项目基点/测量点为单个 `AcDbPoint` 标记（无官方罗盘十字/N-S-E-W 角度显示）；重复标记只更新最小 id 并保留其余；无移动拖动交互。
- `SCOPEBOX` 为 3D 线框参考边界（6 实体），竖向高度取 `|y2-y1|`；不做视图裁剪联动；每次创建新框，无更新/删除。
- Ribbon 32px 大图标/修改面板适配按 zh-CN 1920 宽度计算与截图验证；英文 locale/其它宽度（≤1366 仍按共享逻辑溢出分页）未逐像素验证；共享 `RibbonButton` 仍 26px 供其它域。
- 起始页仅源码/样式测试与静态核对，未获得真实欢迎页截图（capture-full 默认带草稿文档）；暗色主题/窄屏/数据列表实际渲染未目视；官方 Start 右侧通告/模板/示例区域因无真实数据与键未实现。
- 其它门禁（check-tauri-capabilities/check-workflows 等）：NOT RUN。
