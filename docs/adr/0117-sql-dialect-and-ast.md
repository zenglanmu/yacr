# ADR 0117 — SQL 方言与语法树（yacr-sql v1）

- 状态：**已接受（2026-12-08）**；`JOIN`、`GROUP BY`/`HAVING`、参数绑定已落地；当前实现见 `crates/cad-app/src/sql/`
- 关联：ADR-0037/0041（`.ymodel` 与 `SAVE`）、ADR-0042 D11（请求型 host read）、[`crates/cad-db`](../crates/cad-db)、
  插件 API `DatabaseServices.database.sql`

## 背景

iModel 的 ECSQL 把“文档即数据库”暴露给用户和二次开发：`SELECT`/`INSERT`/`UPDATE`/`DELETE` 直接作用在内存文档上，
提交是数据库事务，不是写文件。本仓库需要同样的能力，但两件事必须先切开：

1. **语法**：一套稳定、可版本化的 SQL 子集，能解析成带位置的 AST；
2. **语义**：表/列目录、类型、可写性、参数绑定和事务，由 AST 之后的 binder/planner 决定。

当前原型（`ast.rs`/`parser.rs`/`engine.rs`）把表名、列名、类型和求值混在解析/执行里，语法树没有 span，
没有参数占位符，也没有“目录（catalog）”这一层。表集合一旦扩展（BIM、参数、约束、材质……），这种方式会变成
第二套 schema 事实。本 ADR 把方言和 AST 固定下来，后续实现按层落地。

## 决策

### 1. 方言身份与兼容边界

- 名称：**`yacr-sql`**，版本 **1**（`SQL_DIALECT = "yacr-sql/1"`）。
- 表面语法对齐 **SQLite 3 的子集**，但**不声称 SQLite 兼容**。方言版本是契约；新增语法必须升版本或在
  v1 内保持纯增量（旧语句行为不变）。
- v1 支持：

  ```sql
  SELECT [DISTINCT] <select-list> [FROM <table> [alias]
         [[INNER|LEFT [OUTER]|CROSS] JOIN <table> [alias] [ON <expr>]]...]
         [WHERE <expr>] [GROUP BY <expr>, ...] [HAVING <expr>]
         [ORDER BY <expr> [ASC|DESC], ...] [LIMIT <expr> [OFFSET <expr>]]
  INSERT INTO <table> [(<column>, ...)] VALUES (<expr>, ...), ...
  UPDATE <table> SET <column> = <expr>, ... [WHERE <expr>]
  DELETE FROM <table> [WHERE <expr>]
  BEGIN [DEFERRED|IMMEDIATE|EXCLUSIVE] | COMMIT | ROLLBACK
  DESCRIBE <table>
  SHOW [DATABASES | TABLES]
  EXPLAIN [QUERY PLAN] <statement>
  ```

- v1 **支持** `INNER JOIN`、`LEFT [OUTER] JOIN`、`CROSS JOIN`（嵌套循环，单层多表），
  `GROUP BY`/`HAVING` 和聚合 `count`/`sum`/`avg`/`min`/`max`（`COUNT(DISTINCT …)` 支持）。
- `DESCRIBE <table>` 与 `SHOW TABLES` 读同一个 `TableSchema` 目录；`SHOW DATABASES`
  只有当前打开的内存库一行（没有多库模式）。两者都只读，事务内外都可用。
- v1 **不**支持（解析器给出稳定拒绝，AST 预留节点）：子查询、集合运算、CTE、窗口函数、
  `RIGHT`/`FULL OUTER JOIN`、`SAVEPOINT`、触发器、DDL（`CREATE TABLE` 等）。
- 关键字大小写不敏感；字符串用单引号，`''` 转义；标识符裸写或双引号；`--`/`/* */` 注释。
- 语句以分号分隔；字符串/注释中的分号不分割。

### 2. 分层

