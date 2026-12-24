# 机械设计域 UI 复刻第 16 轮验收（2026-12-25）

本轮落地：按官方 context toolbar 参考，在图形区 Selection Breadcrumbs 旁增加 4 动作
选择上下文工具栏；为 FeatureManager 选中 feature 行增加 5 动作浮动上下文工具栏；
清理 references/PDF/ml_style/block_attribute/UCS 共 68 个用户可见 key 的开发口吻。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `b1167a3a7` | 图形区选择上下文工具栏：新增 `SelectionContextToolbar`/`selection-context-toolbar.ts`，挂在 breadcrumbs 同一 nav（D 键移动时一起移动）；4 动作：外观 MATERIALS、隐藏 HIDEOBJECTS、对象缩放 ZOOM OBJECT、属性壳动作 properties；命令走 `shell.canCommand`/`runCommand`（属性按真实 palettesAvailable 禁用）；新增 `mechanical.selection_toolbar.label` |
| `bcf680865` | FeatureManager 特征浮动工具栏：`FeatureContextToolbar` + `feature-toolbar.ts` 复用 `buildFeatureMenu` 的 5 动作/图标/enabled，portal 到 body、fixed 定位在选中行旁，scroll/resize 重测；菜单打开/过滤/行不可见时隐藏；edit→PropertyManager、其它走共享 feature command dispatch；不抢焦点 |
| `a7be41302` | 文案清理 68 key：references 23、pdf_options 13、ml_style 11、block_attribute 11、ucs_manager 10；双目录同步去开发词，保留边界；更新 pdf-options 精确断言 |
| `8bca57fbb` | 移除 FeatureContextToolbar 注释中测试禁止的 `cad_command` token（纯注释修改） |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r16-2026-12-25/` |

## 2. 本轮界面与行为变化

- **图形区选择工具栏**：单选实体时 breadcrumbs 旁出现 4 个 26px 图标按钮（外观/隐藏对象/
  对象缩放/属性），均带 title/aria；外观/隐藏/缩放走真实 CAD 命令准入，属性走 chrome
  `properties` 动作且不发 CAD 命令；无本地“已执行”状态；点击不关闭 breadcrumbs；
  与 D 键指针放置共用根节点（一起移动）；active 条件与 breadcrumbs 相同。
- **特征浮动工具栏**：选中 feature 行时在行旁出现 5 个图标按钮（抑制/解除抑制/回滚/
  前滚/编辑特征），图标/启用规则/命令来自同一 `buildFeatureMenu`；disabled 不 dispatch；
  编辑特征进入既有 PropertyManager；无菜单打开时不显示；右键菜单打开/过滤/行离开视口
  时隐藏；toolbar 是 body portal、fixed，不改变树布局、不抢焦点。
- **文案**：references/PDF/标注样式/块属性/UCS 面板 68 key 改为用户语言，真实限制仍
  明确；无新键。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5541 passed / 0 failed（含 tsc 多 tsconfig；第 15 轮 5516，本轮 +25）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-CmIMLK5_.css 747.78 kB
  dist/assets/index-DlfN2rIC.js 4,480.71 kB
python3 scripts/check-i18n.py       PASS: 10591 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6807 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.67s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r16-2026-12-25/`。

- **选择工具栏**（`mechanical-feature-history.ymodel`，选中 body）：
  - `.sw-breadcrumbs__tool` 4 个：`外观 / 隐藏对象 / 对象缩放 / 属性`，全部 enabled；
    entry ids `mechanical.selection_toolbar.{appearance,hide,zoom,properties}`；
  - `.sw-breadcrumbs` rect `{x:298,y:217,w:426,h:32}`，工具栏 rect
    `{x:611,y:217,w:113,h:32}`（同一行右侧）。
- **FeatureManager 特征工具栏**（点击“拉伸”行后）：
  - 5 个按钮 `抑制/解除抑制/回滚/前滚/编辑特征`；applied 行解除抑制 disabled；
  - rect `{x:280,y:380,w:120,h:28}`；点击特征行后选择工具栏仍存在（body 仍被单选）。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r16-2026-12-25/selection-toolbar-feature-toolbar-full.png`
    （顶部 breadcrumbs + 4 图标选择工具栏；拉伸行旁 5 图标特征工具栏；树彩色图标与
    右侧 Task Pane 停靠 rail）
  - 日志/脚本 `capture-selection-feature-toolbar.log`、`probe-selection-feature-toolbar.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；两个工具栏按钮的真实命令执行（外观/隐藏/缩放/
属性/抑制/回滚/编辑）未点击，只验证渲染/启用/标题/位置；工具栏在滚动/resize/右键
菜单打开/过滤时的实际隐藏时序未真机测；深色主题/窄窗口未测。

## 5. 与参考的剩余差距（下一轮候选）

1. 参考 context toolbar 有下拉选择框（E1）、多行图标/快速配置/快速配合等；本轮只做
   breadcrumbs 旁/特征行旁紧凑图标行，未做下拉、快速配置/配合、Show on selection 设置。
2. FeatureManager 上下文工具栏只针对 feature 行；component/mate/weldment/body 行未有
   对应 context toolbar；图形区工具栏只覆盖 4 个动作，未覆盖完整快捷菜单子集。
3. 官方 context toolbar 的五个 Customize > Toolbars 选项未接入（无对应宿主设置）；
   `Shift+F10`/菜单键/焦点导航官方未要求单图形区键盘导航，我们未做键盘导航。
4. 文案累计清理约 183 个 key；`draw.kind.*.hint` 仍有具体开发口吻，另 `draw.*` 等前缀
   仍有大量历史债务。
5. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
