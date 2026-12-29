# BIM 域 Revit 复刻 R1 验证（2026-12-29，总第 307 轮）

范围：`bim` 应用域第 1 轮“Revit 风格能力落地 + 2026 官方界面交互复刻”。
本轮真实落地 14 条余留官方工具、项目浏览器 2026 固定页签/搜索/键盘行为、
选项栏（Options Bar）与官方中文选项卡名 `钢`。**全部用户可见文案不出现参考产品名，
不写开发说明**；不复制官方图标/截图/资源（参考截图只用于本地对照，不入库）。

## 1. 参考来源（Revit 2026 中文帮助文档，2026-12-29 本地下载对照）

- 用户界面的组成部分：`https://help.autodesk.com/cloudhelp/2026/CHS/Revit-GetStarted/files/GUID-7793667D-5657-4382-9BEC-F7CB6AC8F53E.htm`
- 功能区：`…/files/GUID-1CA04013-04CE-4F55-9B0C-68FD7E7FF80B.htm`（展开面板/对话框启动器/上下文功能区选项卡）
- 项目浏览器：`…/files/GUID-C8D3E5A6-02A5-43A9-AFFC-D49DD27398B1.htm`
  （8 个固定页签“全部/视图/图例/明细表/图纸/族/组/链接”；搜索在所有页签生效、关键字高亮、
  方向键移动、Enter 打开；右键展开/收拢选定项与全部；Ctrl+滚轮缩放）
- 选项栏：`…/files/GUID-28BDE98C-E8A9-4C74-8ABC-9DABD13163D9.htm`
  （位于功能区下方、随当前工具或选中图元显示条件工具；右键“固定在底部”移到状态栏上方）
- 属性选项板：`…/files/GUID-A764EA7A-FE26-469B-857C-F3A70812FC34.htm`
- 状态栏：`…/files/GUID-23CCC541-4E99-4BCF-B1BA-3271F66477D0.htm`
- 视图控制栏：`…/files/GUID-42872B9F-A4DE-472A-A88C-77879ACEC93E.htm`
- 类型选择器：`…/files/GUID-2EC56489-AFA3-4593-B161-BEC461FC8E27.htm`
- 截图对照（2026 选项卡条实拍）：`…/images/GUID-632AB75F-370C-4CD7-94B7-61EB4DDDAFB3.png`
  （“钢”而非“钢铁”）、`…/images/GUID-5407BAF8-94D7-488D-83A5-AB3CBE2E044D.png`（上下文“修改 | 墙”）、
  `…/images/GUID-453F6BD3-DC8C-4142-9996-F7BCEB6CEB46.png`（界面总览）、
  `…/images/GUID-EA851C30-BBFA-428B-97B3-041F19889F47.png`（类型选择器）、
  `…/images/GUID-563B0990-7903-4E2A-A398-A4D658D99AA9.png`（状态栏）。

## 2. 本轮落地

### 2.1 14 条官方工具（真实实现，非占位）

全部是精确 `AcDb3dSolid` + 同一 revision/撤销步的 BIM 身份（`native`、`declared`）：

