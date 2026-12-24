# 机械设计域 UI 复刻第 4 轮验收（2026-12-25）

本轮完成四件事：机械域特征编辑进入真正的 PropertyManager（含共享 manager/feature-edit
store）；Selection Breadcrumbs 增加官方隐藏条件（PropertyManager 打开、注释/尺寸类选择）；
CommandManager 页签条按参考改成 23px 纯文字页签；ViewCube 画布面标签跟随当前语言。

**截图基础设施**：沿用操作者要求，只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：
CAD readback + WebKitGTK snapshot）采集，**没有使用系统截图工具**。运行在 headless Weston
1600×1000 + lavapipe（软件 Vulkan）下，应用内容区实际为 1600×931；交互由真实宿主页面里
的合成 DOM 事件/`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠；截图是软件渲染证据，
不是真实 GPU/物理显示器验收。其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `f10ed1cb3` | 机械域 CommandManager 页签条改为 23px；页签隐藏图标变为纯文字；活动页/未选页/分隔线/hover 保持；更新契约测试 |
| `e6dc2b365` | ViewCube 画布面标签支持可选 labels 覆盖；ViewCube 传入当前语言的 6 个短标签（`viewcube.short.*`）；默认调用仍用原英文面标签 |
| `28b6a1ce9` | PropertyManager 特征编辑：新增 `manager-store`/`feature-edit-store`、`MechanicalPropertyManager`、新 `mechanicalProperty` tray kind；DomainTray 使用 manager store；树双击/右键编辑改为 begin store 并切到 PropertyManager；无 edit 回退 EntityInfo |
| `d2bb9aa7c` | 面包屑在 PropertyManager 打开或选择注释/尺寸类对象时隐藏；订阅 manager store；保留单选择 gate、tree stale guard、点击选择与无树回退 |
| `8432f4175` | 修正 PropertyManager 测试对稳定提交目标 `target.order/target.value` 的断言 |
| `ec1f8296a` | 修正 `featureEditCommand('',...)` 测试假设（既有 `Number('')===0` 语义不改，改用真正无效输入 `'x'`） |

## 2. 本轮界面与行为变化

- **PropertyManager**：双击树中特征或右键“编辑特征”后，管理器自动切到 PropertyManager；
  面板显示真实特征标签、绿色确认/红色取消、真实特征序号与距离输入；确认经既有
  `featureEditCommand` + `cad_command`（`FEATUREEDIT`）提交，仅 accepted 后清理编辑；失败
  显示真实错误；取消只清本地。无编辑时复用 `EntityInfoBody`，原属性查看不变。
  新 store 是 chrome-local session 状态，无 storage/IPC；旧树“参数工具”手动/焊件条保留。
- **Breadcrumbs**：`mechanicalManager.active === 'mechanical.properties'` 时不渲染、不读树；
  选择 `AcDbDimension/AcDbText/AcDbMText/AcDbLeader/AcDbMultiLeader/AcDbTable/AcDbHatch`
  时不渲染；未知类型仍按原无树回退。`AcDbAttributeDefinition` 明确排除。
- **页签条**：仅机械域 below 页签条高 23px，页签只显示文字（图标 `display:none`），
  未选 `#d4d4d4`、活动页 `#f7f7f7` 与面板连通、分隔线、hover/focus 保留；未改共享
  `--ribbon-h`/`--ribbon-bar-h`/`--navrail-w`。
- **ViewCube**：中文界面画布显示 顶/底/前/后/左/右，英文界面显示 TOP/BOTTOM/FRONT/BACK/
  LEFT/RIGHT；无 labels 的默认绘制仍是原英文常量；方向按钮无障碍标签、Home、拖拽/点击、
  compass N/E/S/W 不变。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5266 passed / 0 failed（含 tsc 多 tsconfig；第 3 轮 5238，本轮 +28）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-cAOd72OW.css 730.86 kB
  dist/assets/index-BzTaur5r.js 4,474.80 kB
