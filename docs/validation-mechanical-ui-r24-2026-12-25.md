# 机械设计域 UI 复刻第 24 轮验收（2026-12-25）

本轮落地：机械左侧管理器“外观”Tab 升级为 **DisplayManager（显示管理器）**，内部
外层复用真实 `MaterialsBody`（外观）与 `ScenesBody`（场景）；机械域允许真实 `SCENE`
命令（与 concept 重叠）并在 plugin 命令所有权镜像同步；Help Center 行显示真实
`hintKey` 提示。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `31fa9fde8` | DisplayManager：`mechanical.appearance`(materials) 改为 `mechanical.display`(kind `mechanicalDisplay`)；DomainTray manager 第四项改显示管理器；`MechanicalDisplayManager` 内部“外观/场景”tabs（tablist/tab/tabpanel），默认外观，外观 `<MaterialsBody />`、场景 `<ScenesBody />`；`SCENE` 加入 mechanical 命令域（concept 保留）；新 `mechanical.manager.display` 双语 key |
| `a2a96ce90` | registry `validTrayPanel` allowlist 加 `mechanicalDisplay`，并加注册验收/未知 kind 拒绝测试 |
| `367ccd082` | Help Center 行提示：`MechanicalHelpEntry` 增 `hintKey`（首项真实 RibbonItem.hintKey，无则 null）；对话框在标签下显示 `t(hintKey)` 的一行 hint（无 hint 不占位），CSS 两行截断；151 条/类别/搜索/Run/F1 不变 |
| `f859cf7be` | plugin ai-agent 命令所有权镜像加入 mechanical `SCENE`（子模块 commit `f903718`，已推送到 ai-agent 远端）；修复 mech SCENE 与 plugin mirror 的 drift |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r24-2026-12-25/` |

## 2. 本轮界面与行为变化

- **DisplayManager**：左侧管理器 tabs 为 FeatureManager / PropertyManager /
  ConfigurationManager / 显示管理器；进入显示管理器后可切换 外观 / 场景。
  外观渲染现有 MaterialsBody（保留其真实材质读取/编辑）；场景渲染现有 ScenesBody
  （真实 `cad_scenes` 读取/保存/恢复/播放，机械域现在允许 `SCENE`）；
  两页签有 role=tablist/tab/tabpanel、aria-selected/aria-controls/aria-labelledby。
- **Help Center**：151 条目录中带真实 hintKey 的行在标签下显示一行提示（两行截断，
  title 同文本）；没有 hint 的行不显示占位；Run/搜索/类别/F1/焦点行为保持。
- **命令域**：`SCENE` 在 mechanical 与 concept 都允许；插件 ai-agent 的 mirror 已同步，
  避免 model 工具侧与前端 domain 表漂移。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5670 passed / 0 failed（含 tsc 多 tsconfig；第 23 轮 5658，本轮 +12）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D2gdAtI_.css 763.62 kB
  dist/assets/index-DfGhoCdT.js 4,499.98 kB
python3 scripts/check-i18n.py       PASS: 10610 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6847 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.84s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r24-2026-12-25/`。

- **DisplayManager**（`mechanical-feature-history.ymodel`）：
  - manager tabs `FeatureManager/PropertyManager/ConfigurationManager/显示管理器`；
    点击后 `.sw-display-manager` 存在，内部 tabs `外观(active, aria-selected=true)`、
    `场景(active=false)`；默认 `MaterialsBody`；点击场景后 `.concept-scenespanel` 存在，
    文本“这个文档还没有场景 保存场景 播放动画 …”，tabs 状态切换正确。
- **Help Center hints**：
  - F1 打开帮助中心，搜索“网格”后 2 行：`视口网格（VPORTS）`、`网格`；
    `VPORTS` 行下真实 hint 为“在图纸上创建简单的 rows x columns 视口网格，一步撤销；
    命名/标准视口配置暂不支持。”；没有 hint 的行不渲染占位。
- **截图产物**：
  - `docs/evidence/mechanical-ui-r24-2026-12-25/displaymanager-scenes-full.png`
    （左侧显示管理器 外观/场景 tabs + 场景内容；机械工作区）
  - `docs/evidence/mechanical-ui-r24-2026-12-25/help-center-hints-full.png`
    （帮助中心搜索“网格”与真实 hint 行）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；SCENE 机械域真实执行（保存/恢复/删除/播放）未测；
ScenesBody 复用后的真实保存/恢复/播放/重命名/删除/菜单/DOM 焦点未逐项测；DisplayManager
在窄托盘/长场景列表/深色主题未测；Help Center hint 截断/长词换行/真实焦点未逐项测。

## 5. 与参考的剩余差距（下一轮候选）

1. DisplayManager 仅组合现有 外观 + 场景；官方还有 Display States/Decals/Lights/Cameras
   等无数据或无机械域命令的项，未伪造；SCENE 跨域开放需保持与 plugin mirror/文档一致。
2. Help Center 仅显示 RibbonItem 自带 hintKey 的行（当前 32 个去重 hint）；很多命令
   只有 catalog `draw.kind.*.hint` 但 RibbonItem.hintKey 未设置，未自动推导/伪造。
3. Task Pane 的 appearance 入口仍独立使用 MaterialsBody，与 DisplayManager 四/五 Tab
   的位置/记忆互不联动；manager 第四项名称变更需要长期保持测试同步。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