| 命令 | 语法 | 真实几何 | 类别 |
|---|---|---|---|
| `RAILING` | `<x1> <y1> <x2> <y2> <height> <spacing> [name]` | 竖直梳状闭合剖面（顶栏杆+立柱）沿水平法向挤出 0.05；面积 shoelace 真实计算 | railing |
| `TRUSS` | `<x1> <y1> <x2> <y2> <height> <panels> [name]` | 下弦/上弦/竖杆(panels+1)/交替斜腹杆(panels)，`2·panels+3` 根矩形截面杆件同一步提交；首杆带身份 | truss |
| `WALLFOUNDATION` | `<x1> <y1> <x2> <y2> <width> <height> [name]` | 以基线为中心线的矩形条基沿 +Z 挤出 | wall_foundation |
| `PILEFOUNDATION` | `<x> <y> <diameter> <depth> [name]` | 整圆剖面沿 −Z 挤出圆柱桩 | pile_foundation |
| `REBAR` | `<x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]` | 任意 3D 基线圆剖面挤出直钢筋 | rebar |
| `REBARSET` | `<x1> <y1> <x2> <y2> <bar_length> <diameter> <spacing> [name]` | 沿 XY 分布线按 `floor(D/spacing+1e-9)+1` 根生成平行圆钢筋（上限 512，超限 `rebarset.count` 拒绝不截断） | rebar_set |
| `MECHANICALEQUIPMENT` | `<x> <y> <width> <depth> <height> [name]` | 矩形设备体沿 +Z 挤出 | mechanical_equipment |
| `PLUMBINGFIXTURE` | 同上 | 同上 | plumbing_fixture |
| `ELECTRICALEQUIPMENT` | 同上 | 同上 | electrical_equipment |
| `LIGHTINGFIXTURE` | 同上 | 同上 | lighting_fixture |
| `DUCTFITTING` | `<x> <y> <z> <width> <arm> <height> [name]` | 6 点 L 形风管弯头剖面沿 +Z 挤出（`arm > width`）；`Area=2·arm·w−w²` | duct_fitting |
| `PIPEFITTING` | `<x> <y> <z> <diameter> <arm> [name]` | 两段整圆圆柱（+X/+Y）经精确布尔并集 Union 成一体；`LegVolume` 明示为两腿之和而非净体积（`arm > diameter/2`） | pipe_fitting |
| `TAG` | `[<x> <y>]` | 选中 1 个带 BIM 身份构件：TEXT（Name 或 Category）+ 引线 LINE，文本实体带 `tag` 身份与 `TaggedEntity` psets；自动摆位/显式锚点 | tag（静态注释） |
| `SYMBOL` | `<x> <y> [label]` | 圆（半径 2）+ 水平/垂直十字线 + 可选 TEXT（字高 2.5），主实体带 `symbol` 身份 | symbol（静态注释） |

- 每条命令拒绝输入时零写入/零 revision/零 undo；无 modeler 的载体经共享 `exact_solid`
  返回 `unsupported-runtime: solid-modeler`。稳定拒绝 marker 见各模块文件头（`<cmd>.payload/point/length/...`）。
- 诚实边界：直段杆件/直基线/单平面；无节点板/连接/弯钩/保护层/族设备形状/曲面弯头/法兰；
  `TAG` 是静态标注（关联仅存于标记 psets，不随构件移动/删除联动）；`SYMBOL` 无族符号库。
- 共享注册层：`CommandId` 14 变体（`Work-only`）、`ArchCommand` 14 变体与 11 个输入结构体、
  `cad-app` 分发、`cad-ui-core` 命令表 14 条与类型化参数解析（`bim_extra_arguments.rs`）、
  前端 `BIM_COMMANDS`/catalog/语法门/ribbon 行由 pending 改为真实命令、插件命令归属镜像。
- 命令归属仍由前端 `BIM_COMMANDS` 单表过滤；`TAG`/`SYMBOL` 是 BIM 专属。

### 2.2 项目浏览器 2026（`project-browser.tsx` / `project-browser-model.ts` / `project-browser-rows.tsx`）

- 固定 8 页签：全部/视图/图例/明细表/图纸/族/组/链接（默认“全部”；页签顺序与官方一致，
  “全部”按官方分类顺序展示 views/legends/schedules/sheets/families/groups/links）。
- 图例分类无宿主数据 → 诚实空状态“没有图例。”，不伪造行。
- 搜索：过滤当前页签（“全部”覆盖所有分类），匹配片段以 `<mark>` 高亮；切换页签保留查询词；
  搜索期间结果强制展开、清空后恢复原展开集（不修改展开集合）。
- 键盘：方向键上/下移动活动行（`aria-activedescendant`），Enter 执行活动行的真实目标
  （`command`/`action`/`entityIds`，与点击同一路径），Escape 清空搜索。
- 右键菜单：展开/收拢选定项、展开全部/收拢全部（`role=menu`，点击外部/Escape 关闭）。
- Ctrl+滚轮缩放树字号 8–20px（本地会话态，不持久化）。
- 行为文档：`docs/project-browser-2026.md`。

### 2.3 选项栏（`BimOptionsBar.tsx` / `options-bar-model.ts` / `options-bar-placement.ts` / `options-bar.css`）

- 新增域槽 `optionsBar`（`DomainSlot`/`DomainUiLayout`/registry/插件 patch，仅 `bim` 注册；
  其它域不渲染不占空间）。默认渲染在功能区正下方；右键菜单“固定在底部”（`menuitemcheckbox`，
  `aria-checked`）切换到状态栏上方。位置为会话内存态（不写文档、不落盘、不发 IPC）。
