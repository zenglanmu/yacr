# 机械域 UI 第 4 轮：ViewCube 画布面标签随 UI 语言（2026-12-25）

本轮修复机械/中文界面里 ViewCube 画布面标签固定为英文 `FRONT/RIGHT/TOP/...` 的问题：
画布六个面的短标签改为从当前 i18n catalog 读取；纯几何投影、点击选择、拖拽环绕、
方向按钮的无障碍全名、Home、ContextMenu、调色板与 compass 字母 `N/E/S/W` 均保持不变。

## 1. 改动

| 文件 | 内容 |
|---|---|
| `apps/desktop-ui/src/cad/viewcube-cube.ts` | `CubeDrawState` 增加可选 `labels?: Partial<Record<SphereDirectionId, string>>`；`drawCube` 每面用 `state.labels?.[face.id] ?? face.label` 同时驱动字号 fit 与 `fillText`；不传 labels 时保持默认 `CUBE_LABELS`；`projectCube` 仍返回默认英文标签 |
| `apps/desktop-ui/src/components/ViewCube.tsx` | `CubeStage` 从 `useI18n()` 取 `{ t, locale }`，以 `useMemo` 派生六个 `viewcube.short.*` 标签并作为 `labels` 传给 `drawCube`；绘制 `useLayoutEffect` 依赖包含 `locale` 与 `faceLabels`，语言切换会重绘且空闲时无循环；方向按钮仍使用 `viewcube.face.*` |
| `crates/cad-ui-core/i18n/zh-CN.json`、`en.json` | 新增 6 个短标签 key，两目录同名同占位符（无占位符） |
| `apps/desktop-ui/test/viewcube-canvas.test.ts` | 记录器补充 `measureText` 捕获；新增默认标签契约与本地化覆盖/逐面回退/几何与填充保留/字号 fit 使用选定标签的测试 |
| `apps/desktop-ui/test/viewcube.test.ts` | 新增组件源码契约（六个 short key、当前 i18n、memo、`labels` 传递、绘制依赖含语言/标签、无硬编码面文案）与双目录短标签一致性/无品牌开发词测试 |

未改 Rust、CommandManager、PropertyManager、Breadcrumbs、CSS；未新增命令、IPC 或存储。

## 2. 新增 i18n key

| key | zh-CN | en |
|---|---|---|
| `viewcube.short.front` | `前` | `FRONT` |
| `viewcube.short.back` | `后` | `BACK` |
| `viewcube.short.right` | `右` | `RIGHT` |
| `viewcube.short.left` | `左` | `LEFT` |
| `viewcube.short.top` | `顶` | `TOP` |
| `viewcube.short.bottom` | `底` | `BOTTOM` |

既有 `viewcube.face.*` 无障碍名称与 `viewcube.title` 等未改。

## 3. 验证状态

实现子智能体按本轮分工**未运行任何测试或构建命令**，也未使用系统截图工具：

- `cd apps/desktop-ui && npm test` — **NOT RUN**
- `python3 scripts/check-i18n.py` — **NOT RUN**（已人工核对两目录 JSON 可解析且键集一致）
- 运行时语言切换/截图/真实窗口渲染 — **NOT VERIFIED**

主控最小验证命令：

```bash
(cd apps/desktop-ui && node --test test/viewcube-canvas.test.ts test/viewcube.test.ts)
python3 scripts/check-i18n.py
python3 scripts/check-file-size.py
```

证据边界：新增断言是几何/结构契约测试（投影、绘制调用记录、源码文本与 catalog 键），
不是像素或真实窗口视觉验收。
