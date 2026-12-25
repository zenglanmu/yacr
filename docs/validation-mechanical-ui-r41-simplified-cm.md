# 机械设计域 UI 复刻第 41 轮：Simplified Interface CommandManager（2026-12-25）

本轮按参考 Simplified Interface 的 CommandManager 图，实现简化态 CommandManager 子集：
Basic Modeling Tools、Features、Sketch、Evaluate 四个页签，其中 Basic Modeling Tools 首个页签
包含六个大图标带文字按钮。（Sketch、Line、Corner Rectangle、Circle、Polygon、
Centerpoint Arc）。不新增 CAD 命令、动作、IPC、命令路由、存储 key 或 CSS；只复用真实命令和
现有 catalog label/icon。

**运行验证**：本实施 lane 按任务约束**没有运行任何测试/构建命令，也没有使用系统截图工具**；
以下验证状态全部为 **NOT RUN**，由主控在合入前执行并记录结果。

## 1. 实现范围

| 文件 | 改动 |
|---|---|
| `apps/desktop-ui/src/domains/mechanical/ribbon.ts` | 将原有七个 tab 对象提取为内部常量（id/label/panels 不变）；新增只读冻结的 `MECHANICAL_SIMPLIFIED_RIBBON_TABS`：`mechanical.basic_modeling_tools`（新 tab key + 一个面板）、复用的 `mechanical.features`、`mechanical.sketch`、`mechanical.evaluate` 三个真实 tab 对象。Basic 面板含 6 个 `large: true` 按钮：`SKETCH`/`draw.kind.sketch`/`spline`、`LINE`/`draw.kind.line`/`line`、`RECTANG`/`draw.kind.rectang`/`rectang`、`CIRCLE`/`draw.kind.circle`/`circle`、`POLYGON`/`draw.kind.polygon`/`polygon`、`ARC`/`draw.kind.arc`/`arc`。 |
| `apps/desktop-ui/src/domains/chrome.tsx` | 导入 simplified store 与 `MECHANICAL_SIMPLIFIED_RIBBON_TABS`；`useSyncExternalStore` 无条件订阅（非机械域使用 no-op subscribe/常量 selector，无额外监听器）；`useRenderedDomain`/`useDomainUi` 与订阅 hook 移到 `shell.viewerMode` 返回之前。机械域且 `simplified=true` 时把简化 tabs 传给同一个 `DomainRibbonBand`（仍 `tabsPosition='below'`）；off 或其它域继续使用 `layout.ribbon`（BIM 上下文 tab 逻辑不变）。给 band 传入基于模式的稳定 `key`：机械域 `simplified=true` 为 `mechanical-simplified-band`，其余情况（机械域 off + 其它域）为 `mechanical-band`；机械域切换模式时 band 重挂载，`activeId` 按首个 non-accent 回到 Basic Modeling Tools，切回 normal 同样按首个 non-accent 回到 Features。菜单/其它域/TaskPane/band 内部逻辑不改；chrome 不调用任何 simplified store writer。 |
| `crates/cad-ui-core/i18n/{zh-CN,en}.json` | 仅新增 `mechanical.tab.basic_modeling_tools`：zh“基本建模工具”/en“Basic Modeling Tools”；Basic 面板 titleKey 复用同一 key。其它按钮 label 复用既有 `draw.kind.*`。 |
| `apps/desktop-ui/test/mechanical-simplified-commandmanager.test.ts`（新） | 验证 4 tab 顺序/label key/冻结与首个 non-accent；Basic 单面板 6 个真实命令/large/icon/无 pending/action/variants；Features/Sketch/Evaluate 对象级复用；真实命令均在既有 catalog 且 mechanical 域准入；既有 label 名（见 §3）；Help Center 仍为 153 条且不含 simplified-only `SKETCH`；共享 hidden/order 语义（未知 id 忽略、Basic 追加、Basic 可隐藏）、开关 simplified 不改 display store 也不触发其订阅；chrome 源级选择、订阅与无 writer；Customize dialog/band 无 simplified 分支；无新命令/IPC/storage/CSS、无硬编码 CJK、行数 ≤1000。 |
| `apps/desktop-ui/test/mechanical-domain.test.ts` | 导入简化 tabs；catalog 键解析检查扩展到 normal + simplified tabs（增强，未放宽既有断言）。 |
| `apps/desktop-ui/test/mechanical-entrypoints.test.ts` | `usableItems()` 纳入简化 tabs（增强）；6 个命令均为已知真实命令且 mechanical 域准入。 |
| `apps/desktop-ui/test/mechanical-simplified-interface.test.ts` | 仅更新文件头注释，记录第 41 轮 CommandManager 子集由新测试覆盖。 |
| `docs/validation-mechanical-ui-r41-simplified-cm.md`（新） | 本文件。 |