```text
text
  └─ lexer      Token + Span（保留 trivia，供未来格式化/高亮）
       └─ parser  AST（纯语法，不查表）
            └─ binder  BoundStatement + Catalog（表/列/类型/可写性/函数）
                 └─ planner  LogicalPlan（scan/filter/project/sort/limit；mutation plan）
                      └─ executor  在 SqlSession 的 scratch 文档上执行
                           └─ host commit  一次 DrawingTransaction / 一步撤销
```

**硬规则**：parser 不访问 `cad-db`；binder 不执行；executor 不重新解析文本。这样 AST 可以被测试、
工具（格式化、补全、EXPLAIN）和将来的编辑器复用。

### 3. Span 与标识符

每个 token 和 AST 节点携带字节区间：

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span { pub start: u32, pub end: u32 }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ident {
    pub name: String,
    pub quoted: bool,
    pub span: Span,
}
```

- 诊断必须带 span（`sql.syntax` 当前已在文本里写 offset，AST 层要变成结构化字段）。
- 裸标识符大小写不敏感，binder 统一折叠为小写查目录；双引号标识符保留大小写并精确匹配。
- 表别名、列别名同样用 `Ident`，避免“字符串到名字”的二次解析。

### 4. AST 形状

AST 采用“所有节点带 span、表达式统一包装”的形状，语法扩展只增加 `ExprKind` 分支，不动遍历代码。

```rust
pub struct Ast {
    pub statements: Vec<Statement>,
    pub span: Span,
}

pub struct Statement { pub kind: StatementKind, pub span: Span }

pub enum StatementKind {
    Query(Query),
    Insert(Insert),
    Update(Update),
    Delete(Delete),
    Begin(TransactionMode),
    Commit,
    Rollback,
    Describe(DescribeTarget),
    Explain { query_plan: bool, statement: Box<Statement> },
}

pub struct Query {
    pub distinct: bool,
    pub projection: Vec<SelectItem>,
    pub from: Option<TableRef>,
    pub filter: Option<Expr>,
    pub order_by: Vec<OrderTerm>,
    pub limit: Option<Expr>,
    pub offset: Option<Expr>,
    pub span: Span,
}

pub struct SelectItem { pub kind: SelectItemKind, pub alias: Option<Ident>, pub span: Span }

pub enum SelectItemKind {
    Wildcard { qualifier: Option<Ident> }, // SELECT * / SELECT t.*
    Expr(Expr),
}

pub struct TableRef {
    pub name: Ident,
    pub alias: Option<Ident>,
    pub span: Span,
}

pub struct OrderTerm { pub expr: Expr, pub descending: bool, pub span: Span }

pub struct Insert {
    pub table: Ident,
    pub columns: Vec<Ident>,
    pub source: InsertSource,
    pub span: Span,
}

pub enum InsertSource {
    Values(Vec<Vec<Expr>>),        // v1 支持多行
    Select(Box<Query>),            // 预留，v1 parser 拒绝
    DefaultValues,                 // 预留，v1 parser 拒绝
}

pub struct Update {
    pub table: Ident,
    pub assignments: Vec<Assignment>,
    pub filter: Option<Expr>,
    pub span: Span,
}

pub struct Assignment { pub column: Ident, pub value: Expr, pub span: Span }

pub struct Delete { pub table: Ident, pub filter: Option<Expr>, pub span: Span }

pub enum TransactionMode { Deferred, Immediate, Exclusive }

pub struct DescribeTarget { pub table: Ident, pub span: Span }
```

表达式：

```rust
pub struct Expr { pub kind: ExprKind, pub span: Span }

pub enum ExprKind {
    Literal(Literal),
    Column(ColumnRef),
    Parameter(Parameter),
    Unary { op: UnaryOp, operand: Box<Expr> },
    Binary { op: BinaryOp, left: Box<Expr>, right: Box<Expr> },
    IsNull { operand: Box<Expr>, negated: bool },
    InList { operand: Box<Expr>, values: Vec<Expr>, negated: bool },
    Between { operand: Box<Expr>, low: Box<Expr>, high: Box<Expr>, negated: bool },
    Like { operand: Box<Expr>, pattern: Box<Expr>, negated: bool },
    Function { name: Ident, args: Vec<Expr>, distinct: bool },
    Cast { operand: Box<Expr>, ty: TypeName },
    Case { operand: Option<Box<Expr>>, branches: Vec<(Expr, Expr)>, otherwise: Option<Box<Expr>> },
    Wildcard { qualifier: Option<Ident> },
    Subquery(Box<Query>), // 预留：v1 parser 拒绝
}

