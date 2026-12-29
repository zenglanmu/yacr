# ADR 0121：BIM 家族元数据导入、真实 BIM 单元命令与家族状态投影

状态：已采纳（2026-12-16）。范围：`rvt` 升级到 0.29.0 后的家族文件导入、BIM 域的
真实构件命令与族库界面；不改动 `.ymodel` 格式档位（仍为 `FORMAT_MINOR = 61`），不增加
`BimDefinition` 行类型，不引入新的连接器依赖或 `[patch.crates-io]` 键。

## 背景

1. 上游 `rvt` 已发布 **0.29.0**，0.27.0 之后新增 `symbol_graphics`、视图帧/裁剪面/
   图纸参数与视口标题族等读取能力；`rvt` 自 0.27.0 起也能解析 `.rfa`/`.rft` 的 `PartAtom`
   家族类型表。但本仓 `cad-connector-rvt` 此前在分类为家族后一律返回
   `import.rvt.family_no_geometry`，没有消费这些元数据。
2. BIM 域 ribbon 的多数建筑/结构/MEP 行仍是 `pending` 占位。虽然这是诚实拒绝，但用户可
   用的真实构件类型太少，且项目浏览器把块定义当成家族，无法展示导入的家族/类型/参数。

## 决策

### D1：`rvt` 0.29.0，无补丁，家族文件按元数据导入

- workspace 精确钉住 `rvt = { version = "=0.29.0", features = ["unstable-research"] }`；
  `Cargo.lock` 同步（`serde_json` 因上游要求升到 1.0.157）。不修改上游源码，不保留
  `vendor/rvt`，不新增 patch。
- `cad-connector-rvt` 在 `decode_to_glb` 中启用 `ExportOptions::default()
  .with_family_extrusions(true)`；上游在保存网格可由家族自身拉伸复现时替换体几何。
  `site` 选项保持默认关闭（不引入隐私相关的默认数据读取）。
- 家族文件（`.rfa`/`.rft`，按字节流判定，不看扩展名）：
  - 解析 `PartAtom` 的家族名（`entry_title`/`title`）、类别、taxonomy、OmniClass、类型表与
    类型参数（名称/displayName/kind/typeOfParameter/units/值）。
  - 每个类型映射为既有的 `BimDefinition::Type` 行：id
    `type:rvt-family:<family>:<type>`（重名时确定性追加 `#<n>`），`class = "FamilyType"`，
    `category` 取第一个非空类别项；psets 为 `Family`、`Revit Type Parameters`、
    `Revit Type Parameter Metadata`。空类型名不发明，跳过并计数；预算超限沿用现有
    `BIM_*` 预算并计入 `budget_exceeded`。
  - 若上游 `run_export` 能产出几何（0.29 仅覆盖独立 2020 家族革命体等有限情形），走既有
    网格导入路径；导出失败或零几何时，以**真实的零实体文档**导入元数据：安装定义表，
    `Completeness::Partial`，诊断 `import.rvt.family_metadata` +
    `import.rvt.family_metadata_only`（以及可选的 `import.rvt.family_export_failed`），
    **不伪造任何几何**，`capabilities` 为空。`PartAtom` 不可读的家族仍按
    `import.rvt.family_no_geometry` 拒绝。
  - 家族路径的 release 状态统一记为 `experimental`，能力上限 `Unverified`，measure 恒
    `Unsupported`。

### D2：10 条原生 BIM 构件命令（精确实体 + 声明 psets）

新增 `CEILING`、`STAIR`、`RAMP`、`FOOTING`、`DUCT`、`CABLETRAY`、`PIPE`、`CONDUIT`、
`BIMAREA`、`BIMSPACE`。选择器保持单词，避免与既有测量选择器 `AREA` 和空间切换命令
`SPACE` 冲突（命令域准入中 `AREA`/`SPACE` 仍属共享基座）。

