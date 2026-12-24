# 机械设计域 UI 复刻第 15 轮验收（2026-12-25）

本轮落地：CommandManager 右键增加“恢复默认页签设置”并验证可实际恢复隐藏页签/页签顺序/
大按钮模式；FeatureManager 特征右键 5 行补真实图标；173 个通用拒绝 hint 改成简短用户
不可用文案；官方参考包扩到 31 张（补 FeatureManager/图形区 context toolbar）。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `089b1055c` | 特征右键菜单 5 行图标：suppress=eyeOff、unsuppress=eye、rollback=undo、rollforward=redo、edit=pencil；复用 ContextMenu 已支持的可选 icon；id/key/command/enabled/顺序不变 |
| `27cc2d4e1` | CommandManager 右键新增 reset section（第 4 段，button display 后）“恢复默认页签设置/Reset Tab Layout to Default”：enabled 当 hiddenIds/order/大按钮任一非默认，点击 `resetRibbonDisplayState()` 并关闭菜单；不改 active；新增 `ribbon-tab-reset.ts` + `ribbon.reset_commandmanager` key |
| `e60cc88b3` | 173 个通用拒绝 `draw.kind.*.hint`（zh 精确“具名拒绝：本构建无对应模型或 API（稳定原因串见覆盖清单）。”，含同 key 英文）改为 `此功能在当前版本中不可用。` / `This feature is not available in this version.`；保留 key/label/其它 hints；更新受影响测试 |
| `a84b7e5ff` | 修正 ribbon reset 与 CM 测试中 `onDismiss` 片段结束标记（`})`→`/>`），确保断言关闭菜单不 reset |
| `aade5fe84` | 官方参考扩到 31 张：新增 FeatureManager context toolbar、图形区 context toolbar；§11 记录官方右键/上下文工具栏/CommandManager 复核文字与未拿到项 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r15-2026-12-25/` |

## 2. 本轮界面与行为变化

- **CommandManager reset**：右键菜单第四段新增“恢复默认页签设置”；当文件只有默认状态时
  禁用，移动页签/隐藏页签/关闭大按钮后启用；点击后恢复 7 个默认页签顺序、清空隐藏、
  恢复大按钮带文字并关闭菜单；当前 active tab 保持；不写文档/storage/IPC。
- **特征右键菜单**：5 行现在都有图标（抑制/解除抑制/回滚/前滚/编辑特征）；disabled 行
  保留图标；图标/命令/顺序与既有功能一致。
- **通用拒绝 hint**：173 个未建模命令的提示从开发句改为简短“当前版本不可用”；
  label 仍是用户可读名称；其它 hint/标签未动。
- **参考**：官方 context toolbar 在图形区/FeatureManager 选中项出现、工具是快捷菜单项
  子集；官方原文有 Show on selection/quick configurations/quick mates 等五个选项；
  普通 2026 帮助没有 Part 特征完整右键菜单 PNG；CommandManager Reset/Enable/Tabs 无 PNG。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5516 passed / 0 failed（含 tsc 多 tsconfig；第 14 轮 5503，本轮 +13）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-BF9pa5AA.css 745.99 kB
  dist/assets/index-DZndEqzo.js 4,478.14 kB
python3 scripts/check-i18n.py       PASS: 10590 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6799 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.62s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r15-2026-12-25/`。

- **CommandManager reset**（`mechanical-feature-history.ymodel`）：
  - 起始 tabs 默认 7 项；依次向右移动“特征”、隐藏“草图”、关闭大按钮后：tabs 6 项
    `["特征","装配体","工程图","评估","视图","选项"]`，compact-buttons=true；
  - 再开右键菜单 12 项，含 `恢复默认页签设置`（enabled）；点击后 tabs 恢复
    `["特征","草图","装配体","工程图","评估","视图","选项"]`、compact=false、menu open=false。
- **特征右键菜单**：5 行全部 `icon:true`：
  `抑制/解除抑制/回滚/前滚/编辑特征`；解除抑制在 applied 行 aria-disabled=true。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r15-2026-12-25/feature-menu-icons-ribbon-reset-full.png`
    （页签已恢复默认、特征右键菜单带图标、Task Pane 停靠 rail、彩色树图标）
  - 日志/脚本 `capture-feature-menu-ribbon-reset.log`、`probe-feature-menu-ribbon-reset.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；特征菜单中的抑制/回滚/编辑命令真实点击未测（只
打开菜单并读取 icon/enabled）；reset 的真实点击已验证；173 个 hint 只做静态/单测；
参考图未用于像素对比。

## 5. 与参考的剩余差距（下一轮候选）

1. 官方 context toolbar（选择后在图形区/树旁出现的小工具栏，含 Show on selection/
   quick configurations/quick mates 等设置）仍未实现；当前只有右键菜单。
2. 普通 2026 帮助没有 Part 特征完整右键菜单 PNG；CommandManager Reset/Enable/Tabs/
   Customize 对话框也没有 PNG；我们只做了 reset/顺序/显示全部，未做 Enable/自定义对话框。
3. 173 个 hint 现为统一短句，丢失部分命令特有细节；`draw.kind.*.hint` 仍有大量具体
   开发口吻需分批治理；约 173 个英文 hint 原具体说明已统一替换。
4. 特征菜单图标只覆盖五行动作；其它上下文菜单（FeatureManager row、Task Pane 等）
   未全部统一图标；深色主题对比未校准。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