pub struct ColumnRef { pub qualifier: Option<Ident>, pub name: Ident, pub span: Span }

pub enum Literal { Null, Integer(i64), Real(f64), Text(String), Boolean(bool), Blob(Vec<u8>) }

pub enum Parameter {
    Positional { index: u32, span: Span },       // ? 或 ?3
    Named { name: String, span: Span },          // :name / @name / $name
}

pub enum TypeName { Integer, Real, Text, Boolean, Geometry, Json }

pub enum UnaryOp { Not, Negate, Positive }
pub enum BinaryOp {
    Or, And,
    Equal, NotEqual, Less, LessOrEqual, Greater, GreaterOrEqual,
    Add, Subtract, Multiply, Divide, Modulo, Concat,
}
```

设计要点：

- `Expr` 包装而不是把 span 塞进每个变体：遍历、改写、报错都只有一处。
- `Parameter` 是 AST 一等节点。**插件和 UI 必须用绑定参数传值**，不允许把用户输入拼进 SQL 文本。
- `LIKE`/`BETWEEN`/`IN` 保留为独立节点，binder 可以给出专门诊断和索引提示。
- `Wildcard` 属于表达式节点，`SELECT *`、`SELECT t.*` 和 `COUNT(*)` 共用。
- `Subquery`/`Case`/`Function.distinct` 先在 AST 预留；v1 parser 对未支持分支给出 `sql.unsupported`，
  这样新增语法不需要改 AST 形状。

### 5. 目录（Catalog）与 schema

AST 不硬编码表。binder 读取一个**只读目录快照**：

```rust
pub trait Catalog {
    fn dialect(&self) -> Dialect;
    fn table(&self, name: &str) -> Option<&TableSchema>;
    fn function(&self, name: &str) -> Option<&FunctionSchema>;
}

pub struct TableSchema {
    pub name: String,
    pub columns: Vec<ColumnSchema>,
    pub primary_key: Option<usize>,
    pub writability: Writability,          // ReadOnly | Insert | Update | Delete
    pub span: Option<Span>,                // 目录自身来自 Rust 常量，通常 None
}

pub struct ColumnSchema {
    pub name: String,
    pub ty: SqlType,
    pub nullable: bool,
    pub writable: bool,
    pub generated: bool,                   // id/type/class/handle 等派生列
    pub default: Option<SqlValue>,
}

