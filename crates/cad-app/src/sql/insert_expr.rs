impl Parser<'_> {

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
}
