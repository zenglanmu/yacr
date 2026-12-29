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
}