python3 scripts/check-i18n.py       PASS: 10578 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6736 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.52s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集方式：Weston headless 1600×1000 + lavapipe，运行
`scripts/capture-full.sh --no-build --dwg <fixture> --out <png> --at 16 --timeout 75`；
交互 run 同时设置 `YACR_PROBE_CAD_SCRIPT_FILE`/`AT=8`/`READBACK=6`。日志/脚本在
`docs/evidence/mechanical-ui-r4-2026-12-25/`。

- **PropertyManager 打开**（`mechanical-feature-history.ymodel`，双击树“拉伸”）：
  `featureRowFound=true, pmOpen=true, pmTitle="拉伸", pmOrder="0", pmValue="8"`；
  `activeManagerTitle="PropertyManager"`；`breadcrumbWhilePm=false`（打开 PM 时面包屑隐藏）；
  `statusText="编辑零件"`；`tabStripHeight=23`、`tabIconDisplay="none"`、首 tab 文本“特征”。
- **真实提交/重算**（`mechanical-feature-rebuild.ymodel`，通过同一 PM 把距离从 18 改为 20）：
  `beforeValue="18"` → `pmAfterConfirm=false`、`statusError=null`；切回 FeatureManager 后
  `treeTextAfterConfirm="拉伸 20.00"`，图形区实体随之变长。这是真实 `FEATUREEDIT` 成功回路。
- 另一次用 `mechanical-feature-history` 做 8→9 的编辑时出现既有下游几何拒绝
  `solid.kernel_failed: the subtract result is empty`（不是 PM 表单错误；命令被 accepted
  后下游失败）。本轮不把它算作 PM 失败或成功重建证据；值变更成功证据以上一条为准。
- **ViewCube**：在上述真实截图右上角可见中文面包标签“顶/前/右”；英文切换未在真实宿主
  重跑（由 i18n/纯函数测试覆盖）。
- **证据产物**：
  - `docs/evidence/mechanical-ui-r4-2026-12-25/propertymanager-edit-full.png`
    （PropertyManager 打开：标题“拉伸”、绿色勾/红叉、序号 0/距离 8；无面包屑；顶/前/右中文）
  - `docs/evidence/mechanical-ui-r4-2026-12-25/propertymanager-after-confirm-full.png`
    （确认后 FeatureManager 树显示“拉伸 20.00”，几何实体变长，状态无错误）
  - 日志/探针脚本 `capture-propertymanager-edit.log`、`capture-propertymanager-confirm.log`、
    `probe-propertymanager-edit.js`、`probe-propertymanager-confirm.js`

未能验证：真实 GPU/物理显示器（软件渲染）、真实 OS 双击/输入/鼠标/键盘焦点、真实 DPI/
缩放、像素 diff、Windows/macOS/Android/Web 运行时；注释/尺寸隐藏条件没有构造真实宿主
选择夹具，由纯谓词/组件测试覆盖；ViewCube 字体/lang 运行时切换由测试覆盖。

## 5. 与参考的剩余差距（下一轮候选）

1. PropertyManager 仅实现本内核支持的“特征序号/距离”字段与确认/取消；官方每类特征的
   完整分组、From/Direction/Thin Feature 等字段尚无后端，不伪造；尚无 Confirmation Corner。
2. `Show breadcrumbs on selection`、`Show breadcrumbs at mouse pointer`、D 键指针放置仍未接线；
   注释类型表是本仓库支持域，不代表官方全部对象类型。
3. 官方 CommandManager 页签自定义/浮动停靠、大按钮文本切换、Context-sensitive 页签集仍未实现。
4. 官方左侧水平 split bar 尚未对齐；当前仍是管理器右缘宽度拖拽。
5. ViewCube 仍是本仓库通用带 compass 环的立方体，非参考产品资源；无官方 ViewCube 截图
   可用于像素 diff。
6. 继续无真实 GPU、真实 OS 输入或跨平台运行时验收。