- 所有实体命令经注入的 `solid_modeler` 的 `ExtrudeProfile` 构造精确 B-Rep
  `AcDb3dSolid`，与 BIM 身份在同一事务/同一步撤销中提交；无 modeler 的载体按
  `unsupported-runtime: solid-modeler` 拒绝且不写任何东西。
- `CEILING` 复用 `FLOOR` 的板类路径（默认厚度 0.1，沿 -Z）；`STAIR` 用竖直平面内的
  阶梯闭合剖面沿水平法向拉伸（直跑、均匀踏步，`risers` 1..=1000）；`RAMP` 为楔形剖面；
  `FOOTING` 为以 `(x,y)` 为中心的矩形独立基础；`DUCT`/`CABLETRAY` 复用矩形截面直跑；
  `PIPE`/`CONDUIT` 使用单个整圆剖面沿基线拉伸；`BIMAREA`/`BIMSPACE` 复用 `ROOM` 的闭合
  直线边界路径（各自 category/pset/标记/自动命名前缀）。
- 每个命令声明 `Dimensions`/`Identity Data`（及 Stair/Ramp/Area/Space 数据）psets，
  `source.connector = "native"`、`evidence = declared`，记录实际使用的图面单位值，不冒称
  IFC/Revit 声明；与同高程原生 `level` 关联时附加 `Level` pset。
- 命名边界：直跑楼梯/坡道（无平台、转折、栏杆）、直管段（无管件/连接件/系统）、单环
  区域边界（直线）；未实现的能力保持具名拒绝或 pending，不静默成功。

### D3：`cad_status.bimFamilies` 与只读族库面板

- `CadStatus` 新增 additive 字段 `bimFamilies`（camelCase；始终存在，旧宿主省略时前端视为
  `[]`）。由 `BimDefinition::Type` 中带 `Family` pset 的 `Name` 的行按
  `(source.connector, family_name)` 分组投影：家族名/类别/来源 + 类型列表（id、名称、类别、
  class、实例数、参数计数、最多 128 条 `{group,name,value}` 参数展示值）。非家族 Type 定义
  不进入该列表，不发明家族。
- React：项目浏览器“族”分组在块定义后追加导入家族及类型子行；新托盘面板“族库”显示家族/
  类型/参数并可对某个类型按 `cad_bim_query`（`types: [id]`）分页查询实例后调用
  `cad_select_entities`。这是只读展示与选择，不修改类型表，不伪造选中状态。
- 属性面板的类型选择器仍不可编辑；有 `bim_type` 行时只读显示当前类型名，提示指向族库面板
  与未实现的类型切换。

## 证据边界

- 本轮 `cad-connector-rvt` 的家族解析只有**合成 CFB + PartAtom 夹具**证据；仓库没有真实
  `.rfa`/`.rft` 样本，真实家族 `PartAtom` 形态、家族几何导出与导出失败行为 **NOT VERIFIED**。
- 新命令的 `cad-app` 契约测试使用既有 fake extrude modeler 验证验证/剖面/参数/撤销/BIM
  身份；未在真实 `solidcore` 内核上端到端运行这些新命令的图形测试（内核 `ExtrudeProfile`
  的矩形/整圆路径由既有 `cad-kernel-solidcore` 测试覆盖）。运行时/GPU/像素/跨载体均
  **NOT VERIFIED**。
- 新前端/状态只是类型与 Node 契约测试证据；Linux/Windows/macOS/Android/Web 运行时
  **NOT VERIFIED**。
- `.ymodel` 格式不变，家族类型以现有 Type 定义持久化；无最小档位变化。

## 后续状态（2026-12-29）

`rvt` 已从 0.29.0 升级到 0.31.0（最新，crates.io 精确固定，无补丁，连接器源码未改）：
0.30/0.31 提升导出保真度与旧版本保存图形读取、网格去重；本轮决定的家族元数据导入、10 条原生
BIM 构件命令与族库界面不变。升级记录见 `docs/rvt-patches.md` §1c 与
`docs/validation-rvt-031-upgrade-2026-12-29.md`。