- 内容只来自真实状态：选中时 `修改 | <bim_category → bim_type → 类型名>` + 真实“属性”按钮；
  多选同类显示类别、全 mixed 显示“多个选择”；`cad_status.tool.key` 存在时显示真实工具名 +
  受门控的“取消”（`CANCEL`）。无选中且无工具时渲染 26px 空栏，不显示假选项。
- 活动工具参数控件（`tool.params`）本轮未做，不伪造；紧凑移动布局/洁净屏幕/功能区隐藏/只读查看器不渲染。

### 2.4 官方文案修正

- `bim.tab.steel` 中文 `钢铁` → `钢`（与 2026 帮助截图一致）。
- `bim.pending.kernel` / `bim.pending.mep` 文案同步：把本轮已落地工具移出“暂不可用”列表，
  保留真实未落地项（非矩形/独立/锚定洞口、钢筋保护层、颜色方案、连接、链接、族加载/类型编辑、
  图例、分区与体量、按面建墙/屋顶/幕墙、地形与场地、复制监视/协调审查、工作共享、
  视图复制/标注与阶段、系统浏览器/检查系统、HVAC 分区等）。

## 3. 验证记录（2026-12-29，Linux 主开发宿主）

环境：Rust 1.99.1 / cargo 1.99.1；Node v24.23.0；Linux Wayland（`wayland-0`），
Vulkan adapter `Quadro P620`（`device_type=discrete_gpu`，本机日志）。

| 命令 | 结果 |
|---|---|
| `cargo check -p cad-app -p cad-ui-core --all-targets --locked` | exit 0（Wave1 合并后） |
| `cargo test -p cad-ui-core --lib --locked` | 1678 passed，0 failed，1 ignored（含新增 `bim_extra_arguments` 4 项） |
| `cargo test -p cad-app --lib --locked` | 5808 passed，0 failed，3 ignored（含新增 6 个 `bim_r1_*` 测试模块共 41 项） |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy -p cad-app -p cad-ui-core --lib --locked -- -D warnings -A clippy::module-inception` | exit 0 |
| `python3 scripts/check-i18n.py` | OK，11284 keys，两侧 key/占位符一致，静态引用全部解析，无硬编码 CJK |
| `python3 scripts/check-file-size.py` | OK（8613 文件，上限 500 行） |
| `python3 scripts/check-file-naming.py` | OK |
| `python3 scripts/check-architecture.py` | OK（42 packages，无环、边界保持） |
| `(cd apps/desktop-ui && npm test)` | exit 0：tsc（四工程）通过；Node 6854 passed / 0 failed |
| `(cd apps/desktop-ui && npm run build)` | exit 0：`index-Pont1H6v.css 833.82 kB` / `index-BMBbs4wH.js 4,891.41 kB` |
| `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |
| GUI 证据运行（真实 Wayland + Vulkan，`scripts/capture-full.sh --no-build`） | 5 张 PNG + 探针读回，见 §4 |

- clippy 说明：不加 `-A clippy::module-inception` 时，`cad-db` / `cad-kernel-adapter` 的既有
  `mod x` 同名模块触发 clippy 1.99 的 `module_inception`（`-D warnings` 下失败），与本轮改动无关；
  本轮仅对本轮改动 crate 以允许该既有 lint 的方式跑通 `-D warnings`。
- 前端测试首轮 22 项失败均为 i18n key 总数守卫（11264→11284）与 `ARGUMENT_COMMANDS` 总数
  （329→343）；已由主控派发 teammate 更新 20 个测试文件的精确计数后复跑通过。
- 复测又发现两类问题并已派发修复后复跑通过：① `cargo fmt` 后 5 个 `bim_r1_*` Rust 测试模块
  超过 500 行，已按语义拆为 11 个模块（`bim_r1_{rebar,rebar_set,fitting,fitting_pipe,equipment,equipment_lifecycle,foundation,foundation_pile,railing,railing_truss,tag}.rs`，
  测试函数一一对应，共 41 项不变）；② 2 个前端测试仍读取已合并删除的 `docs/i18n-fragments/*.json`，
  已改为读取合并后的 `crates/cad-ui-core/i18n/{zh-CN,en}.json` 并保留原断言强度。
  复跑：`cargo test -p cad-app --lib` 5808 passed，`npm test` 6854/6854，`cargo fmt --check`、
  file-size（8618 文件）/naming/i18n/architecture 全 PASS。