未改 Rust/Corner、Task Pane、`DomainRibbonBand.tsx`、`CommandManagerCustomizeDialog.tsx`、
`ribbon-display-store.ts`、`simplified-interface-store.ts`、CSS、命令 catalog、gating、
command-domains 或任何 storage key。

## 2. 参考按钮名与现有 catalog label

参考图的 6 个大按钮为 Sketch、Line、Corner Rectangle、Circle、Polygon、Centerpoint Arc。
本构建不新造命令或 label 文案，复用真实命令的既有 catalog label：

- Sketch：复用 `draw.kind.sketch`，en 为 `Sketch (SKETCH)`、zh 为 `草图（SKETCH）`；命令 token
  为真实 `SKETCH`（既有 catalog 行，shared base，mechanical 域准入）。
- Corner Rectangle：复用 `draw.kind.rectang`，catalog 文案为 `Rectangle` / `矩形`；命令 token
  为真实 `RECTANG`（参考按钮名说明为 Corner Rectangle）。
- Centerpoint Arc：复用 `draw.kind.arc`，catalog 文案为 `Arc` / `圆弧`；命令 token 为真实
  `ARC`（参考按钮名说明为 Centerpoint Arc）。
- Line/Circle/Polygon：`draw.kind.line` / `draw.kind.circle` / `draw.kind.polygon`，命令
  `LINE`/`CIRCLE`/`POLYGON`。

6 个按钮均为 `large: true`，无 `action`、`pendingKey`、`standardView`、`viewPreset` 或
`variants`。Basic 面板 titleKey 与 tab 标题 key 相同，复用既有 panel helper。

## 3. 简化态 CommandManager 行为

1. **Tab 顺序与默认 active**：`MECHANICAL_SIMPLIFIED_RIBBON_TABS` 顺序为
   `mechanical.basic_modeling_tools`、`mechanical.features`、`mechanical.sketch`、
   `mechanical.evaluate`。首个 tab 无 `accent`，按 `DomainRibbonBand` 既有规则
   （`tabs.find(entry => !entry.accent) ?? tabs[0]`）首次挂载时打开 Basic Modeling Tools。
   机械域从 normal 切到 simplified（以及从 simplified 切回 normal）时，chrome 传入的稳定
   `key` 变化使 band 重挂载，因此 `activeId` 分别回到简化 tabs 与普通 tabs 的首个
   non-accent 页签：简化态为 Basic Modeling Tools，普通态为 Features。其它域使用稳定的
   `mechanical-band` key，不因机械 simplified 开关改变 key 或重挂载。
2. **真实复用**：Features/Sketch/Evaluate 与普通 CommandManager 是同一 tab 对象（id、labelKey、
   panels 均未复制）。关闭 simplified 后 `tabs` 回到 `layout.ribbon`，即原七个 tab，顺序不变。
3. **Chrome 选择**：仅 `domain === 'mechanical' && simplified` 时选择简化 tabs；其它域与
   off 状态使用原 `layout.ribbon`。hook 在 viewer/surface 分支前无条件执行，非机械域使用
   no-op subscribe 与常量 false selector，不订阅 simplified store。`simplified` 只作为渲染
   选择，不写文档、不发命令/IPC、不触碰 Task Pane 逻辑。
4. **Customize / hidden / order**：简化 tabs 直接交给同一个 `DomainRibbonBand`（仅机械域
   normal↔simplified 切换时通过 key 重挂载 band 以重置本地 active 选择，见下），因此右键
   Tabs 菜单、Customize 对话框、`ribbonDisplay` store（hidden/order/large/enable）完全复用既有
   路径，**不针对 simplified 做特殊重置**；`CommandManagerCustomizeDialog` 未新增分支，仍列出
   当前传入的 tabs。
   - 已有 order 里的原 tab id 仍按 `orderedRibbonTabs` 解析；不在简化集合里的 id（如
     `mechanical.assembly`、`mechanical.options`）被忽略；未列出的
     `mechanical.basic_modeling_tools` 按注册顺序追加。
   - 已有 hidden 集里的原 tab id 对同名简化 tab 继续生效（例如隐藏 Features 在简化态也隐藏
     Features）；不在简化集合里的 id 无效果；Basic 可用新 id 在同一 helper 中隐藏。
     last-visible/最后可见 tab 守卫沿用现有 helper，无新规则。
   - 切换 simplified 不修改、不重置 hidden/order/large/enable 状态（band 重挂载读取的仍是同一
     store 快照）；关闭后原七个 tab 读取同一 store 快照，order 中可能残留的 Basic id 被现有
     helper 忽略。
5. **Help Center**：继续只从普通 `MECHANICAL_RIBBON_TABS` 与 `MECHANICAL_MENU` 派生
   （153 条），不因简化 tabs 或 `SKETCH` 按钮增加条目；本轮未改 `mechanical-help.ts`。