pub enum SqlType {
    Null, Integer, Real, Text, Boolean,
    Geometry(GeometryKind),                // line/circle/arc/point/text/... 的显式列
}
```

v1 目录（`entities` 是唯一可写表；其它应用域表先只读，写路径留给各自的 `LayerPatch`/BIM/参数/场景/配合等已验证写入）：

| 表 | 读 | 写 | 主键 | 说明 |
|---|---|---|---|---|
| `entities` | ✔ | `INSERT`/`UPDATE`/`DELETE` | `id` | 图形实体；`type`/`class`/`layer`/`space`/`draw_order`/显示属性/几何列 |
| `layers` | ✔ | 拒绝 | `id` | 图层行；写路径留给后续 `LayerPatch` |
| `blocks` | ✔ | 拒绝 | `id` | 块定义投影 |
| `layouts` | ✔ | 拒绝 | `id` | 图纸空间投影 |
| `sql_tables` / `sql_columns` | ✔ | 拒绝 | — | 目录自描述（表/列/类型/可写性/所属域），供插件发现 schema |
| `bim_elements` / `bim_definitions` / `bim_relations` | ✔ | 拒绝 | 见 schema | BIM 域投影 |
| `params` / `constraints` / `features` / `mates` / `drawing_bom` / `weldment_*` / `weld_profiles` / `weld_symbols` | ✔ | 拒绝 | 见 schema | 机械域投影（约束/配合/特征/BOM/焊件） |
| `materials` / `scenes` / `groups` / `named_views` / `guides` / `sections` | ✔ | 拒绝 | 见 schema | 概念域投影 |

`DESCRIBE <table>` 是目录的语法入口；`sql_tables`/`sql_columns` 是程序入口。两者由同一个 `TableSchema` 生成，
不允许第二份列表。

### 6. Binder 规则（语义，不是语法）

1. 表名按目录精确/折叠匹配；未知表 `sql.schema.unknown_table`。
2. 列解析顺序：`alias.column` → 表名.column → 唯一非限定列。歧义是 `sql.schema.ambiguous_column`，
   绝不取第一列。
3. `SELECT *` 按 schema 列序展开；隐藏/内部列不出现。
4. 可写性在 binder 一次判定：`ReadOnly` 表上的写、`writable=false` 列上的赋值、`generated` 列赋值
   都是 `sql.schema.read_only_*`，在任何执行前拒绝。
5. 类型：
   - 表达式有 `SqlType`；比较在数值/文本/布尔之间按显式规则，`NULL` 不匹配任何比较；
   - v1 采用 **SQLite 风格亲和（affinity）** 做比较，但**写入列采用严格转换**：`INTEGER`/`REAL`/`TEXT`
     有文档化转换，几何列只接受同类型值；无法转换是 `sql.type.*`，不做静默截断。
6. 参数：位置参数按出现顺序编号；命名参数按名字绑定。缺参数/多余参数都是错误，不发明默认值。
7. `LIMIT`/`OFFSET` 必须是可求值的非负整数；执行期上限见 §8。

### 7. Planner 与执行

```rust
pub enum LogicalPlan {
    Scan { table: TableId },
    Filter { input: Box<LogicalPlan>, predicate: BoundExpr },
    Project { input: Box<LogicalPlan>, items: Vec<BoundSelectItem> },
    Sort { input: Box<LogicalPlan>, terms: Vec<BoundOrderTerm> },
    Limit { input: Box<LogicalPlan>, limit: Option<u64>, offset: u64 },
}
```

- v1 实现单表 scan、嵌套循环 `INNER`/`LEFT`/`CROSS` JOIN、`GROUP BY`（线性分组）、
  `HAVING`、投影后 `DISTINCT`/`ORDER BY`/`LIMIT`；`RIGHT`/`FULL` 与子查询仍是稳定拒绝。
- 写语句先绑定成 `MutationPlan`（`InsertRows`/`UpdateRows`/`DeleteRows`），再由 `SqlSession` 在
  scratch 文档上执行。
- `EXPLAIN [QUERY PLAN]` 只读，返回 `plan` 文本/行，不执行写。

### 8. 事务、限额与错误

事务语义沿用当前实现并写进方言：

- 第一条写语句隐式开启事务（`BEGIN` 也可显式开启）；写只落在 per-document scratch 快照。
- 同一事务内的 `SELECT` 能看到未提交行。
- `COMMIT` 把 scratch 与 base 的差异作为 **一个** `DrawingTransaction` 重放：一 revision、一步撤销、
  一个 `ChangeSet`；**不写文件**。`SAVE` 仍是唯一归档写出入口。
- `ROLLBACK` 丢弃 scratch。文档被替换后旧事务是 `sql.tx.stale`。
- `BEGIN` 嵌套、`COMMIT`/`ROLLBACK` 无事务、`SAVEPOINT` 未实现都有独立 marker。

限额（执行前/执行中固定值，可后续配置）：

| 项 | 值 | 拒绝 |
|---|---|---|
| 单条脚本字节 | 64 KiB | `sql.limit.statement_size` |
| AST 节点 | 4096 | `sql.limit.ast_nodes` |
| 结果行 | 10 000 | `sql.limit.rows`（提示加 `LIMIT`） |
| 同时打开事务 | 1/doc | `sql.tx.active` |
| 事务持有时间 | 无硬超时；文档 revision 变化即 stale | `sql.tx.stale` |

错误统一为：

```rust
pub struct SqlError {
    pub code: SqlErrorCode,   // 稳定 marker，见下
    pub message: String,
    pub span: Option<Span>,
}
```

marker 采用层级命名：

```text
sql.syntax
sql.unsupported
sql.schema.unknown_table
sql.schema.unknown_column
sql.schema.ambiguous_column
sql.schema.read_only_table
sql.schema.read_only_column
sql.type.mismatch
sql.type.invalid_value
sql.parameter.missing
sql.parameter.unknown
sql.tx.active
sql.tx.none
sql.tx.stale
sql.limit.statement_size
sql.limit.ast_nodes
sql.limit.rows
sql.internal
```

现有 `sql.unknown_table` 等 marker 是原型；实现按上表迁移，UI/插件都按 `code` 分支。

### 9. 函数与扩展

- v1 标量函数（白名单）：`abs`, `length`, `lower`, `upper`, `trim`, `coalesce`, `round`, `substr`,
  `cad_distance`。聚合：`count`, `min`, `max`, `sum`, `avg`，配合 `GROUP BY`/`HAVING`；
  `COUNT(DISTINCT …)` 也支持。
- 函数注册进 `Catalog`，带签名与 `SqlType`。插件函数必须显式注册且受 capability gate；未注册名字是
  `sql.unsupported`，不按列/变量猜测。
- CAD 专用函数用 `cad_` 前缀，避免与 SQLite 内建函数冲突。

### 10. 与现有实现的关系

当前 `crates/cad-app/src/sql/` 保留为原型，按以下顺序收敛：

1. **AST 重构**：引入 `Span`、`Ident`、`Expr` 包装、`Query`/`SelectItem`/`TableRef`/`Parameter`；
   `ast.rs` 只描述语法。现有 `Statement`/`Expr` 的解析测试同步迁移。
2. **Lexer**：增加双引号标识符、参数、`||`、`%`、`%`/`OFFSET`；trivia 保留（可选）。
3. **Catalog + binder**：schema 事实已移入 `catalog.rs`，`SqlError` 已按 §8 结构化。
4. **Planner**：先抽出 `Scan/Filter/Project/Sort/Limit` 与 `MutationPlan`，执行器不再直接遍历 `Row`。
5. **扩展语法**：`DISTINCT`、`JOIN`、`GROUP BY`/`HAVING`、`LIMIT/OFFSET`、`DESCRIBE`、`SHOW`、`EXPLAIN`、多行 `VALUES`、参数绑定（已落地）。
6. **测试**：lexer/parser golden、span 断言、binder 名字/类型/可写性、执行语义、参数绑定、事务 stale、
   输出上限；对随机输入只要求“不 panic + 稳定错误”。

## 不在本 ADR 范围

- 真正的 DDL（建表/改 schema）、视图、触发器、外键、索引维护；
- 跨文档/多数据库查询、attach；
- `RIGHT`/`FULL OUTER JOIN`、子查询、CTE、窗口函数、集合运算（AST 预留，v1 稳定拒绝）；
- 查询优化器（只做规则化 logical plan，不做代价模型）；
- 公开稳定的 Rust AST API（先内部；插件通过 SQL 文本 + 参数使用）。

## 后果

- 语法、目录、类型、执行四层分离；新增表只改 `Catalog`，新增语法只改 parser/binder/plan。
- AST 带 span，错误能定位到字符；参数绑定让插件和 UI 不必拼接字符串。
- v1 的能力边界被明确写死；未支持语法是稳定拒绝，不是“看起来能跑但不完整”。
- 需要一次重构，当前原型测试要跟着迁移；在此之前，原型行为不作为契约。