## 4. 真实宿主 GUI 证据（合成 IPC，非 OS 键鼠）

- 证据目录：`docs/evidence/bim-r1-2026-12-29/`（5 张 PNG + README）。截图由应用自身
  `cad_capture_full`（CAD 读回 + WebKitGTK 快照合成）写出，**未使用系统截图工具**。
- 探针：`scripts/lib/linux-bim/r1-evidence.js`。切换 `bim` 域后经 `cad_command` 依次执行
  14 条新命令（`WALL` 等场景 + 13 条新命令 + `SYMBOL`），选中 `AcDb3dSolid #5`（墙），
  `ZOOM EXTENTS`，并合成点击 ribbon 选项卡/项目浏览器页签/`SWITCH2D3D`。
- 5 次运行读回一致：`entityBefore=4`、`entityAfter=42`；14 条命令全部 `{"accepted":true}`；
  `optionsBarPresent=true`、`optionsBarTitle="修改 | wall"`；点击成功页签：建筑、结构、系统、注释、
  结构（3D）。证据图目视核对：架构/结构/系统/注释页的对应行已为可用工具（不再是禁用 pending 样式）；
  项目浏览器显示 8 页签（全部/视图/图例/明细表/图纸/族/组/链接）；选项栏位于功能区下方并显示
  `修改 | wall` + 属性；3D 视图中可见墙、桁架、栏杆、基础、钢筋集、设备体、管件弯头与符号。
- 边界：DOM 点击与 IPC 均为合成（非真实鼠标键盘）；PNG 仅作布局/行为证据，**不做像素 diff、
  着色/性能结论**；未对真实内核的每条几何做像素级断言（内核侧由既有 `cad-kernel-solidcore`
  测试覆盖；本轮新命令的精确参数由 fake modeler 合同测试钉死；真机 3D 视图只证明命令被接受且
  几何可见）。

## 5. 未运行 / NOT VERIFIED

- `cargo test --workspace --locked -- --test-threads=1`（全量）：**NOT RUN**（仅跑改动 crate 的
  lib 测试与新增契约测试）；`cargo check --workspace --all-targets`：**NOT RUN**。
- wasm 目标 `cargo check -p app-web --target wasm32-unknown-unknown`、Android/iOS/Windows/macOS
  编译与运行时：**NOT RUN / NOT VERIFIED**。
- `scripts/check-tauri-capabilities.py`、`check-fixture-manifest.py`、`check-command-docs.py`
  等其余门禁：**NOT RUN**（本轮未改这些区域；`bim` fixture 的 `pendingTools` 已按实更新）。
- 项目浏览器的跨页签搜索（官方“搜索在所有页签生效”）本轮实现为“当前页签内过滤，‘全部’页签覆盖
  所有分类”；跨页签合并结果未实现，文档已写明。Ctrl+滚轮缩放为会话态不持久化。
- 选项栏的活动工具参数控件、右键“固定在底部”的落盘持久化未实现（位置仅会话内）；
  选项栏在紧凑移动布局不渲染。
- 其余官方工具仍 pending：非矩形/独立/锚定洞口、钢筋保护层、颜色方案、连接、链接/族加载与类型编辑、
  图例（数据）、分区与体量、按面建墙/屋顶/幕墙、地形与场地、复制监视/协调审查、工作共享、
  视图复制/标注/阶段、系统浏览器/检查系统、HVAC 分区、钢/预制构件、Design Library/云族库等联网内容
  （按指示不实现）。

## 6. 本轮进度小结

- 已落地：14 条 BIM 官方工具；项目浏览器 2026 固定页签/搜索/键盘/展开收拢/缩放；选项栏（含底部固定）；
  `钢` 选项卡文案；i18n/测试/文档同步；真机 5 张截图证据。
- 下一轮候选（按官方剩余能力）：`CALLOUT` / `DUPLICATEVIEW`（视图创建/复制）、`COLORFILLLEGEND` /
  `MATERIALTAG`、`TOPOSURFACE`/`BUILDINGPAD`/`SITE`（场地网格）、状态栏官方布局（选择过滤器/
  后台进程/过滤计数）、`LOADFAMILY`（.rfa 导入）、`COVER`（保护层设置）等。
