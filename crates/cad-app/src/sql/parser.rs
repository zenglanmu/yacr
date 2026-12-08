//! Recursive-descent parser for `yacr-sql/1`.
//!
//! The parser builds spans but never resolves a table/column name; that is the
//! binder's job (ADR 0117). Supported statements and expressions are listed in
//! ADR 0117. `JOIN`, `GROUP BY` and `HAVING` are real v1 syntax; subqueries,
//! CTEs and set operations are reserved and refused with `sql.unsupported`.

use cad_domain::CadResult;

use super::ast::*;
use super::lexer::{syntax, tokenize, ParameterToken, Token, TokenKind};
use super::SqlError;

pub fn parse(text: &str) -> CadResult<Statement> {
    let tokens = tokenize(text)?;
    let mut parser = Parser {
        text,
        tokens,
        index: 0,
    };
    let statement = parser.statement()?;
    parser.expect_end()?;
    Ok(statement)
}

struct Parser<'a> {
    text: &'a str,
    tokens: Vec<Token>,
    index: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&TokenKind> {
        self.tokens.get(self.index).map(|token| &token.kind)
    }

    fn span(&self) -> Span {
        self.tokens
            .get(self.index)
            .map(|token| token.span)
            .unwrap_or_else(|| Span::new(self.text.len(), self.text.len()))
    }

    fn bump(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.index).cloned();
        if token.is_some() {
            self.index += 1;
        }
        token
    }

    fn expect_end(&self) -> CadResult<()> {
        if self.peek().is_some() {
            return Err(syntax(
                self.text,
                self.span().start as usize,
                "unexpected trailing tokens",
            ));
        }
        Ok(())
    }

    fn keyword_is(&self, keyword: &str) -> bool {
        matches!(self.peek(), Some(TokenKind::Ident { name, quoted: false }) if name.eq_ignore_ascii_case(keyword))
    }

    fn eat_keyword(&mut self, keyword: &str) -> bool {
        if self.keyword_is(keyword) {
            self.index += 1;
            return true;
        }
        false
    }

    fn expect_keyword(&mut self, keyword: &str) -> CadResult<()> {
        if self.eat_keyword(keyword) {
            return Ok(());
        }
        Err(syntax(
            self.text,
            self.span().start as usize,
            &format!("expected {keyword}"),
        ))
    }

    fn symbol_is(&self, symbol: &str) -> bool {
        matches!(self.peek(), Some(TokenKind::Symbol(value)) if value == symbol)
    }

    fn eat_symbol(&mut self, symbol: &str) -> bool {
        if self.symbol_is(symbol) {
            self.index += 1;
            return true;
        }
        false
    }

    fn expect_symbol(&mut self, symbol: &str) -> CadResult<()> {
        if self.eat_symbol(symbol) {
            return Ok(());
        }
        Err(syntax(
            self.text,
            self.span().start as usize,
            &format!("expected '{symbol}'"),
        ))
    }

    fn ident(&mut self) -> CadResult<Ident> {
        let span = self.span();
        match self.bump() {
            Some(Token {
                kind: TokenKind::Ident { name, quoted },
                span,
            }) => Ok(Ident { name, quoted, span }),
            _ => Err(syntax(
                self.text,
                span.start as usize,
                "expected an identifier",
            )),
        }
    }

    fn is_clause_keyword(&self) -> bool {
        const KEYWORDS: &[&str] = &[
            "FROM",
            "WHERE",
            "JOIN",
            "INNER",
            "LEFT",
            "RIGHT",
            "FULL",
            "CROSS",
            "ON",
            "GROUP",
            "HAVING",
            "ORDER",
            "LIMIT",
            "OFFSET",
            "UNION",
            "EXCEPT",
            "INTERSECT",
            "AS",
            "ASC",
            "DESC",
            "NULLS",
            "WHEN",
            "THEN",
            "ELSE",
            "END",
        ];
        matches!(self.peek(), Some(TokenKind::Ident { name, quoted: false }) if KEYWORDS.iter().any(|keyword| name.eq_ignore_ascii_case(keyword)))
    }

    fn optional_alias(&mut self) -> CadResult<Option<Ident>> {
        if self.eat_keyword("AS") {
            return self.ident().map(Some);
        }
        if matches!(self.peek(), Some(TokenKind::Ident { .. })) && !self.is_clause_keyword() {
            return self.ident().map(Some);
        }
        Ok(None)
    }

    fn statement(&mut self) -> CadResult<Statement> {
        let start = self.span();
        for name in ["WITH", "CREATE", "DROP", "ALTER", "SAVEPOINT", "RELEASE"] {
            if self.keyword_is(name) {
                return Err(SqlError::Unsupported.refusal(format!("{name} is not implemented")));
            }
        }
        if self.keyword_is("SELECT") {
            let query = self.query()?;
            return Ok(Statement {
                span: start.join(query.span),
                kind: StatementKind::Query(query),
            });
        }
        if self.eat_keyword("UPDATE") {
            return self.update(start);
        }
        if self.eat_keyword("DELETE") {
            return self.delete(start);
        }
        if self.eat_keyword("INSERT") {
            return self.insert(start);
        }
        if self.eat_keyword("BEGIN") {
            let mode = if self.eat_keyword("DEFERRED") {
                TransactionMode::Deferred
            } else if self.eat_keyword("IMMEDIATE") {
                TransactionMode::Immediate
            } else if self.eat_keyword("EXCLUSIVE") {
                TransactionMode::Exclusive
            } else {
                TransactionMode::Deferred
            };
            self.eat_keyword("TRANSACTION");
            return Ok(Statement {
                span: start.join(self.span()),
                kind: StatementKind::Begin(mode),
            });
        }
        if self.eat_keyword("COMMIT") {
            self.eat_keyword("TRANSACTION");
            return Ok(Statement {
                span: start.join(self.span()),
                kind: StatementKind::Commit,
            });
        }
        if self.eat_keyword("ROLLBACK") {
            self.eat_keyword("TRANSACTION");
            return Ok(Statement {
                span: start.join(self.span()),
                kind: StatementKind::Rollback,
            });
        }
        if self.eat_keyword("DESCRIBE") || self.eat_keyword("DESC") {
            let table = self.ident()?;
            return Ok(Statement {
                span: start.join(table.span),
                kind: StatementKind::Describe(DescribeTarget {
                    span: start.join(table.span),
                    table,
                }),
            });
        }
        if self.eat_keyword("SHOW") {
            let text = self.text;
            let target = super::parser_show::show_target(text, self.ident()?, start)?;
            return Ok(Statement {
                span: target.span,
                kind: StatementKind::Show(target),
            });
        }
        if self.eat_keyword("EXPLAIN") {
            let query_plan = if self.eat_keyword("QUERY") {
                self.expect_keyword("PLAN")?;
                true
            } else {
                false
            };
            let statement = self.statement()?;
            let span = start.join(statement.span);
            return Ok(Statement {
                span,
                kind: StatementKind::Explain(Explain {
                    query_plan,
                    statement: Box::new(statement),
                    span,
                }),
            });
        }
        Err(syntax(
            self.text,
            start.start as usize,
            "expected a statement",
        ))
    }

    fn query(&mut self) -> CadResult<Query> {
        let start = self.span();
        self.expect_keyword("SELECT")?;
        let distinct = self.eat_keyword("DISTINCT");
        let mut projection = Vec::new();
        loop {
            projection.push(self.select_item()?);
            if !self.eat_symbol(",") {
                break;
            }
        }
        let from = if self.eat_keyword("FROM") {
            Some(self.table_ref()?)
        } else {
            None
        };
        let mut joins = Vec::new();
        while from.is_some() {
            let join_start = self.span();
            let kind = if self.eat_keyword("INNER") {
                self.expect_keyword("JOIN")?;
                JoinKind::Inner
            } else if self.eat_keyword("LEFT") {
                self.eat_keyword("OUTER");
                self.expect_keyword("JOIN")?;
                JoinKind::Left
            } else if self.eat_keyword("CROSS") {
                self.expect_keyword("JOIN")?;
                JoinKind::Cross
            } else if self.eat_keyword("JOIN") {
                JoinKind::Inner
            } else if self.keyword_is("RIGHT") || self.keyword_is("FULL") {
                return Err(
                    SqlError::Unsupported.refusal("RIGHT/FULL OUTER JOIN is not implemented")
                );
            } else {
                break;
            };
            let table = self.table_ref()?;
            let condition = if kind != JoinKind::Cross {
                self.expect_keyword("ON")?;
                Some(self.expr()?)
            } else {
                if self.eat_keyword("ON") {
                    return Err(SqlError::Syntax.refusal("CROSS JOIN does not take ON"));
                }
                None
            };
            joins.push(Join {
                kind,
                table: table.clone(),
                condition,
                span: join_start.join(table.span),
            });
        }
        let filter = if self.eat_keyword("WHERE") {
            Some(self.expr()?)
        } else {
            None
        };
        let mut group_by = Vec::new();
        if self.eat_keyword("GROUP") {
            self.expect_keyword("BY")?;
            loop {
                group_by.push(self.expr()?);
                if !self.eat_symbol(",") {
                    break;
                }
            }
        }
        let having = if self.eat_keyword("HAVING") {
            Some(self.expr()?)
        } else {
            None
        };
        let mut order_by = Vec::new();
        if self.eat_keyword("ORDER") {
            self.expect_keyword("BY")?;
            loop {
                let term_start = self.span();
                let expr = self.expr()?;
                let descending = if self.eat_keyword("DESC") {
                    true
                } else {
                    self.eat_keyword("ASC");
                    false
                };
                if self.eat_keyword("NULLS") {
                    return Err(
                        SqlError::Unsupported.refusal("NULLS FIRST/LAST is not implemented")
                    );
                }
                order_by.push(OrderTerm {
                    span: term_start.join(expr.span),
                    expr,
                    descending,
                });
                if !self.eat_symbol(",") {
                    break;
                }
            }
        }
        let mut limit = None;
        let mut offset = None;
        if self.eat_keyword("LIMIT") {
            limit = Some(self.expr()?);
            if self.eat_keyword("OFFSET") {
                offset = Some(self.expr()?);
            }
        }
        for name in ["UNION", "EXCEPT", "INTERSECT"] {
            if self.keyword_is(name) {
                return Err(SqlError::Unsupported.refusal(format!("{name} is not implemented")));
            }
        }
        Ok(Query {
            span: start.join(self.span()),
            distinct,
            projection,
            from,
            joins,
            filter,
            group_by,
            having,
            order_by,
            limit,
            offset,
        })
    }

    fn select_item(&mut self) -> CadResult<SelectItem> {
        let start = self.span();
        // `*` and `alias.*`
        if self.eat_symbol("*") {
            return Ok(SelectItem {
                kind: SelectItemKind::Wildcard(None),
                alias: None,
                span: start,
            });
        }
        if matches!(self.peek(), Some(TokenKind::Ident { .. })) {
            let saved = self.index;
            let qualifier = self.ident()?;
            if self.eat_symbol(".") && self.eat_symbol("*") {
                return Ok(SelectItem {
                    kind: SelectItemKind::Wildcard(Some(qualifier)),
                    alias: None,
                    span: start.join(self.span()),
                });
            }
            self.index = saved;
        }
        let expr = self.expr()?;
        let alias = self.optional_alias()?;
        Ok(SelectItem {
            span: start.join(alias.as_ref().map(|alias| alias.span).unwrap_or(expr.span)),
            kind: SelectItemKind::Expr(expr),
            alias,
        })
    }

    fn table_ref(&mut self) -> CadResult<TableRef> {
        let name = self.ident()?;
        let alias = self.optional_alias()?;
        Ok(TableRef {
            span: name
                .span
                .join(alias.as_ref().map(|alias| alias.span).unwrap_or(name.span)),
            name,
            alias,
        })
    }

    fn update(&mut self, start: Span) -> CadResult<Statement> {
        let table = self.ident()?;
        self.expect_keyword("SET")?;
        let mut assignments = Vec::new();
        loop {
            let assignment_start = self.span();
            let column = self.ident()?;
            self.expect_symbol("=")?;
            let value = self.expr()?;
            assignments.push(Assignment {
                span: assignment_start.join(value.span),
                column,
                value,
            });
            if !self.eat_symbol(",") {
                break;
            }
        }
        let filter = if self.eat_keyword("WHERE") {
            Some(self.expr()?)
        } else {
            None
        };
        Ok(Statement {
            span: start.join(self.span()),
            kind: StatementKind::Update(Update {
                span: start.join(self.span()),
                table,
                assignments,
                filter,
            }),
        })
    }

    fn delete(&mut self, start: Span) -> CadResult<Statement> {
        self.expect_keyword("FROM")?;
        let table = self.ident()?;
        let filter = if self.eat_keyword("WHERE") {
            Some(self.expr()?)
        } else {
            None
        };
        Ok(Statement {
            span: start.join(self.span()),
            kind: StatementKind::Delete(Delete {
                span: start.join(self.span()),
                table,
                filter,
            }),
        })
    }

    fn insert(&mut self, start: Span) -> CadResult<Statement> {
        self.expect_keyword("INTO")?;
        let table = self.ident()?;
        let mut columns = Vec::new();
        if self.eat_symbol("(") {
            loop {
                columns.push(self.ident()?);
                if !self.eat_symbol(",") {
                    break;
                }
            }
            self.expect_symbol(")")?;
        }
        let source = if self.eat_keyword("VALUES") {
            let mut rows = Vec::new();
            loop {
                self.expect_symbol("(")?;
                let mut values = Vec::new();
                loop {
                    values.push(self.expr()?);
                    if !self.eat_symbol(",") {
                        break;
                    }
                }
                self.expect_symbol(")")?;
                rows.push(values);
                if !self.eat_symbol(",") {
                    break;
                }
            }
            InsertSource::Values(rows)
        } else if self.eat_keyword("DEFAULT") {
            self.expect_keyword("VALUES")?;
            InsertSource::DefaultValues
        } else if self.keyword_is("SELECT") {
            return Err(SqlError::Unsupported.refusal("INSERT ... SELECT is not implemented"));
        } else {
            return Err(SqlError::Syntax.refusal("expected VALUES"));
        };
        if columns.is_empty() && !matches!(source, InsertSource::DefaultValues) {
            return Err(SqlError::Syntax.refusal("INSERT needs an explicit column list"));
        }
        if let InsertSource::Values(rows) = &source {
            for row in rows {
                if row.len() != columns.len() {
                    return Err(SqlError::Syntax.refusal("INSERT column and value counts differ"));
                }
            }
        }
        Ok(Statement {
            span: start.join(self.span()),
            kind: StatementKind::Insert(Insert {
                span: start.join(self.span()),
                table,
                columns,
                source,
            }),
        })
    }

    fn expr(&mut self) -> CadResult<Expr> {
        self.or_expr()
    }

    fn or_expr(&mut self) -> CadResult<Expr> {
        let mut left = self.and_expr()?;
        while self.eat_keyword("OR") {
            let right = self.and_expr()?;
            let span = left.span.join(right.span);
            left = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::Or,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn and_expr(&mut self) -> CadResult<Expr> {
        let mut left = self.not_expr()?;
        while self.eat_keyword("AND") {
            let right = self.not_expr()?;
            let span = left.span.join(right.span);
            left = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::And,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn not_expr(&mut self) -> CadResult<Expr> {
        if self.eat_keyword("NOT") {
            let start = self.span();
            let operand = self.not_expr()?;
            let span = start.join(operand.span);
            return Ok(Expr {
                kind: ExprKind::Unary {
                    op: UnaryOp::Not,
                    operand: Box::new(operand),
                },
                span,
            });
        }
        self.comparison()
    }

    fn comparison(&mut self) -> CadResult<Expr> {
        let left = self.additive()?;
        let start = self.span();
        let negated = self.eat_keyword("NOT");
        if self.eat_keyword("IS") {
            let negated = negated ^ self.eat_keyword("NOT");
            self.expect_keyword("NULL")?;
            let span = left.span.join(self.span());
            return Ok(Expr {
                kind: ExprKind::IsNull {
                    operand: Box::new(left),
                    negated,
                },
                span,
            });
        }
        if self.eat_keyword("IN") {
            self.expect_symbol("(")?;
            let mut values = Vec::new();
            if !self.eat_symbol(")") {
                loop {
                    values.push(self.expr()?);
                    if !self.eat_symbol(",") {
                        break;
                    }
                }
                self.expect_symbol(")")?;
            }
            let span = left.span.join(self.span());
            return Ok(Expr {
                kind: ExprKind::InList {
                    operand: Box::new(left),
                    values,
                    negated,
                },
                span,
            });
        }
        if self.eat_keyword("LIKE") {
            let pattern = self.additive()?;
            let span = left.span.join(pattern.span);
            return Ok(Expr {
                kind: ExprKind::Like {
                    operand: Box::new(left),
                    pattern: Box::new(pattern),
                    negated,
                },
                span,
            });
        }
        if self.eat_keyword("BETWEEN") {
            let low = self.additive()?;
            self.expect_keyword("AND")?;
            let high = self.additive()?;
            let span = left.span.join(high.span);
            return Ok(Expr {
                kind: ExprKind::Between {
                    operand: Box::new(left),
                    low: Box::new(low),
                    high: Box::new(high),
                    negated,
                },
                span,
            });
        }
        if negated {
            return Err(syntax(
                self.text,
                start.start as usize,
                "NOT must precede IN, LIKE, BETWEEN or a parenthesised expression",
            ));
        }
        let op = match self.peek() {
            Some(TokenKind::Symbol(symbol)) if symbol == "=" || symbol == "==" => {
                Some(BinaryOp::Equal)
            }
            Some(TokenKind::Symbol(symbol)) if symbol == "!=" || symbol == "<>" => {
                Some(BinaryOp::NotEqual)
            }
            Some(TokenKind::Symbol(symbol)) if symbol == "<" => Some(BinaryOp::Less),
            Some(TokenKind::Symbol(symbol)) if symbol == "<=" => Some(BinaryOp::LessOrEqual),
            Some(TokenKind::Symbol(symbol)) if symbol == ">" => Some(BinaryOp::Greater),
            Some(TokenKind::Symbol(symbol)) if symbol == ">=" => Some(BinaryOp::GreaterOrEqual),
            _ => None,
        };
        let Some(op) = op else {
            return Ok(left);
        };
        self.index += 1;
        let right = self.additive()?;
        let span = left.span.join(right.span);
        Ok(Expr {
            kind: ExprKind::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            },
            span,
        })
    }

    fn additive(&mut self) -> CadResult<Expr> {
        let mut left = self.multiplicative()?;
        loop {
            let op = if self.eat_symbol("+") {
                BinaryOp::Add
            } else if self.eat_symbol("-") {
                BinaryOp::Subtract
            } else {
                break;
            };
            let right = self.multiplicative()?;
            let span = left.span.join(right.span);
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn multiplicative(&mut self) -> CadResult<Expr> {
        let mut left = self.unary()?;
        loop {
            let op = if self.eat_symbol("*") {
                BinaryOp::Multiply
            } else if self.eat_symbol("/") {
                BinaryOp::Divide
            } else if self.eat_symbol("%") {
                BinaryOp::Modulo
            } else if self.eat_symbol("||") {
                BinaryOp::Concat
            } else {
                break;
            };
            let right = self.unary()?;
            let span = left.span.join(right.span);
            left = Expr {
                kind: ExprKind::Binary {
                    op,
                    left: Box::new(left),
                    right: Box::new(right),
                },
                span,
            };
        }
        Ok(left)
    }

    fn unary(&mut self) -> CadResult<Expr> {
        if self.eat_symbol("-") {
            let start = self.span();
            let operand = self.unary()?;
            let span = start.join(operand.span);
            return Ok(Expr {
                kind: ExprKind::Unary {
                    op: UnaryOp::Negate,
                    operand: Box::new(operand),
                },
                span,
            });
        }
        if self.eat_symbol("+") {
            let start = self.span();
            let operand = self.unary()?;
            let span = start.join(operand.span);
            return Ok(Expr {
                kind: ExprKind::Unary {
                    op: UnaryOp::Positive,
                    operand: Box::new(operand),
                },
                span,
            });
        }
        self.primary()
    }

    fn primary(&mut self) -> CadResult<Expr> {
        let span = self.span();
        match self.bump() {
            Some(Token {
                kind: TokenKind::Number { value, integer },
                span,
            }) => Ok(Expr {
                kind: ExprKind::Literal(
                    if integer && value >= i64::MIN as f64 && value <= i64::MAX as f64 {
                        Literal::Integer(value as i64)
                    } else {
                        Literal::Real(value)
                    },
                ),
                span,
            }),
            Some(Token {
                kind: TokenKind::String(value),
                span,
            }) => Ok(Expr {
                kind: ExprKind::Literal(Literal::Text(value)),
                span,
            }),
            Some(Token {
                kind: TokenKind::Parameter(parameter),
                span,
            }) => Ok(Expr {
                kind: ExprKind::Parameter(match parameter {
                    ParameterToken::Positional(index) => Parameter::Positional { index, span },
                    ParameterToken::Named(name) => Parameter::Named { name, span },
                }),
                span,
            }),
            Some(Token {
                kind: TokenKind::Symbol(symbol),
                span,
            }) if symbol == "(" => {
                let inner = self.expr()?;
                self.expect_symbol(")")?;
                Ok(Expr {
                    kind: inner.kind,
                    span: span.join(self.span()),
                })
            }
            Some(Token {
                kind: TokenKind::Ident { name, quoted },
                span: ident_span,
            }) if !quoted && name.eq_ignore_ascii_case("NULL") => Ok(Expr {
                kind: ExprKind::Literal(Literal::Null),
                span: ident_span,
            }),
            Some(Token {
                kind: TokenKind::Ident { name, quoted },
                span: ident_span,
            }) if !quoted && name.eq_ignore_ascii_case("TRUE") => Ok(Expr {
                kind: ExprKind::Literal(Literal::Boolean(true)),
                span: ident_span,
            }),
            Some(Token {
                kind: TokenKind::Ident { name, quoted },
                span: ident_span,
            }) if !quoted && name.eq_ignore_ascii_case("FALSE") => Ok(Expr {
                kind: ExprKind::Literal(Literal::Boolean(false)),
                span: ident_span,
            }),
            Some(Token {
                kind: TokenKind::Ident { name, quoted },
                span: ident_span,
            }) if !quoted && name.eq_ignore_ascii_case("CAST") && self.symbol_is("(") => {
                self.expect_symbol("(")?;
                let operand = self.expr()?;
                self.expect_keyword("AS")?;
                let ty = self.type_name()?;
                self.expect_symbol(")")?;
                let span = ident_span.join(self.span());
                Ok(Expr {
                    kind: ExprKind::Cast {
                        operand: Box::new(operand),
                        ty,
                    },
                    span,
                })
            }
            Some(Token {
                kind: TokenKind::Ident { name, quoted },
                span: ident_span,
            }) if !quoted && name.eq_ignore_ascii_case("CASE") => self.case_expr(ident_span),
            Some(Token {
                kind: TokenKind::Ident { name, quoted },
                span: _,
            }) if !quoted
                && (name.eq_ignore_ascii_case("SELECT") || name.eq_ignore_ascii_case("WITH")) =>
            {
                Err(SqlError::Unsupported.refusal("subqueries and CTEs are not implemented"))
            }
            Some(Token {
                kind: TokenKind::Ident { name, quoted },
                span: ident_span,
            }) => {
                let ident = Ident {
                    name: name.clone(),
                    quoted,
                    span: ident_span,
                };
                if self.eat_symbol("(") {
                    self.function_call(ident)
                } else if self.eat_symbol(".") {
                    let column = self.ident()?;
                    if column.name == "*" {
                        return Err(SqlError::Syntax.refusal("'*' is only valid in a select list"));
                    }
                    let span = ident_span.join(column.span);
                    Ok(Expr {
                        kind: ExprKind::Column(ColumnRef {
                            qualifier: Some(ident),
                            name: column,
                            span,
                        }),
                        span,
                    })
                } else {
                    Ok(Expr {
                        kind: ExprKind::Column(ColumnRef {
                            qualifier: None,
                            name: ident.clone(),
                            span: ident_span,
                        }),
                        span: ident_span,
                    })
                }
            }
            _ => Err(syntax(
                self.text,
                span.start as usize,
                "expected an expression",
            )),
        }
    }

    fn function_call(&mut self, name: Ident) -> CadResult<Expr> {
        let distinct = self.eat_keyword("DISTINCT");
        let mut args = Vec::new();
        if !self.eat_symbol(")") {
            loop {
                if self.eat_symbol("*") {
                    args.push(Expr {
                        kind: ExprKind::Wildcard,
                        span: self.span(),
                    });
                } else {
                    args.push(self.expr()?);
                }
                if !self.eat_symbol(",") {
                    break;
                }
            }
            self.expect_symbol(")")?;
        }
        let span = name.span.join(self.span());
        Ok(Expr {
            kind: ExprKind::Function {
                name,
                args,
                distinct,
            },
            span,
        })
    }

    fn case_expr(&mut self, start: Span) -> CadResult<Expr> {
        let operand = if self.keyword_is("WHEN") {
            None
        } else {
            Some(Box::new(self.expr()?))
        };
        let mut branches = Vec::new();
        while self.eat_keyword("WHEN") {
            let condition = self.expr()?;
            self.expect_keyword("THEN")?;
            let value = self.expr()?;
            branches.push((condition, value));
        }
        let otherwise = if self.eat_keyword("ELSE") {
            Some(Box::new(self.expr()?))
        } else {
            None
        };
        self.expect_keyword("END")?;
        let span = start.join(self.span());
        Ok(Expr {
            kind: ExprKind::Case {
                operand,
                branches,
                otherwise,
            },
            span,
        })
    }

    fn type_name(&mut self) -> CadResult<TypeName> {
        let span = self.span();
        let ident = self.ident()?;
        let name = ident.name.to_ascii_lowercase();
        match name.as_str() {
            "integer" | "int" => Ok(TypeName::Integer),
            "real" | "double" | "float" => Ok(TypeName::Real),
            "text" | "varchar" | "char" | "string" => Ok(TypeName::Text),
            "boolean" | "bool" => Ok(TypeName::Boolean),
            "geometry" => Ok(TypeName::Geometry),
            "json" => Ok(TypeName::Json),
            other => Err(syntax(
                self.text,
                span.start as usize,
                &format!("unknown type '{other}'"),
            )),
        }
    }
}
