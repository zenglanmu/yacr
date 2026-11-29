#![allow(unused_imports, unused_macros)]
use super::*;

impl<F: Fn(&str) -> Option<u64>> ExpressionParser<'_, F> {
    fn peek(&self) -> Option<&ExpressionToken> {
        self.tokens.get(self.position)
    }

    fn advance(&mut self) -> Option<&ExpressionToken> {
        let token = self.tokens.get(self.position);
        if token.is_some() {
            self.position += 1;
        }
        token
    }

    pub(crate) fn parse_sum(&mut self) -> Result<Expr, ParamArgumentError> {
        let mut lhs = self.parse_product()?;
        while let Some(token) = self.peek() {
            let op = match token {
                ExpressionToken::Plus => BinaryOp::Add,
                ExpressionToken::Minus => BinaryOp::Sub,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_product()?;
            lhs = Expr::Op {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_product(&mut self) -> Result<Expr, ParamArgumentError> {
        let mut lhs = self.parse_unary()?;
        while let Some(token) = self.peek() {
            let op = match token {
                ExpressionToken::Star => BinaryOp::Mul,
                ExpressionToken::Slash => BinaryOp::Div,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_unary()?;
            lhs = Expr::Op {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Expr, ParamArgumentError> {
        match self.peek() {
            Some(ExpressionToken::Minus) => {
                self.advance();
                Ok(Expr::Neg(Box::new(self.parse_unary()?)))
            }
            Some(ExpressionToken::Plus) => {
                self.advance();
                self.parse_unary()
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<Expr, ParamArgumentError> {
        let base = self.parse_primary()?;
        if matches!(self.peek(), Some(ExpressionToken::Caret)) {
            self.advance();
            let exp = self.parse_unary()?;
            return Ok(Expr::Pow {
                base: Box::new(base),
                exp: Box::new(exp),
            });
        }
        Ok(base)
    }

    fn parse_primary(&mut self) -> Result<Expr, ParamArgumentError> {
        let Some(token) = self.advance().cloned() else {
            return Err(ParamArgumentError::invalid(
                "the expression ends where a value is expected",
            ));
        };
        match token {
            ExpressionToken::Number(value) => Ok(Expr::Num(value)),
            ExpressionToken::Name(name) => {
                if name.eq_ignore_ascii_case("pi") {
                    return Ok(Expr::Const(ParamConst::Pi));
                }
                match (self.resolve)(&name) {
                    Some(seq) => Ok(Expr::Ref(ParamSeq(seq))),
                    None => Err(ParamArgumentError::unknown_reference(format!(
                        "the expression names {name:?}, which is not a parameter of this document \
                         (functions such as sqrt/if are stored forms, not typed expressions)"
                    ))),
                }
            }
            ExpressionToken::Open => {
                let inner = self.parse_sum()?;
                match self.advance() {
                    Some(ExpressionToken::Close) => Ok(inner),
                    _ => Err(ParamArgumentError::invalid("a '(' is not closed by ')'")),
                }
            }
            other => Err(ParamArgumentError::invalid(format!(
                "unexpected token {other} where a value is expected"
            ))),
        }
    }
}