说明：`DomainRibbonBand` 的 `activeId` 是 band 本地状态。上述稳定 `key`
（`mechanical-simplified-band` / `mechanical-band`）使机械域在 normal↔simplified 切换时重挂载
band，本地 `activeId`（以及 band 内其它未持久化的本地 UI 状态，如打开的 tab 菜单/对话框）
随重挂载重置；`activeId` 由 band 既有的首个 non-accent 规则重新选择，切换时回到 Basic
Modeling Tools 或 Features。`ribbonDisplay` store 的 hidden/order/large/enable 与
`simplified-interface-store` 不受重挂载影响。其它域 key 稳定，选择行为不变。

## 4. 测试改动

- 新增 `mechanical-simplified-commandmanager.test.ts`：覆盖 §1 列出的全部断言。
- `mechanical-domain.test.ts`：只把简化 tabs 加入既有 catalog 键解析范围。
- `mechanical-entrypoints.test.ts`：只把简化 tabs 加入 `usableItems()`，原有“至少 100 个真实
  命令/全部 known/admitted/action 与 standard view 合法”断言保留。
- `mechanical-simplified-interface.test.ts`：仅头注释。
- `mechanical-help-center.test.ts`、Help Center 条目计数：**未改**（普通 ribbon 未变，条目仍
  为 153；新测试额外断言 simplified-only `SKETCH` 不在 Help Center）。
- `ribbon-tab-order.test.ts`、`ribbon-display-store.test.ts`：未改。
- `domain-ribbon-placement.test.ts`：更新 band JSX 源断言为 `<DomainRibbonBand key={bandKey}
  tabs={tabs} tabsPosition={tabsPosition} />`，并断言 `bandKey` 只在 mechanical+simplified
  时为 `mechanical-simplified-band`、其余为稳定的 `mechanical-band`。
- `mechanical-simplified-commandmanager.test.ts`：新增 band key 断言，验证 normal↔simplified
  切换会重挂载 band、回到首个 non-accent；其它情况 key 稳定。

## 5. 主控最小验证命令（本轮未执行）

```bash
(cd apps/desktop-ui && node --test \
  test/mechanical-simplified-commandmanager.test.ts \
  test/mechanical-simplified-interface.test.ts \
  test/mechanical-taskpane-simplified.test.ts \
  test/mechanical-domain.test.ts \
  test/mechanical-entrypoints.test.ts \
  test/mechanical-help-center.test.ts \
  test/mechanical-commandmanager-customize.test.ts \
  test/mechanical-commandmanager-toggle.test.ts \
  test/ribbon-display-store.test.ts \
  test/ribbon-tab-order.test.ts \
  test/domain-ribbon-placement.test.ts \
  test/domain-ribbon-keys.test.ts \
  test/domain-ribbon-tab-visibility.test.ts \
  test/domains.test.ts \
  test/mechanical-topbar.test.ts)
(cd apps/desktop-ui && npm test)   # 含 tsc --noEmit 全量前端测试
(cd apps/desktop-ui && npm run build)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
python3 scripts/check-file-naming.py
```

## 6. 未验证点与剩余差距

- **NOT RUN**：上述全部前端测试、`tsc --noEmit`、构建、`check-i18n.py`、`check-file-size.py`、
  `check-file-naming.py`；未渲染 DOM/宿主，也未使用截图工具。chrome 选择、订阅、行数、无
  IPC/storage/CSS 等组件级行为只由纯函数与源码契约断言覆盖，需主控执行测试确认。
- 未验证真实界面中 Basic Modeling Tools 六个大按钮的视觉布局/像素、页签宽度和 309×105 参考
  图的一致性；未新增 CSS，沿用现有 mechanical CommandManager 样式。
- 未实现官方 Simplified 的 Basic Assembly Tools / Basic Drawing Tools 等按文档类型变化的
  其它页签；本构建只按任务范围提供 Basic Modeling Tools + Features/Sketch/Evaluate 四页签，
  未伪造缺失文档类型入口。
- 未运行渲染验证，故未观察真实 DOM 重挂载效果；`activeId` 回到首个 non-accent 仅由 band 既有
  规则、数据（首个 tab 无 accent）与 chrome key 源码契约共同证明。切换模式会重置 band 内
  未持久化的本地 UI 状态（如打开的 tab 菜单/对话框），display store 与 simplified store 保持。
- 未验证关闭/重新打开应用后 simplified 持久化与 CommandManager 简化选择的组合（store 已有
  第 39 轮 hydrate 测试；本轮未运行）。
- 真机平台（Windows/macOS/Android/Web）运行时、真实 GPU/像素、DPI 与无障碍朗读均 NOT VERIFIED。
