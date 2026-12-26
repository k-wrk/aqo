use crate::ast::*;
use crate::span::{Diagnostic, Span};
use crate::token::{Token, TokenKind};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn parse_program(mut self) -> Result<Program, Diagnostic> {
        let mut items = Vec::new();
        while !self.is_eof() {
            items.push(self.parse_item()?);
        }
        Ok(Program { items })
    }

    fn parse_item(&mut self) -> Result<Item, Diagnostic> {
        match self.peek_kind() {
            TokenKind::Import => self.parse_import(),
            TokenKind::Extern => Ok(Item::ExternFn(self.parse_extern_fn()?)),
            TokenKind::Struct => Ok(Item::Struct(self.parse_struct()?)),
            TokenKind::Union => Ok(Item::Union(self.parse_union()?)),
            TokenKind::Fn => Ok(Item::Fn(self.parse_fn()?)),
            TokenKind::Test => Ok(Item::Test(self.parse_test()?)),
            _ => Err(self.error_here("expected 'import', 'extern', 'fn', 'struct', 'union', or 'test' at top level")),
        }
    }

    fn parse_extern_fn(&mut self) -> Result<ExternFnDecl, Diagnostic> {
        let start = self.expect(TokenKind::Extern)?.span;
        self.expect(TokenKind::Fn)?;
        let (name, _) = self.expect_ident()?;
        self.expect(TokenKind::LParen)?;
        let mut params = Vec::new();
        while !self.check(&TokenKind::RParen) && !self.is_eof() {
            let (pname, pspan) = self.expect_ident()?;
            self.expect(TokenKind::Colon)?;
            let ty = self.parse_type()?;
            let span = pspan.merge(ty.span);
            params.push(Param { name: pname, ty, span });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        let rp_span = self.expect(TokenKind::RParen)?.span;
        let ret_ty = if self.eat(&TokenKind::Arrow) {
            self.parse_type()?
        } else {
            TypeExpr {
                kind: TypeExprKind::Named("unit".to_string()),
                span: rp_span,
            }
        };
        let end = self.expect(TokenKind::Semi)?.span;
        Ok(ExternFnDecl {
            name,
            params,
            ret_ty,
            span: start.merge(end),
        })
    }

    fn parse_test(&mut self) -> Result<TestDecl, Diagnostic> {
        let start = self.expect(TokenKind::Test)?.span;
        let tok = self.peek().clone();
        let name = match tok.kind {
            TokenKind::StrLit(s) => {
                self.advance();
                s
            }
            _ => return Err(self.error_here("expected string literal test name after 'test'")),
        };
        let body = self.parse_block()?;
        let span = start.merge(body.span);
        Ok(TestDecl { name, body, span })
    }

    fn parse_import(&mut self) -> Result<Item, Diagnostic> {
        let start = self.expect(TokenKind::Import)?.span;
        let mut path = String::new();
        if self.eat(&TokenKind::Dot) {
            self.expect(TokenKind::Slash)?;
            path.push_str("./");
        }
        let (first, _) = self.expect_ident()?;
        path.push_str(&first);
        while self.eat(&TokenKind::Slash) {
            let (seg, _) = self.expect_ident()?;
            path.push('/');
            path.push_str(&seg);
        }
        let end = self.expect(TokenKind::Semi)?.span;
        Ok(Item::Import(path, start.merge(end)))
    }

    fn parse_struct(&mut self) -> Result<StructDecl, Diagnostic> {
        let start = self.expect(TokenKind::Struct)?.span;
        let (name, _) = self.expect_ident()?;
        self.expect(TokenKind::LBrace)?;
        let mut fields = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.is_eof() {
            let (fname, fspan) = self.expect_ident()?;
            self.expect(TokenKind::Colon)?;
            let ty = self.parse_type()?;
            let span = fspan.merge(ty.span);
            fields.push(FieldDecl { name: fname, ty, span });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        let end = self.expect(TokenKind::RBrace)?.span;
        Ok(StructDecl {
            name,
            fields,
            span: start.merge(end),
        })
    }

    fn parse_union(&mut self) -> Result<UnionDecl, Diagnostic> {
        let start = self.expect(TokenKind::Union)?.span;
        let (name, _) = self.expect_ident()?;
        self.expect(TokenKind::LBrace)?;
        let mut variants = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.is_eof() {
            let (vname, vspan) = self.expect_ident()?;
            let (payload, end_span) = if self.eat(&TokenKind::LParen) {
                let ty = self.parse_type()?;
                let rp = self.expect(TokenKind::RParen)?.span;
                (VariantPayload::Tuple(ty), rp)
            } else if self.eat(&TokenKind::LBrace) {
                let mut fields = Vec::new();
                while !self.check(&TokenKind::RBrace) && !self.is_eof() {
                    let (fname, fspan) = self.expect_ident()?;
                    self.expect(TokenKind::Colon)?;
                    let ty = self.parse_type()?;
                    let span = fspan.merge(ty.span);
                    fields.push(FieldDecl { name: fname, ty, span });
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                let rb = self.expect(TokenKind::RBrace)?.span;
                (VariantPayload::Struct(fields), rb)
            } else {
                (VariantPayload::Unit, vspan)
            };
            variants.push(VariantDecl {
                name: vname,
                payload,
                span: vspan.merge(end_span),
            });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        let end = self.expect(TokenKind::RBrace)?.span;
        Ok(UnionDecl {
            name,
            variants,
            span: start.merge(end),
        })
    }

    fn parse_fn(&mut self) -> Result<FnDecl, Diagnostic> {
        let start = self.expect(TokenKind::Fn)?.span;
        let (name, _) = self.expect_ident()?;
        self.expect(TokenKind::LParen)?;
        let mut params = Vec::new();
        while !self.check(&TokenKind::RParen) && !self.is_eof() {
            let (pname, pspan) = self.expect_ident()?;
            self.expect(TokenKind::Colon)?;
            let ty = self.parse_type()?;
            let span = pspan.merge(ty.span);
            params.push(Param { name: pname, ty, span });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        let rp_span = self.expect(TokenKind::RParen)?.span;
        let ret_ty = if self.eat(&TokenKind::Arrow) {
            self.parse_type()?
        } else {
            TypeExpr {
                kind: TypeExprKind::Named("unit".to_string()),
                span: rp_span,
            }
        };
        let body = self.parse_block()?;
        let span = start.merge(body.span);
        Ok(FnDecl {
            name,
            params,
            ret_ty,
            body,
            span,
        })
    }

    fn parse_type(&mut self) -> Result<TypeExpr, Diagnostic> {
        let (name, start) = self.expect_ident()?;
        if self.eat(&TokenKind::LBracket) {
            let mut args = Vec::new();
            while !self.check(&TokenKind::RBracket) && !self.is_eof() {
                args.push(self.parse_type()?);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            let end = self.expect(TokenKind::RBracket)?.span;
            Ok(TypeExpr {
                kind: TypeExprKind::Generic(name, args),
                span: start.merge(end),
            })
        } else {
            Ok(TypeExpr {
                kind: TypeExprKind::Named(name),
                span: start,
            })
        }
    }

    fn parse_block(&mut self) -> Result<Block, Diagnostic> {
        let start = self.expect(TokenKind::LBrace)?.span;
        let mut stmts = Vec::new();
        let mut tail = None;
        while !self.check(&TokenKind::RBrace) && !self.is_eof() {
            match self.peek_kind() {
                TokenKind::Let => stmts.push(self.parse_let_stmt()?),
                TokenKind::If => stmts.push(self.parse_if_stmt()?),
                TokenKind::For => stmts.push(self.parse_for_stmt()?),
                TokenKind::While => stmts.push(self.parse_while_stmt()?),
                TokenKind::Return => stmts.push(self.parse_return_stmt()?),
                _ => {
                    // Check for simple assignment: ident = expr;
                    if let TokenKind::Ident(_) = self.peek_kind() {
                        if matches!(self.peek_next_kind(), Some(TokenKind::Eq)) {
                            let (name, nspan) = self.expect_ident()?;
                            self.expect(TokenKind::Eq)?;
                            let value = self.parse_expr()?;
                            let semi = self.expect(TokenKind::Semi)?.span;
                            stmts.push(Stmt {
                                kind: StmtKind::Assign { name, value },
                                span: nspan.merge(semi),
                            });
                            continue;
                        }
                    }
                    let expr = self.parse_expr()?;
                    if self.eat(&TokenKind::Semi) {
                        let span = expr.span;
                        stmts.push(Stmt {
                            kind: StmtKind::Expr(expr),
                            span,
                        });
                    } else if self.check(&TokenKind::RBrace) {
                        tail = Some(Box::new(expr));
                        break;
                    } else {
                        // Allow block-like expressions (e.g. match) without trailing semicolon
                        if matches!(expr.kind, ExprKind::Match { .. } | ExprKind::Block(_)) {
                            let span = expr.span;
                            stmts.push(Stmt {
                                kind: StmtKind::Expr(expr),
                                span,
                            });
                        } else {
                            return Err(self.error_here("expected ';' or '}' after expression"));
                        }
                    }
                }
            }
        }
        let end = self.expect(TokenKind::RBrace)?.span;
        Ok(Block {
            stmts,
            tail,
            span: start.merge(end),
        })
    }

    fn parse_let_stmt(&mut self) -> Result<Stmt, Diagnostic> {
        let start = self.expect(TokenKind::Let)?.span;
        let (name, _) = self.expect_ident()?;
        let ty = if self.eat(&TokenKind::Colon) {
            Some(self.parse_type()?)
        } else {
            None
        };
        self.expect(TokenKind::Eq)?;
        let value = self.parse_expr()?;
        let end = self.expect(TokenKind::Semi)?.span;
        Ok(Stmt {
            kind: StmtKind::Let { name, ty, value },
            span: start.merge(end),
        })
    }

    fn parse_if_stmt(&mut self) -> Result<Stmt, Diagnostic> {
        let start = self.expect(TokenKind::If)?.span;
        let cond = self.parse_expr_no_struct()?;
        let then_block = self.parse_block()?;
        let mut end = then_block.span;
        let else_block = if self.eat(&TokenKind::Else) {
            if self.check(&TokenKind::If) {
                let nested_if = self.parse_if_stmt()?;
                let nspan = nested_if.span;
                end = nspan;
                Some(Block {
                    stmts: vec![nested_if],
                    tail: None,
                    span: nspan,
                })
            } else {
                let blk = self.parse_block()?;
                end = blk.span;
                Some(blk)
            }
        } else {
            None
        };
        Ok(Stmt {
            kind: StmtKind::If {
                cond,
                then_block,
                else_block,
            },
            span: start.merge(end),
        })
    }

    fn parse_for_stmt(&mut self) -> Result<Stmt, Diagnostic> {
        let start = self.expect(TokenKind::For)?.span;
        let (var, _) = self.expect_ident()?;
        self.expect(TokenKind::In)?;
        let iter = self.parse_expr_no_struct()?;
        let body = self.parse_block()?;
        let end = body.span;
        Ok(Stmt {
            kind: StmtKind::For { var, iter, body },
            span: start.merge(end),
        })
    }

    fn parse_while_stmt(&mut self) -> Result<Stmt, Diagnostic> {
        let start = self.expect(TokenKind::While)?.span;
        let cond = self.parse_expr_no_struct()?;
        let body = self.parse_block()?;
        let end = body.span;
        Ok(Stmt {
            kind: StmtKind::While { cond, body },
            span: start.merge(end),
        })
    }

    fn parse_return_stmt(&mut self) -> Result<Stmt, Diagnostic> {
        let start = self.expect(TokenKind::Return)?.span;
        if self.eat(&TokenKind::Semi) {
            return Ok(Stmt {
                kind: StmtKind::Return(None),
                span: start,
            });
        }
        let expr = self.parse_expr()?;
        let end = self.expect(TokenKind::Semi)?.span;
        Ok(Stmt {
            kind: StmtKind::Return(Some(expr)),
            span: start.merge(end),
        })
    }

    // Expressions with precedence climbing + pipe desugaring

    fn parse_expr(&mut self) -> Result<Expr, Diagnostic> {
        self.parse_pipe(true)
    }

    fn parse_expr_no_struct(&mut self) -> Result<Expr, Diagnostic> {
        self.parse_pipe(false)
    }

    /// Desugars `x |> f(a, b)` into `f(x, a, b)` and `x |> f` into `f(x)`
    fn parse_pipe(&mut self, allow_struct: bool) -> Result<Expr, Diagnostic> {
        let mut lhs = self.parse_or(allow_struct)?;
        while self.eat(&TokenKind::PipeGt) {
            let rhs = self.parse_or(allow_struct)?;
            let span = lhs.span.merge(rhs.span);
            lhs = match rhs.kind {
                ExprKind::Call { callee, mut args } => {
                    args.insert(0, lhs);
                    Expr {
                        kind: ExprKind::Call { callee, args },
                        span,
                    }
                }
                ExprKind::Ident(callee) => Expr {
                    kind: ExprKind::Call {
                        callee,
                        args: vec![lhs],
                    },
                    span,
                },
                _ => {
                    return Err(Diagnostic::new(
                        "right-hand side of '|>' must be a function name or function call",
                        rhs.span,
                    ));
                }
            };
        }
        Ok(lhs)
    }

    fn parse_or(&mut self, allow_struct: bool) -> Result<Expr, Diagnostic> {
        let mut lhs = self.parse_and(allow_struct)?;
        while self.eat(&TokenKind::OrOr) {
            let rhs = self.parse_and(allow_struct)?;
            let span = lhs.span.merge(rhs.span);
            lhs = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::Or,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            };
        }
        Ok(lhs)
    }

    fn parse_and(&mut self, allow_struct: bool) -> Result<Expr, Diagnostic> {
        let mut lhs = self.parse_equality(allow_struct)?;
        while self.eat(&TokenKind::AndAnd) {
            let rhs = self.parse_equality(allow_struct)?;
            let span = lhs.span.merge(rhs.span);
            lhs = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::And,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            };
        }
        Ok(lhs)
    }

    fn parse_equality(&mut self, allow_struct: bool) -> Result<Expr, Diagnostic> {
        let mut lhs = self.parse_comparison(allow_struct)?;
        loop {
            let op = if self.eat(&TokenKind::EqEq) {
                BinaryOp::Eq
            } else if self.eat(&TokenKind::BangEq) {
                BinaryOp::Neq
            } else {
                break;
            };
            let rhs = self.parse_comparison(allow_struct)?;
            let span = lhs.span.merge(rhs.span);
            lhs = Expr {
                kind: ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            };
        }
        Ok(lhs)
    }

    fn parse_comparison(&mut self, allow_struct: bool) -> Result<Expr, Diagnostic> {
        let mut lhs = self.parse_additive(allow_struct)?;
        loop {
            let op = if self.eat(&TokenKind::Lt) {
                BinaryOp::Lt
            } else if self.eat(&TokenKind::LtEq) {
                BinaryOp::LtEq
            } else if self.eat(&TokenKind::Gt) {
                BinaryOp::Gt
            } else if self.eat(&TokenKind::GtEq) {
                BinaryOp::GtEq
            } else {
                break;
            };
            let rhs = self.parse_additive(allow_struct)?;
            let span = lhs.span.merge(rhs.span);
            lhs = Expr {
                kind: ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            };
        }
        Ok(lhs)
    }

    fn parse_additive(&mut self, allow_struct: bool) -> Result<Expr, Diagnostic> {
        let mut lhs = self.parse_multiplicative(allow_struct)?;
        loop {
            let op = if self.eat(&TokenKind::Plus) {
                BinaryOp::Add
            } else if self.eat(&TokenKind::Minus) {
                BinaryOp::Sub
            } else {
                break;
            };
            let rhs = self.parse_multiplicative(allow_struct)?;
            let span = lhs.span.merge(rhs.span);
            lhs = Expr {
                kind: ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            };
        }
        Ok(lhs)
    }

    fn parse_multiplicative(&mut self, allow_struct: bool) -> Result<Expr, Diagnostic> {
        let mut lhs = self.parse_unary(allow_struct)?;
        loop {
            let op = if self.eat(&TokenKind::Star) {
                BinaryOp::Mul
            } else if self.eat(&TokenKind::Slash) {
                BinaryOp::Div
            } else if self.eat(&TokenKind::Percent) {
                BinaryOp::Mod
            } else {
                break;
            };
            let rhs = self.parse_unary(allow_struct)?;
            let span = lhs.span.merge(rhs.span);
            lhs = Expr {
                kind: ExprKind::Binary {
                    op,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                },
                span,
            };
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self, allow_struct: bool) -> Result<Expr, Diagnostic> {
        if self.check(&TokenKind::Minus) {
            let start = self.advance().span;
            let expr = self.parse_unary(allow_struct)?;
            let span = start.merge(expr.span);
            return Ok(Expr {
                kind: ExprKind::Unary {
                    op: UnaryOp::Neg,
                    expr: Box::new(expr),
                },
                span,
            });
        }
        if self.check(&TokenKind::Bang) {
            let start = self.advance().span;
            let expr = self.parse_unary(allow_struct)?;
            let span = start.merge(expr.span);
            return Ok(Expr {
                kind: ExprKind::Unary {
                    op: UnaryOp::Not,
                    expr: Box::new(expr),
                },
                span,
            });
        }
        self.parse_postfix(allow_struct)
    }

    fn parse_postfix(&mut self, allow_struct: bool) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_primary(allow_struct)?;
        loop {
            if self.eat(&TokenKind::Dot) {
                let (field, fspan) = self.expect_ident()?;
                let span = expr.span.merge(fspan);
                expr = Expr {
                    kind: ExprKind::FieldAccess {
                        object: Box::new(expr),
                        field,
                    },
                    span,
                };
            } else if self.eat(&TokenKind::LBracket) {
                let index = self.parse_expr()?;
                let rb = self.expect(TokenKind::RBracket)?.span;
                let span = expr.span.merge(rb);
                expr = Expr {
                    kind: ExprKind::Index {
                        object: Box::new(expr),
                        index: Box::new(index),
                    },
                    span,
                };
            } else if self.eat(&TokenKind::Question) {
                let qspan = self.tokens[self.pos.saturating_sub(1)].span;
                let span = expr.span.merge(qspan);
                expr = Expr {
                    kind: ExprKind::Try(Box::new(expr)),
                    span,
                };
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn parse_primary(&mut self, allow_struct: bool) -> Result<Expr, Diagnostic> {
        let tok = self.peek().clone();
        match tok.kind {
            TokenKind::IntLit(v) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::IntLit(v),
                    span: tok.span,
                })
            }
            TokenKind::FloatLit(v) => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::FloatLit(v),
                    span: tok.span,
                })
            }
            TokenKind::True => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::BoolLit(true),
                    span: tok.span,
                })
            }
            TokenKind::False => {
                self.advance();
                Ok(Expr {
                    kind: ExprKind::BoolLit(false),
                    span: tok.span,
                })
            }
            TokenKind::StrLit(s) => {
                self.advance();
                if s.contains("${") {
                    self.desugar_interpolated_string(&s, tok.span)
                } else {
                    Ok(Expr {
                        kind: ExprKind::StrLit(s),
                        span: tok.span,
                    })
                }
            }
            TokenKind::LParen => {
                self.advance();
                let inner = self.parse_expr()?;
                self.expect(TokenKind::RParen)?;
                Ok(inner)
            }
            TokenKind::LBracket => {
                let start = self.advance().span;
                let mut elems = Vec::new();
                while !self.check(&TokenKind::RBracket) && !self.is_eof() {
                    elems.push(self.parse_expr()?);
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                let end = self.expect(TokenKind::RBracket)?.span;
                Ok(Expr {
                    kind: ExprKind::SliceLit(elems),
                    span: start.merge(end),
                })
            }
            TokenKind::LBrace => {
                let blk = self.parse_block()?;
                let span = blk.span;
                Ok(Expr {
                    kind: ExprKind::Block(blk),
                    span,
                })
            }
            TokenKind::Pipe => {
                let start = self.advance().span;
                let mut params = Vec::new();
                while !self.check(&TokenKind::Pipe) && !self.is_eof() {
                    let (pname, _) = self.expect_ident()?;
                    params.push(pname);
                    if !self.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                self.expect(TokenKind::Pipe)?;
                let body = self.parse_expr()?;
                let span = start.merge(body.span);
                Ok(Expr {
                    kind: ExprKind::Lambda {
                        params,
                        body: Box::new(body),
                    },
                    span,
                })
            }
            TokenKind::Match => self.parse_match_expr(),
            TokenKind::Ident(name) => {
                self.advance();
                // Module::fn(...) (lowercase module) vs Union::Variant (PascalCase)
                if self.eat(&TokenKind::ColonColon) {
                    let (member, mspan) = self.expect_ident()?;
                    let is_module = name.chars().next().is_some_and(|c| c.is_ascii_lowercase());
                    if is_module {
                        let qualified = format!("{}::{}", name, member);
                        if self.eat(&TokenKind::LParen) {
                            let mut args = Vec::new();
                            while !self.check(&TokenKind::RParen) && !self.is_eof() {
                                args.push(self.parse_expr()?);
                                if !self.eat(&TokenKind::Comma) {
                                    break;
                                }
                            }
                            let end = self.expect(TokenKind::RParen)?.span;
                            return Ok(Expr {
                                kind: ExprKind::Call { callee: qualified, args },
                                span: tok.span.merge(end),
                            });
                        }
                        // Bare module::fn (e.g. on RHS of `|>`: `s |> str::trim`)
                        return Ok(Expr {
                            kind: ExprKind::Ident(qualified),
                            span: tok.span.merge(mspan),
                        });
                    }
                    return self.parse_variant_payload(Some(name), member, tok.span.merge(mspan), allow_struct);
                }
                // Builtin prelude constructors: Some(x), None, Ok(x), Err(x)
                if name == "None" {
                    return Ok(Expr {
                        kind: ExprKind::VariantLit {
                            union_name: None,
                            variant: "None".to_string(),
                            payload: VariantInit::Unit,
                        },
                        span: tok.span,
                    });
                }
                if matches!(name.as_str(), "Some" | "Ok" | "Err") && self.check(&TokenKind::LParen) {
                    return self.parse_variant_payload(None, name, tok.span, allow_struct);
                }
                // Function call: ident(args...)
                if self.eat(&TokenKind::LParen) {
                    let mut args = Vec::new();
                    while !self.check(&TokenKind::RParen) && !self.is_eof() {
                        args.push(self.parse_expr()?);
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    let end = self.expect(TokenKind::RParen)?.span;
                    return Ok(Expr {
                        kind: ExprKind::Call { callee: name, args },
                        span: tok.span.merge(end),
                    });
                }
                // Struct literal: Name { field: expr, ..base }
                if allow_struct && self.check(&TokenKind::LBrace) {
                    self.advance();
                    let mut fields = Vec::new();
                    let mut base = None;
                    while !self.check(&TokenKind::RBrace) && !self.is_eof() {
                        if self.eat(&TokenKind::DotDot) {
                            base = Some(Box::new(self.parse_expr()?));
                            self.eat(&TokenKind::Comma);
                            break;
                        }
                        let (fname, _) = self.expect_ident()?;
                        self.expect(TokenKind::Colon)?;
                        let fval = self.parse_expr()?;
                        fields.push((fname, fval));
                        if !self.eat(&TokenKind::Comma) {
                            break;
                        }
                    }
                    let end = self.expect(TokenKind::RBrace)?.span;
                    return Ok(Expr {
                        kind: ExprKind::StructLit { name, fields, base },
                        span: tok.span.merge(end),
                    });
                }
                Ok(Expr {
                    kind: ExprKind::Ident(name),
                    span: tok.span,
                })
            }
            _ => Err(self.error_here("expected expression")),
        }
    }

    fn parse_variant_payload(
        &mut self,
        union_name: Option<String>,
        variant: String,
        start: Span,
        allow_struct: bool,
    ) -> Result<Expr, Diagnostic> {
        if self.eat(&TokenKind::LParen) {
            let val = self.parse_expr()?;
            let end = self.expect(TokenKind::RParen)?.span;
            Ok(Expr {
                kind: ExprKind::VariantLit {
                    union_name,
                    variant,
                    payload: VariantInit::Tuple(Box::new(val)),
                },
                span: start.merge(end),
            })
        } else if allow_struct && self.eat(&TokenKind::LBrace) {
            let mut fields = Vec::new();
            while !self.check(&TokenKind::RBrace) && !self.is_eof() {
                let (fname, _) = self.expect_ident()?;
                self.expect(TokenKind::Colon)?;
                let fval = self.parse_expr()?;
                fields.push((fname, fval));
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            let end = self.expect(TokenKind::RBrace)?.span;
            Ok(Expr {
                kind: ExprKind::VariantLit {
                    union_name,
                    variant,
                    payload: VariantInit::Struct(fields),
                },
                span: start.merge(end),
            })
        } else {
            Ok(Expr {
                kind: ExprKind::VariantLit {
                    union_name,
                    variant,
                    payload: VariantInit::Unit,
                },
                span: start,
            })
        }
    }

    fn parse_match_expr(&mut self) -> Result<Expr, Diagnostic> {
        let start = self.expect(TokenKind::Match)?.span;
        let scrutinee = self.parse_expr_no_struct()?;
        self.expect(TokenKind::LBrace)?;
        let mut arms = Vec::new();
        while !self.check(&TokenKind::RBrace) && !self.is_eof() {
            let pattern = self.parse_pattern()?;
            let guard = if self.eat(&TokenKind::If) {
                Some(self.parse_expr_no_struct()?)
            } else {
                None
            };
            self.expect(TokenKind::FatArrow)?;
            let body = self.parse_expr()?;
            let arm_span = pattern.span.merge(body.span);
            arms.push(MatchArm {
                pattern,
                guard,
                body,
                span: arm_span,
            });
            self.eat(&TokenKind::Comma);
        }
        let end = self.expect(TokenKind::RBrace)?.span;
        Ok(Expr {
            kind: ExprKind::Match {
                scrutinee: Box::new(scrutinee),
                arms,
            },
            span: start.merge(end),
        })
    }

    fn parse_pattern(&mut self) -> Result<Pattern, Diagnostic> {
        let tok = self.peek().clone();
        match tok.kind {
            TokenKind::True => {
                self.advance();
                Ok(Pattern {
                    kind: PatternKind::BoolLit(true),
                    span: tok.span,
                })
            }
            TokenKind::False => {
                self.advance();
                Ok(Pattern {
                    kind: PatternKind::BoolLit(false),
                    span: tok.span,
                })
            }
            TokenKind::IntLit(v) => {
                self.advance();
                Ok(Pattern {
                    kind: PatternKind::IntLit(v),
                    span: tok.span,
                })
            }
            TokenKind::StrLit(s) => {
                self.advance();
                Ok(Pattern {
                    kind: PatternKind::StrLit(s),
                    span: tok.span,
                })
            }
            TokenKind::Ident(name) => {
                self.advance();
                if name == "_" {
                    return Ok(Pattern {
                        kind: PatternKind::Wildcard,
                        span: tok.span,
                    });
                }
                if self.eat(&TokenKind::ColonColon) {
                    let (variant, vspan) = self.expect_ident()?;
                    return self.parse_variant_pattern(Some(name), variant, tok.span.merge(vspan));
                }
                if matches!(name.as_str(), "Some" | "None" | "Ok" | "Err") {
                    return self.parse_variant_pattern(None, name, tok.span);
                }
                Ok(Pattern {
                    kind: PatternKind::Ident(name),
                    span: tok.span,
                })
            }
            _ => Err(self.error_here("expected pattern in match arm")),
        }
    }

    fn parse_variant_pattern(
        &mut self,
        union_name: Option<String>,
        variant: String,
        start: Span,
    ) -> Result<Pattern, Diagnostic> {
        if self.eat(&TokenKind::LParen) {
            let (binding, _) = self.expect_ident()?;
            let end = self.expect(TokenKind::RParen)?.span;
            Ok(Pattern {
                kind: PatternKind::Variant {
                    union_name,
                    variant,
                    payload: PatternPayload::Tuple(binding),
                },
                span: start.merge(end),
            })
        } else if self.eat(&TokenKind::LBrace) {
            let mut fields = Vec::new();
            while !self.check(&TokenKind::RBrace) && !self.is_eof() {
                let (fname, _) = self.expect_ident()?;
                let binding = if self.eat(&TokenKind::Colon) {
                    self.expect_ident()?.0
                } else {
                    fname.clone()
                };
                fields.push((fname, binding));
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
            let end = self.expect(TokenKind::RBrace)?.span;
            Ok(Pattern {
                kind: PatternKind::Variant {
                    union_name,
                    variant,
                    payload: PatternPayload::Struct(fields),
                },
                span: start.merge(end),
            })
        } else {
            Ok(Pattern {
                kind: PatternKind::Variant {
                    union_name,
                    variant,
                    payload: PatternPayload::Unit,
                },
                span: start,
            })
        }
    }

    // Token helpers

    fn peek(&self) -> &Token {
        &self.tokens[self.pos.min(self.tokens.len() - 1)]
    }

    fn peek_kind(&self) -> &TokenKind {
        &self.peek().kind
    }

    fn peek_next_kind(&self) -> Option<&TokenKind> {
        self.tokens.get(self.pos + 1).map(|t| &t.kind)
    }

    fn is_eof(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::Eof)
    }

    fn advance(&mut self) -> &Token {
        let idx = self.pos.min(self.tokens.len() - 1);
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        &self.tokens[idx]
    }

    fn check(&self, kind: &TokenKind) -> bool {
        std::mem::discriminant(self.peek_kind()) == std::mem::discriminant(kind)
    }

    fn eat(&mut self, kind: &TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, kind: TokenKind) -> Result<Token, Diagnostic> {
        if self.check(&kind) {
            Ok(self.advance().clone())
        } else {
            Err(self.error_here(&format!("expected {:?}, found {:?}", kind, self.peek_kind())))
        }
    }

    fn expect_ident(&mut self) -> Result<(String, Span), Diagnostic> {
        let tok = self.peek().clone();
        if let TokenKind::Ident(name) = tok.kind {
            self.advance();
            Ok((name, tok.span))
        } else {
            Err(self.error_here(&format!("expected identifier, found {:?}", tok.kind)))
        }
    }

    fn error_here(&self, msg: &str) -> Diagnostic {
        Diagnostic::new(msg, self.peek().span)
    }

    fn desugar_interpolated_string(&self, raw: &str, span: Span) -> Result<Expr, Diagnostic> {
        let mut parts: Vec<Expr> = Vec::new();
        let mut rest = raw;
        let mut offset = 0usize;
        while let Some(idx) = rest.find("${") {
            if idx > 0 {
                let s = rest[..idx].to_string();
                let sp = Span::new(span.start + offset, span.start + offset + idx, span.line, span.col);
                parts.push(Expr {
                    kind: ExprKind::StrLit(s),
                    span: sp,
                });
            }
            let after_open = &rest[idx + 2..];
            let Some(close_idx) = after_open.find('}') else {
                return Err(Diagnostic::new("unterminated '${' in interpolated string", span));
            };
            let expr_src = &after_open[..close_idx];
            let inner_tokens = crate::lexer::Lexer::new(expr_src).tokenize()?;
            let mut inner_parser = Parser::new(inner_tokens);
            let mut inner_expr = inner_parser.parse_expr()?;
            // Shift inner span into unique range within the string literal span
            let base = span.start + offset + idx + 2;
            shift_expr_spans(&mut inner_expr, base);
            let call_span = Span::new(
                span.start + offset + idx,
                span.start + offset + idx + 2 + close_idx + 1,
                span.line,
                span.col,
            );
            parts.push(Expr {
                kind: ExprKind::Call {
                    callee: "__to_str".to_string(),
                    args: vec![inner_expr],
                },
                span: call_span,
            });
            offset += idx + 2 + close_idx + 1;
            rest = &after_open[close_idx + 1..];
        }
        if !rest.is_empty() {
            let sp = Span::new(span.start + offset, span.end, span.line, span.col);
            parts.push(Expr {
                kind: ExprKind::StrLit(rest.to_string()),
                span: sp,
            });
        }
        if parts.is_empty() {
            return Ok(Expr {
                kind: ExprKind::StrLit(String::new()),
                span,
            });
        }
        let mut acc = parts.remove(0);
        for p in parts {
            let sp = acc.span.merge(p.span);
            acc = Expr {
                kind: ExprKind::Binary {
                    op: BinaryOp::Add,
                    lhs: Box::new(acc),
                    rhs: Box::new(p),
                },
                span: sp,
            };
        }
        Ok(acc)
    }
}

fn shift_expr_spans(e: &mut Expr, base: usize) {
    e.span.start += base;
    e.span.end += base;
    match &mut e.kind {
        ExprKind::Call { args, .. } => {
            for a in args {
                shift_expr_spans(a, base);
            }
        }
        ExprKind::FieldAccess { object, .. } => shift_expr_spans(object, base),
        ExprKind::Index { object, index } => {
            shift_expr_spans(object, base);
            shift_expr_spans(index, base);
        }
        ExprKind::Unary { expr, .. } | ExprKind::Try(expr) => shift_expr_spans(expr, base),
        ExprKind::Binary { lhs, rhs, .. } => {
            shift_expr_spans(lhs, base);
            shift_expr_spans(rhs, base);
        }
        _ => {}
    }
}
