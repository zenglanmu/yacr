# BIM 域 Revit 复刻 R3 验证（2026-12-29，总第 310 轮）

范围：`bim` 应用域第 3 轮——钢选项卡制作图元三条真实几何命令（`PLATE`/`BOLTS`/`WELDS`），
以及系统选项卡两条只读 MEP 报告命令（`SYSTEMBROWSER`/`CHECKSYSTEMS`）。**用户可见文案不出现参考产品名、不写开发说明**；
不复制官方图标/截图/资源（参考帮助页面与截图只作本地对照，不入库）。

## 1. 参考来源（Revit 2026 帮助文档）

- 钢制作图元：[Steel Fabrication Elements](https://help.autodesk.com/cloudhelp/2026/ENU/Revit-StructEng/files/GUID-0CB9D92E-F41A-46AB-A7D6-955F4B831425.htm)
  （钢选项卡 > 制作图元面板：板/Plate、螺栓/Bolts、焊缝/Welds；页面列出了 Create a Structural Plate、
  Place Bolts Along a Steel Element、Place a Weld between Structural Elements 等主题与界面截图）。
- 系统浏览器：[关于系统浏览器](https://help.autodesk.com/view/RVT/2026/CHS/?guid=GUID-66FB7394-007F-47F4-9107-A2DAAB533C77)
  （视图 > 窗口 > 用户界面 > 系统浏览器，F9；按系统/分区/分析系统或按规程显示 MEP 构件层级）。
- 检查系统：[检查风管系统](https://help.autodesk.com/cloudhelp/2024/CHS/Revit-MEPEng/files/GUID-F70AE6D6-8AF4-496F-8175-1BBD737FF8C2.htm)
  （确认各系统已指定给用户定义的系统并准确连接；系统未连接好、流量/需求配置不匹配、流向不匹配时给出警告）。

## 2. 本轮落地

### 2.1 钢制作图元（真实精确实体）

| 命令 | 语法 | 真实行为 | 类别 |
|---|---|---|---|
| `PLATE` | `<x1> <y1> <x2> <y2> <thickness> [name]` | 两角规范化成轴对齐矩形（`z=0`），4 条 LINE 逆时针闭合轮廓沿 `+Z` 精确挤出 `thickness` 的 `AcDb3dSolid`；psets `Dimensions`（Width/Depth/Thickness/Area/Volume）与 `Identity Data`；可选 Level | steel_plate |
| `BOLTS` | `<x1> <y1> <x2> <y2> <z> <diameter> <length> <count> [name]` | 在水平线段上均匀布置 `count` 根竖向螺栓（含两端），每根由两根圆柱组成：杆身（直径 `d`、长 `length`，从 `z` 向上）与圆头（直径 `1.6d`、高 `0.6d`，坐在杆身顶）；同一步事务 2·count 个实体，仅首根杆身带 BIM 身份；`count` 1..=64（超限 `bolts.count` 拒绝不截断）；psets Count/Diameter/Radius/ShankLength/HeadDiameter/HeadHeight/SegmentLength/Spacing/Volume 与 Start/End | steel_bolt |
| `WELDS` | `<x1> <y1> <z1> <x2> <y2> <z2> <leg> [name]` | 沿 3D 基线挤出直角等腰三角形截面（两肢 `leg`）形成直焊缝棱柱；截面轴 = `perpendicular(direction)` 与 `cross(side, direction)`；psets Length/Leg/Area/Volume 与 Start/End | steel_weld |

- 拒绝一律零写入/零 revision/零 undo；稳定 markers：`plate.payload/point/rect/thickness/name`、
  `bolts.payload/point/plane/count/segment/diameter/length/name`、`welds.payload/point/leg/direction/length/name`；
  无 modeler 的载体经共享 `exact_solid` 返回 `unsupported-runtime: solid-modeler`。
- 诚实边界：钢板是 `z=0` 平面上的单矩形直挤出（无斜板、开孔、折弯、型钢/板厚方向材料层）；螺栓是**圆**梭形
  杆身+圆头，不是六角头，无螺纹/垫圈/螺母/孔，且必须立在一条水平线段上（`bolts.plane` 拒绝倾斜）；焊缝是直
  三棱柱，无凸焊缝、多道焊、曲线焊缝、符号与连接件；不建立结构连接关系。

### 2.2 只读 MEP 报告（不写文档）

| 命令 | 语法 | 真实行为 |
|---|---|---|
| `SYSTEMBROWSER` | 无参数 | 读取文档全部 BIM 元素，按机械（duct/duct_fitting/mechanical_equipment/hvac_zone）、管道（pipe/pipe_fitting/plumbing_fixture）、电气（cable_tray/conduit/electrical_equipment/lighting_fixture）三专业分组，按类别输出数量与前 8 个构件名；其它 BIM 元素计入 `other`；空文档输出 `systembrowser.empty`。只读：无 revision/undo/实体变化。 |
| `CHECKSYSTEMS` | 无参数 | 只对带 `Identity Data` 的 `StartX/Y/Z`、`EndX/Y/Z` 声明的直段（duct、pipe、cable_tray、conduit）做端点连通检查：同类别且端点坐标在 1e-6 容差内重合的直段并成同一系统；报告每类别 run 数、连通系统数、开路端、孤立直段；列最多 8 条开路端详情；MEP 构件中没有直段端点的（管件、设备、分区、缺少坐标的导入构件）计入 unchecked 并明示未检查。只读。 |

- 报告以命令结果诊断输出（`checksystems.report`/`checksystems.open_ends`/`checksystems.unchecked`；
  `systembrowser.discipline`/`systembrowser.report`/`systembrowser.empty`），`objects` 返回被检查/列出的实体 id。
- 诚实边界：`SYSTEMBROWSER` 是**命令行报告**，不是停靠的层级窗口（无系统/分区/分析系统切换、列设置、
  右键菜单、F9 窗口）；`CHECKSYSTEMS` 只检查同类直段端点重合，不检查管件/设备连接器、流向/流量/需求配置、
  不生成图形警告标记，也不把端点坐标与构件几何相交关系做校验；这是 Revit 检查系统的一个显式有界子集。

### 2.3 共享注册与 UI

- cad-app：`CommandId` 新增 `Plate`/`Bolts`/`Welds`（Work-only）与 `CheckSystems`/`SystemBrowser`（只读）；
  `ArchCommand` 新增 `Plate(PlateInput)`/`Bolts(BoltsInput)`/`Welds(WeldsInput)`；`drawing_command` 分发写命令，
  `application_session_dispatch` 分发只读报告；`lib_reexports` 导出三个输入结构体。
- cad-ui-core：`COMMAND_TABLE` 的 R3 行单独放 `command_table/r3.rs`（保持既有 500 行拆分不回收）；`PLATE`/`BOLTS`/`WELDS`
  选择器进入 `ARGUMENT_SELECTORS`，新 `bim_r3_arguments.rs` 解析三条带参语法；`CHECKSYSTEMS`/`SYSTEMBROWSER` 是无参
  裸命令（不在 argument 选择器表）。
- desktop-ui：`catalog-extended` 新增 5 行；`command-domains` BIM 表新增 5 条；`argument-architecture-grammar` 新增
  `PLATE`/`BOLTS`/`WELDS` 语法门（`BOLTS` 第 8 个 token 为无符号数字，本地不判 0，主机按 `bolts.count` 拒绝）；
  `bim-tabs.ts` 中钢选项卡制作图元三行与系统选项卡系统检查两行由 pending 改为真实命令；`plugins/ai-agent` 的
  `command-ownership.ts` BIM 命令镜像同步（子模块工作区已改，未提交）。i18n 键数不变（11285），只更新
  `bim.pending.kernel`/`bim.pending.steel`/`bim.pending.mep` 文案，不再把已落地工具说成不可用。
- 配置/格式：无新持久化表、无 `.ymodel` minor 变化、无新 i18n key、无新图标资源。

## 3. 验证记录（2026-12-29，Linux 主开发宿主）

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib --locked` | 5843 passed，0 failed，3 ignored（含新 `bim_r3_steel` 6 项 + `bim_r3_systems` 5 项） |
| `cargo test -p cad-ui-core --lib --locked` | 1685 passed，0 failed，1 ignored（含 `bim_r3_arguments` 3 项、命令词表/语法表计数更新） |
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy -p cad-app -p cad-ui-core --lib --locked -- -D warnings -A clippy::module-inception` | exit 0 |
| `(cd apps/desktop-ui && npm test)` | tsc 多工程通过；Node **6871 passed / 0 failed** |
| `(cd apps/desktop-ui && npm run build)` | exit 0（index-C3bR5uV6.css 834.06 kB / index-C70ylvQK.js 4,896.06 kB） |
| `cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked` | exit 0 |
| `python3 scripts/check-i18n.py` | OK，11285 keys |
| `python3 scripts/check-file-size.py` | OK（8638 files，limit **1000**，本轮同时把门禁默认值调回 1000） |
| `python3 scripts/check-file-naming.py` / `check-architecture.py` | OK（42 packages） |
| GUI 证据运行（Wayland + Vulkan Quadro P620，`scripts/capture-full.sh --no-build`） | 2 张 PNG + 探针读回（见 §4） |

本轮修复/同步记录：

1. **门禁恢复 1000**：`scripts/check-file-size.py` 的 `DEFAULT_LIMIT` 500→1000、docstring 与
   `scripts/test-check-file-size.py` 边界用例（1000 通过 / 1001 失败、排序、豁免、缺 reason、Python `#`）
   同步更新；`AGENTS.md` 门禁命令说明改回 ≤1000 行。本轮已经按 500 拆出的 `command_table/r3.rs`、
   `bim_r3_*` 测试模块与 dispatch 精简保留不回并。详见 `docs/validation-file-size-1000-revert-2026-12-29.md`。
2. **既有测试同步**：`helpers-host-names-b.ts` 加 5 个命令；`COMMAND_CATALOG`/`ARGUMENT_COMMANDS` 快照
   列表（`zoom-argument`、`zoom-window-previous`、`point-display-sysvar`）加 `PLATE`/`BOLTS`/`WELDS`；
   `ARGUMENT_COMMANDS` 计数 352→355（`design-table-import-command`/`revision-table-export`/`table-list-exports`）；
   Rust `command_vocabulary` 加五个 `CommandId => "NAME"` 行、`EXPECTED_COMMAND_COUNT` 393→398、
   `snap_grid` 的 `ARGUMENT_SELECTORS` 加三个新选择器；`bim-domain.test.ts`/fixture pending 列表
   （39→34）、`domain-pending-copy`/`ui-copy-clean-batch9` 的 `bim.pending.mep` 断言同步；新增
   `bim-r3-registry.test.ts` 3 项与 grammar 断言。
3. **探针修正**：`MECHANICALEQUIPMENT` 是 5 个数值 token（无 z），初版探针多写一个 0 导致
   width=0 拒绝（日志 1 条 rejected）；改为 `MECHANICALEQUIPMENT 10 6 1 1 1 AHU 1` 后重拍，两轮日志
   `cad command rejected` 计数均为 0。

## 4. 真实宿主 GUI 证据（合成 IPC/指针，非 OS 键鼠）

- 证据目录：`docs/evidence/bim-r3-2026-12-29/`（2 PNG + 2 log + README）。截图由应用自身
  `cad_capture_full` 写出，**未使用系统截图工具**；探针 `scripts/lib/linux-bim/r3-evidence.js`
  通过真实 `cad_command` 执行 `PLATE`/`BOLTS`/`WELDS`/`DUCT`/`PIPE`/`MECHANICALEQUIPMENT` 与
  `SYSTEMBROWSER`/`CHECKSYSTEMS`，再用合成 DOM click 切换到 `钢` / `系统` 选项卡。
- 读回（两份日志一致）：`entityBefore=4` → `entityAfter=16`（PLATE 1 + BOLTS 6 + WELDS 1 + DUCT 2 +
  PIPE 1 + 设备 1 = 12 新增），全部 9 条命令 `ack={"accepted":true}`，无拒绝行；`clickedTab` 分别为
  `钢`/`系统`，`activeTab` 与 `done:true`；钢页可见“制作图元：板/螺栓/焊缝”，系统页可见“系统检查：
  系统浏览器/检查系统”。渲染来源：真实 Wayland 会话 + Vulkan adapter `Quadro P620`
  （`device_type=discrete_gpu`，`present_mode=Mailbox`）。
- 目视核对：`01-steel-tab.png` 钢选项卡制作图元面板显示 板、螺栓、焊缝 三个可用按钮，连接/修改器/
  参数化切割/工作平面仍为灰色不可用；`02-systems-tab.png` 系统选项卡系统检查面板显示 系统浏览器、
  检查系统 两个可用按钮。PNG 仅作布局/行为证据，**不做像素 diff、着色或性能结论**。

## 5. 未运行 / NOT VERIFIED

- `cargo test --workspace --locked -- --test-threads=1`、`cargo check --workspace --all-targets`：**NOT RUN**。
- wasm/Android/iOS/Windows/macOS 编译与运行时：**NOT RUN / NOT VERIFIED**。
- `check-tauri-capabilities`、`check-fixture-manifest`、`check-command-docs` 等其余门禁：**NOT RUN**。
- 真实 RVT/RFA 样本的导入差异：**NOT RUN**。`rvt` 仍为 0.31.0 且未修改；0.30/0.31 新增的导出内容
  （钢筋、MEP 空间、场地族/toposolid、电缆桥架、保温、梁系统/桁架、轴网线、HVAC 分区、门开启方向、
  旧版本保存图形、多层墙转角、共享网格去重）经现有 IFC/GLB 通道自动进入导入，但本轮未在真实样本上验证；
  `rvt::research::native_phases`/`native_family_types` 等新 research API 尚未接线，属于后续
  `PHASING`/`LOADFAMILY` 候选。
- 本轮未实现：系统浏览器停靠窗口（本轮为命令行报告）、工件层面的螺栓孔/锚栓/剪力钉、板任意轮廓、
  焊缝凸面与符号、钢连接/参数化切割、保护层、阶段等。

## 6. 本轮进度小结

- 累计三轮：28 条 BIM 官方工具落地（R1 14 + R2 9 + R3 5）；R3 新增钢板/螺栓/焊缝三类真实精确实体和
  系统浏览器/检查系统两条只读报告；pending 官方工具 39→34。
- 下一轮候选：系统浏览器真实面板（按专业/类别层级 + 点击选择，复用 `cad_bim_query`）、`COVER`
  保护层（需新持久化表）、`PHASING`（可考虑接 `rvt::research::native_phases`）、`WORKPLANESET`/
  `WORKPLANESHOW`、材质提取（`MATERIALTAKEOFF`）。
