# 机械设计域 UI 复刻第 25 轮验收（2026-12-25）

本轮落地：Heads-up 新增 Scene（场景）按钮，打开左侧 DisplayManager 场景页；
DisplayManager 当前页改为 session store（默认外观、重挂载保留）；Help Center 对
`draw.kind.*` 标签按真实 catalog 规则回退 `.hint` 候选，缺失 key 不显示原 key/不占位。

**截图基础设施**：只用项目自带 `scripts/capture-full.sh`（`cad_capture_full`：CAD readback +
WebKitGTK snapshot），**没有使用系统截图工具**。运行在 headless Weston 1600×1000 +
lavapipe（软件 Vulkan）下，内容区 1600×931；交互由真实宿主页面内合成 DOM 事件/
`YACR_PROBE_CAD_SCRIPT_FILE` 驱动，不是 OS 键鼠。截图为软件渲染证据，不是真实 GPU/
物理显示器验收；其它平台运行时 **NOT VERIFIED**。

## 1. 合入提交

| 提交 | 内容 |
|---|---|
| `3898f26fb` | Heads-up 场景入口：DisplayManager 当前页 session store（默认 appearance，`displayManagerTabSnapshot/subscribe/set/reset`），组件改用 `useSyncExternalStore`；新增 `SHELL_ACTIONS.sceneManager` + shell-value 分支依次 `setMechanicalManager('mechanical.display')` → `setTrayHidden(false)` → `setDisplayManagerTab('scenes')`；Heads-up group `scene`（appearance 后、viewSettings 前）第 13 项 `mechanical.headsup.scene`（复用 `concept.panel.scenes` / icon `image` / action `sceneManager`）；`ViewButton` 加可选 `action`；无新 CAD 命令/IPC/存储 |
| `dc1c14187` | Help Center hint 回退：`mechanicalHelpHintKey(item)` 优先真实 `item.hintKey`，否则 `labelKey` 以 `draw.kind.` 开头时给 `${labelKey}.hint` 候选；`mechanicalHelpHintText(t, entry)` 对 `t(key) === key` 返回 null；对话框只在实际有文本时渲染 hint；151 条/类别/search/首项策略不变，无新增 i18n key |
| `555191087` | 修正 DisplayManager 测试：store 扫描先 strip 注释（避免注释里的 document 词误报）；React import 正则允许 default import；真实代码引用检查未放宽 |
| 本轮验证 | 本文件与 `docs/evidence/mechanical-ui-r25-2026-12-25/` |

## 2. 本轮界面与行为变化

- **Heads-up Scene**：工具栏 13 项，含“场景”按钮（icon image）。点击后左管理器切到
  “显示管理器”并停留在场景页；左侧 tray 自动显示；DisplayManager 当前页由 session store
  维护（默认 appearance，切换/重挂载保持，幂等；无持久化）。场景页复用 ScenesBody，
  支持真实 `SCENE` 命令（机械域已允许）。
- **Help Center hints**：共 151 条；33 条首项自带 hintKey + 6 条 draw.kind 回退候选实际存在
  catalog = 39 条可见 hint；32 个缺失候选隐藏（不显示原 key、不占位）；其余无 hint 行不占位。
  例如搜索“构造线”显示 `构造线（XLINE）` 与真实提示
  “两点定义一段沿构造线的有限线段，裁剪到模型边界；不会产生无限长几何。”

## 3. 主控验证

```text
(cd apps/desktop-ui && npm test)
  PASS: 5681 passed / 0 failed（含 tsc 多 tsconfig；第 24 轮 5670，本轮 +11）
(cd apps/desktop-ui && npm run build)
  PASS: EXIT 0
  dist/assets/index-D2gdAtI_.css 763.62 kB
  dist/assets/index-AYbckBBx.js 4,500.68 kB
python3 scripts/check-i18n.py       PASS: 10610 keys，2 catalogs
python3 scripts/check-file-size.py  PASS: 6851 code files，limit 1000
python3 scripts/check-file-naming.py PASS
cargo build -p app-linux --bin yacr --features tauri/custom-protocol --locked
  PASS: EXIT 0（Finished dev profile，10.91s）
```

## 4. 项目自带截图基础设施 + 真实宿主探针

采集：Weston headless 1600×1000 + lavapipe，`scripts/capture-full.sh --no-build --dwg
<fixture> --out <png> --at 16 --timeout 75`；交互 run 附加 `YACR_PROBE_CAD_SCRIPT_FILE`。
日志/脚本在 `docs/evidence/mechanical-ui-r25-2026-12-25/`。

- **Heads-up Scene**（`mechanical-feature-history.ymodel`）：
  - 工具栏 13 项含 `场景`（enabled）；点击后 manager tabs 中 `显示管理器` active，display tabs
    `外观(active=false)` / `场景(active=true)`，`.concept-scenespanel` 存在。
- **Help Center fallback hint**：
  - F1 打开帮助中心，搜索“构造线”得到 1 行 `构造线（XLINE）`；hint 与 title 均为
    “两点定义一段沿构造线的有限线段，裁剪到模型边界；不会产生无限长几何。”
- **截图产物**：
  - `docs/evidence/mechanical-ui-r25-2026-12-25/headsup-scene-open-full.png`
    （Heads-up 场景打开后的显示管理器场景页）
  - `docs/evidence/mechanical-ui-r25-2026-12-25/help-hint-fallback-full.png`
    （帮助中心构造线回退提示）
  - 日志/脚本 `capture-*.log`、`probe-*.js`

未能验证：真实 GPU/物理显示器、真实 OS 鼠标/键盘/焦点/IME、DPI/缩放、像素 diff、
Windows/macOS/Android/Web 运行时；场景页真实执行保存/恢复/播放/重命名/删除未测；
Scene 按钮在 tray 隐藏/非 mechanical/切换文档时的实际状态未测；Help Center hint 截断/
长词换行/真实焦点未逐项测；6 个 fallback hint 仅用真实 catalog 静态/单元验证，其中
XLINE 在真实宿主验证。

## 5. 与参考的剩余差距（下一轮候选）

1. Heads-up Scene 只打开左侧场景管理器，不直接弹出背景/场景选择器；Scenes 面板真实命令
   往返仍有 `SCENE` 跨域开放与 plugin mirror 的长期契约。
2. Help Center hint 只覆盖 39/151 条（33 自带 + 6 fallback）；其它 catalog 有 hint 但不满足
   `draw.kind.*` 命名或 RibbonItem 未绑定的命令仍不显示；未做上下文帮助主题。
3. DisplayManager 场景页复用 concept ScenesBody；视觉/焦点/窄托盘/深色主题与真实场景
   读写未完整验收。
4. 仍无真实 GPU、真实 OS 输入、像素 diff 或其它平台运行时验收。
