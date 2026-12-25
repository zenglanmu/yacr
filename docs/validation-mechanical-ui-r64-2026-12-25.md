# 机械设计域 UI 复刻第 64 轮验收（2026-12-25）

本轮落地：实现官方 Context Toolbar 自定义项 `Show quick configurations` 真实偏好：
Toolbars 页 checkbox 控制 Selection Context Toolbar 的真实 Quick Configurations 控件显示；
隐藏时不发起 host 读取；Reset 也恢复该偏好；无新命令/IPC/storage。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `3f639d894` | `context-toolbar-store` 加 `showQuickConfigurations:boolean` 默认 true + `setShowQuickConfigurations`（保留 showOnSelection；reset 两项；不可变/订阅/无 storage IPC)；`SelectionQuickConfigurations` 订阅 store，false 时所有 hooks 保留、数据 effect 在 invoke 前返回、清空 state/menu、不渲染控件；默认 true 行为保持；`CommandManagerCustomizeDialog` Toolbars→Context Toolbar 新 checkbox `mechanical.context_toolbar.show_quick_configurations`（zh 显示快速配置/en Show quick configurations），checked/onChange 接 store；`toolbarsAtDefaults` = showOnSelection && showQuickConfigurations && QAT visible，Reset 调 resetContextToolbar 并恢复 quick；i18n 仅新增该 key；无新命令/IPC/storage |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r64-2026-12-25/` |

## 2. 本轮界面与行为变化

- Toolbars 页 checkbox 默认 true；取消后（afterUncheck=false），选中 body 时
  `.sw-breadcrumbs__quick-configurations` 不渲染（quickRoot=false）；无 host param 读取/
  错误/菜单；重置恢复 true 后控件重新显示并重新读取。
- 原 Context Toolbar show-on-selection / QAT / Commands / Lock / Reset 其它语义保持；
  仅新增该偏好及其 Reset 覆盖；无新命令/IPC/存储。

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 6094 passed / 0 failed（含 tsc 多 tsconfig；第 63 轮 6092，本轮 +2）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D34kqLmF.css 793.27 kB
  dist/assets/index-CisD89Uh.js 4,573.61 kB
python3 scripts/check-i18n.py       PASS: 10644 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6977 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，11.48s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r64-2026-12-25/`。

- Toolbars 页 `显示快速配置` checkbox found=true/initial=true；取消后 afterUncheck=false；
  选中 body 后 `.sw-breadcrumbs__quick-configurations` 不存在（quickRoot=false）。
- 截图 `quick-configurations-hidden-full.png`、日志 `capture-*`、探针 `probe-*`。

未能验证：真实 GPU/物理显示器、真实 OS 输入/焦点/IME/DPI、Windows/macOS/Android/Web
运行时；重新勾选显示/重新读取、Reset 恢复三项、首帧 hooks/effect 时序未在宿主点验
（仅有测试契约）；当前 fixture 无配置，按钮 disabled/无配置语义未变；取消隐藏后
`cad_param_list` 实际不发起读取仅源码契约/测试；跨平台未验证。

## 5. 与参考的剩余差距（下一轮候选）

1. Context Toolbar 已支持 show-on-selection + show quick configurations + Quick Configs 真实菜单；
   Quick Mates / Show flip alignment / Lock rotation after quick mates / Show in shortcut menu
   未实现。
2. Toolbars 页仍有 Quick Access Tools Show in Menu Bar/CommandManager 未实现；Lock 仅
   CommandManager float/dock；Reset 部分项。
3. Simplified Interface 真实 3DEXPERIENCE/Design Library 内容、Basic Assembly/Drawing Tools
   仍缺。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
