# Linux 客户端：Components / MAKEUNIQUE（2026-11-30）

概念域的 **Make unique**：选中一个模型空间块参照，克隆其块定义并把**该实例**改指向克隆。
命令名 `MAKEUNIQUE`（Work-only），一次事务/一步撤销，无 `.ymodel` 档位变化、无渲染器改动。
设计要点见 `docs/concept-sketchup.md` 组件面板条目与 `docs/compatibility.md` 的 MAKEUNIQUE 行。

## 1. 运行（Linux `native-below`）

```bash
cargo build --release -p app-linux --bin yacr \
  --features tauri/custom-protocol --locked

WAYLAND_DISPLAY=wayland-0 XDG_RUNTIME_DIR=/run/user/1000 \
bash scripts/linux-concept-evidence.sh \
  --sequence components \
  --out /tmp/opencode/linux-components-2026-11-30 \
  --at 15 --readback 60 --timeout 150
```

- 默认输入是**已提交**的 `fixtures/dwg/synthetic-four-lines.dwg`（`--sequence components` 时；
  其它序列仍默认 operators 本地 `fixtures/skp/house.skp`）。脚本用命令自己建块：
  选一条模型 `LINE` → `BLOCK MuSource` → `INSERT MuSource`，得到同一块定义的两个实例。
- 脚本从 `cad_outliner` 选一个 `kind === "insert"` 行，跑 `MAKEUNIQUE`，逐字记录以下读取：
  `cad_status.blocks`（前后名称列表）、`cad_outliner`（原定义的另一个实例、克隆实例）、
  `UNDO`/`REDO` 后的块表、以及 `INSERT "<新名>"` 后的新实例。
- 门禁要求：块数 +1、出现 `<源> unique` 名称、原定义仍在且另一个实例仍指向它、克隆实例在新定义、
  `UNDO` 恢复旧块数（原定义仍在、克隆消失、原定义上正好两个实例）、`INSERT "<新名>"` 增加一个参照。
  文档没有可选模型 `LINE` 时脚本以 `failed` 明确失败，不伪造块。

### 1b. 真机结果（PASS，2026-12-01）

目录：`/tmp/opencode/linux-components-20261201T005345`（Vulkan / `Quadro P620`）。
读回（`window.__yacr_cad_script`）：

```json
base = {"label": ".../fixtures/dwg/synthetic-four-lines.dwg", "count": 4, "domain": "cad2d"}
steps = [
  {"step":"BLOCK","before":4,"after":5,"error":null},
  {"step":"INSERT","before":5,"after":6,"error":null},
  {"step":"INSERT unique","before":7,"after":8,"error":null}
]
twoInstances = {"source":"MuSource","rows":[{"id":5,"label":"MuSource #5"},
                                            {"id":6,"label":"MuSource #6"}],"count":2}
makeUnique = {"selectedId":5,"blocksBefore":["MuSource"],
              "blocksAfter":["MuSource","MuSource unique"],"newName":"MuSource unique",
              "originalPresent":true,"originalStillHasOneInstance":true,
              "uniqueInstanceOnNewDefinition":true,"error":null}
undo = {"blocks":["MuSource"],"originalRestored":true,"cloneGone":true,
        "sourceInstances":2,"error":null}
redo = {"blocks":["MuSource","MuSource unique"],"error":null}
insertNewName = {"name":"MuSource unique","instances":[5,8],"error":null}
```

`linux-concept-evidence: PASS (synthetic-four-lines.dwg -> BLOCK/INSERT x2 -> MAKEUNIQUE ->
UNDO/REDO -> INSERT unique)`。含义：真实客户端用命令建出同一块定义的两个 INSERT，选中其中一个
执行 `MAKEUNIQUE` 后块表 +1 且新名为 `MuSource unique`，原定义仍保留另一个实例，克隆实例指向新
定义；`UNDO` 恢复旧块表（原定义上两个实例），`REDO` 恢复克隆；对派生名再次 `INSERT` 成功。

## 2. 本轮契约/编译验证（已运行）

见本轮汇报；证据 harness 本身 **NOT RUN**。

| 命令 | 结果 |
|---|---|
| `cargo test -p cad-app --lib make_unique --locked` | PASS（6 passed；先在 HEAD 干净 worktree，随后主工作树复跑同结果） |
| `cargo test -p cad-app --lib block --locked` | PASS（164 passed，1 ignored） |
| `cargo test -p cad-ui-core --lib command_vocabulary --locked` | PASS（23 passed） |
| `cargo check -p cad-app --lib --locked` | PASS（主工作树） |
| `(cd apps/desktop-ui && npx tsc --noEmit && node --test test/components.test.ts)` | PASS |
| `python3 scripts/check-i18n.py` | PASS |
| `node --check scripts/lib/linux-concept/components.js` | PASS |

## 3. 边界（NOT VERIFIED / NOT RUN）

- 证据序列已运行（见 1b）；合成 DOM pointer events 不是 OS 鼠标，`BLOCK`/`INSERT` 的基点/放置
  仍由脚本点击完成。
- 合成 DOM pointer events 不是 OS 鼠标；即使运行也不构成真实鼠标手势验收。
- 无像素/golden/性能结论；Windows/macOS/Android/Web **NOT RUN**。
- 不建模：组件缩略图、右键替换/重载、嵌套就地编辑、多选批量唯一、组件浏览器拖放/搜索。
