# 机械设计域 UI 复刻第 18 轮验收（2026-12-25）

本轮落地：图形区选择上下文工具栏增加真实“删除”（ERASE）；特征上下文工具栏增加
“更多操作”下拉按钮，打开同一个共享 feature 菜单；`draw.kind.*` 全部 hint 的开发词
清理（324 key，zh 321/en 318 值），保留命令特有细节。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `e9a1ed196` | 选择上下文工具栏新增第 5 动作“删除”：复用 `draw.kind.erase`（删除/Erase）与 icon `erase`，command `ERASE`，仅 `shell.canCommand('ERASE')` 启用；走通用 `runCommand`，不本地清选/宣称删除成功，不改 properties action/其它按钮/指针移动 |
| `14a000a19` | 特征上下文工具栏新增“更多操作”（chevronDown）按钮，点击把 row + 按钮屏幕 anchor 通过 `onMore` 传给 MechanicalTree；树调用既有 `setMenu({row,x,y})` 打开同一个 `buildFeatureMenu` 5 项共享菜单，工具栏在菜单打开时隐藏、关闭恢复；不本地建菜单/第二条 dispatch；新增 `mechanical.context_toolbar.more` key |
| `a8f2c6e2a` | `draw.kind.*.hint` 开发口吻全量清理：324 key（zh 321 值、en 318 值），去掉具名拒绝/本构建/未实现/未建模/未接线/宿主/pending/ADR/stable reason 等，保留 CLIP/BOUNDARY/HATCH/PTYPE/PUBLISH 等真实限制；749 hint 键集、874 label、占位符不变 |
| `e3365cec7` | 修正 toolbar 测试正则误匹配 `ContextMenuItem` 类型导入（`ContextMenu` 守卫排除 Item；`buildFeatureMenu(` 仅匹配调用） |
| `316e58325` | 修正 `extended-wave6.test.ts` 批量发布 hint 断言到新用户文案；全量测试唯一失败由主控派发修复 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r18-2026-12-25/` |

## 2. 本轮界面与行为变化

- **选择工具栏**：单选实体时 5 个动作：外观 / 隐藏对象 / 对象缩放 / 属性 / 删除。删除
  走真实 `ERASE` 命令，enabled 由 `shell.canCommand('ERASE')`；不本地清除选择、不假设
  删除成功；属性仍走 chrome action；toolbar 与 breadcrumbs 共用 D 指针移动。
- **特征工具栏**：只读名称标签 + 5 个动作 + “更多操作”下拉。点击“更多操作”在按钮下方
  打开共享 ContextMenu（5 项既有 feature 菜单，带图标与真实 disabled）；菜单打开时
  工具栏隐藏，关闭后若该特征行仍选中则恢复；不复制菜单模型/不新建 dispatch。
- **文案**：`draw.kind.*.hint` 全部改为用户语言（保留具体命令能力/限制），例如“MODEL
  不存在”“不支持的选项”“当前版本无批量发布模型”等；label 与其它前缀不变。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5564 passed / 0 failed（含 tsc 多 tsconfig；第 17 轮 5558，本轮 +6）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-CoHMjONz.css 748.27 kB
  dist/assets/index-Dtp_dcFy.js 4,478.35 kB
python3 scripts/check-i18n.py       PASS: 10594 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6812 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.65s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r18-2026-12-25/`。

- **选择工具栏**（`mechanical-feature-history.ymodel`，选中 body）：
  `.sw-breadcrumbs__tool` 5 个：`外观 / 隐藏对象 / 对象缩放 / 属性 / 删除`，全部 enabled；
  删除 entry id `mechanical.selection_toolbar.delete`。
- **特征工具栏 + 更多菜单**（点击“拉伸”行后）：
  - 5 个动作仍为 `抑制 / 解除抑制(disabled) / 回滚 / 前滚 / 编辑特征`；
  - `[data-feature-toolbar-more]` title `更多操作`；点击后共享菜单 5 行
    `抑制/解除抑制/回滚/前滚/编辑特征`，全部带 `.context-menu__icon`；
  - `featureToolbarWhileMenu=false`（菜单打开时工具栏隐藏）。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r18-2026-12-25/selection-delete-feature-more-full.png`
    （选择工具栏 5 图标；特征工具栏 More 打开的共享 5 项菜单；右侧 Task Pane rail 与
    彩色树图标）
  - 日志/脚本 `capture-selection-delete-feature-more.log`、
    `probe-selection-delete-feature-more.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；删除 `ERASE` 实际执行/撤销未测（只验证按钮与准入）；
More 菜单项真实点击/关闭恢复/键盘焦点未测；324 hint 改动只做单测/静态。

## 5. 与参考的剩余差距（下一轮候选）

1. 官方 context toolbar 仍有 E1 下拉、快速配置/快速配合、Show on selection 等选项；
   本轮的 More 只是打开共享右键菜单，不是完整 Customize/Toolbars 对话框。
2. `ERASE` 删除按钮无二次确认/恢复提示（由 host/undo 负责）；未做官方 Delete 确认流。
3. `draw.kind.*.hint` 开发词已清零，但全仓仍有少量其它前缀/说明或注释内开发语言
   （非 UI）需后续审计；文案清理后部分英文原具体说明改为通用措辞的边界需产品确认。
4. 特征工具栏仍只针对 feature 行；component/mate/weldment/body 行无独立工具栏；
   More 按钮位置/菜单夹取在真实滚动/边缘下未测。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
