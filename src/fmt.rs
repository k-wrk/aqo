use crate::ast::*;
use crate::lexer::Lexer;
use crate::parser::Parser;

pub fn format_source(filename: &str, source: &str) -> Result<String, String> {
    let tokens = Lexer::new(source)
        .tokenize()
        .map_err(|d| d.render(filename, source))?;
    let program = Parser::new(tokens)
        .parse_program()
        .map_err(|d| d.render(filename, source))?;
    let mut f = Formatter {
        out: String::new(),
        indent: 0,
    };
    f.fmt_program(&program);
    Ok(f.out)
}

struct Formatter {
    out: String,
    indent: usize,
}

impl Formatter {
    fn pad(&mut self) {
        for _ in 0..self.indent {
            self.out.push_str("    ");
        }
    }

    fn fmt_program(&mut self, p: &Program) {
        for (i, item) in p.items.iter().enumerate() {
            if i > 0 {
                let prev_import = matches!(p.items[i - 1], Item::Import(_, _));
                let cur_import = matches!(item, Item::Import(_, _));
                if !(prev_import && cur_import) {
                    self.out.push('\n');
                }
            }
            match item {
                Item::Import(path, _) => {
                    self.out.push_str(&format!("import {};\n", path));
                }
                Item::ExternFn(ef) => {
                    let params: Vec<String> = ef
                        .params
                        .iter()
                        .map(|p| format!("{}: {}", p.name, fmt_type(&p.ty)))
                        .collect();
                    let ret = fmt_type(&ef.ret_ty);
                    if ret == "unit" {
                        self.out.push_str(&format!("extern fn {}({});\n", ef.name, params.join(", ")));
                    } else {
                        self.out.push_str(&format!("extern fn {}({}) -> {};\n", ef.name, params.join(", "), ret));
                    }
                }
                Item::Struct(s) => self.fmt_struct(s),
                Item::Union(u) => self.fmt_union(u),
                Item::Fn(f) => self.fmt_fn(f),
                Item::Test(t) => {
                    self.out.push_str(&format!("test {:?} ", t.name));
                    self.fmt_block(&t.body);
                    self.out.push('\n');
                }
            }
        }
    }

    fn fmt_struct(&mut self, s: &StructDecl) {
        self.out.push_str(&format!("struct {} {{\n", s.name));
        self.indent += 1;
        for f in &s.fields {
            self.pad();
            self.out.push_str(&format!("{}: {},\n", f.name, fmt_type(&f.ty)));
        }
        self.indent -= 1;
        self.out.push_str("}\n");
    }

    fn fmt_union(&mut self, u: &UnionDecl) {
        self.out.push_str(&format!("union {} {{\n", u.name));
        self.indent += 1;
        for v in &u.variants {
            self.pad();
            match &v.payload {
                VariantPayload::Unit => self.out.push_str(&format!("{},\n", v.name)),
                VariantPayload::Tuple(t) => {
                    self.out.push_str(&format!("{}({}),\n", v.name, fmt_type(t)));
                }
                VariantPayload::Struct(fields) => {
                    let fs: Vec<String> = fields
                        .iter()
                        .map(|f| format!("{}: {}", f.name, fmt_type(&f.ty)))
                        .collect();
                    self.out.push_str(&format!("{} {{ {} }},\n", v.name, fs.join(", ")));
                }
            }
        }
        self.indent -= 1;
        self.out.push_str("}\n");
    }

    fn fmt_fn(&mut self, f: &FnDecl) {
        let params: Vec<String> = f
            .params
            .iter()
            .map(|p| format!("{}: {}", p.name, fmt_type(&p.ty)))
            .collect();
        let ret = fmt_type(&f.ret_ty);
        if ret == "unit" {
            self.out.push_str(&format!("fn {}({}) ", f.name, params.join(", ")));
        } else {
            self.out.push_str(&format!("fn {}({}) -> {} ", f.name, params.join(", "), ret));
        }
        self.fmt_block(&f.body);
        self.out.push('\n');
    }

    fn fmt_block(&mut self, blk: &Block) {
        self.out.push_str("{\n");
        self.indent += 1;
        for s in &blk.stmts {
            self.fmt_stmt(s);
        }
        if let Some(tail) = &blk.tail {
            self.pad();
            let e = self.fmt_expr(tail);
            self.out.push_str(&e);
            self.out.push('\n');
        }
        self.indent -= 1;
        self.pad();
        self.out.push('}');
    }

    fn fmt_stmt(&mut self, s: &Stmt) {
        self.pad();
        match &s.kind {
            StmtKind::LetTuple { names, value } => {
                let val_s = self.fmt_expr(value);
                self.out.push_str(&format!("let ({}) = {};\n", names.join(", "), val_s));
            }
            StmtKind::LetStruct { struct_name, fields, value } => {
                let fs: Vec<String> = fields
                    .iter()
                    .map(|(f, b)| if f == b { f.clone() } else { format!("{}: {}", f, b) })
                    .collect();
                let val_s = self.fmt_expr(value);
                self.out.push_str(&format!(
                    "let {} {{ {} }} = {};\n",
                    struct_name,
                    fs.join(", "),
                    val_s
                ));
            }
            StmtKind::Let { name, ty, value } => {
                let v = self.fmt_expr(value);
                if let Some(t) = ty {
                    self.out.push_str(&format!("let {}: {} = {};\n", name, fmt_type(t), v));
                } else {
                    self.out.push_str(&format!("let {} = {};\n", name, v));
                }
            }
            StmtKind::Assign { name, value } => {
                let v = self.fmt_expr(value);
                self.out.push_str(&format!("{} = {};\n", name, v));
            }
            StmtKind::If { cond, then_block, else_block } => {
                let c = self.fmt_expr(cond);
                self.out.push_str(&format!("if {} ", c));
                self.fmt_block(then_block);
                if let Some(eb) = else_block {
                    self.out.push_str(" else ");
                    self.fmt_block(eb);
                }
                self.out.push('\n');
            }
            StmtKind::For { index, var, iter, body } => {
                let it = self.fmt_expr(iter);
                if let Some(idx) = index {
                    self.out.push_str(&format!("for {}, {} in {} ", idx, var, it));
                } else {
                    self.out.push_str(&format!("for {} in {} ", var, it));
                }
                self.fmt_block(body);
                self.out.push('\n');
            }
            StmtKind::Break => {
                self.out.push_str("break;\n");
            }
            StmtKind::Continue => {
                self.out.push_str("continue;\n");
            }
            StmtKind::While { cond, body } => {
                let c = self.fmt_expr(cond);
                self.out.push_str(&format!("while {} ", c));
                self.fmt_block(body);
                self.out.push('\n');
            }
            StmtKind::Return(expr) => match expr {
                Some(e) => {
                    let v = self.fmt_expr(e);
                    self.out.push_str(&format!("return {};\n", v));
                }
                None => self.out.push_str("return;\n"),
            },
            StmtKind::Expr(e) => {
                let v = self.fmt_expr(e);
                self.out.push_str(&format!("{};\n", v));
            }
        }
    }

    fn fmt_expr(&mut self, e: &Expr) -> String {
        match &e.kind {
            ExprKind::IntLit(v) => v.to_string(),
            ExprKind::FloatLit(v) => format!("{}", v),
            ExprKind::BoolLit(b) => b.to_string(),
            ExprKind::StrLit(s) => format!("{:?}", s),
            ExprKind::Ident(n) => n.clone(),
            ExprKind::NamedArg { name, value } => {
                format!("{}: {}", name, self.fmt_expr(value))
            }
            ExprKind::TupleLit(elems) => {
                let ps: Vec<String> = elems.iter().map(|e| self.fmt_expr(e)).collect();
                format!("({})", ps.join(", "))
            }
            ExprKind::MapLit(entries) => {
                let ps: Vec<String> = entries
                    .iter()
                    .map(|(k, v)| format!("{}: {}", self.fmt_expr(k), self.fmt_expr(v)))
                    .collect();
                format!("#{{ {} }}", ps.join(", "))
            }
            ExprKind::SliceLit(elems) => {
                let parts: Vec<String> = elems.iter().map(|x| self.fmt_expr(x)).collect();
                format!("[{}]", parts.join(", "))
            }
            ExprKind::StructLit { name, fields, base } => {
                let mut parts: Vec<String> = fields
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k, self.fmt_expr(v)))
                    .collect();
                if let Some(b) = base {
                    parts.push(format!("..{}", self.fmt_expr(b)));
                }
                format!("{} {{ {} }}", name, parts.join(", "))
            }
            ExprKind::VariantLit { union_name, variant, payload } => {
                let head = match union_name {
                    Some(u) => format!("{}::{}", u, variant),
                    None => variant.clone(),
                };
                match payload {
                    VariantInit::Unit => head,
                    VariantInit::Tuple(v) => format!("{}({})", head, self.fmt_expr(v)),
                    VariantInit::Struct(fs) => {
                        let parts: Vec<String> = fs
                            .iter()
                            .map(|(k, v)| format!("{}: {}", k, self.fmt_expr(v)))
                            .collect();
                        format!("{} {{ {} }}", head, parts.join(", "))
                    }
                }
            }
            ExprKind::Call { callee, args } => {
                let parts: Vec<String> = args.iter().map(|a| self.fmt_expr(a)).collect();
                format!("{}({})", callee, parts.join(", "))
            }
            ExprKind::FieldAccess { object, field } => format!("{}.{}", self.fmt_expr(object), field),
            ExprKind::Index { object, index } => {
                format!("{}[{}]", self.fmt_expr(object), self.fmt_expr(index))
            }
            ExprKind::Try(inner) => format!("{}?", self.fmt_expr(inner)),
            ExprKind::Lambda { params, body } => {
                format!("|{}| {}", params.join(", "), self.fmt_expr(body))
            }
            ExprKind::Unary { op, expr } => {
                let s = match op {
                    UnaryOp::Neg => "-",
                    UnaryOp::Not => "!",
                };
                format!("{}{}", s, self.fmt_expr(expr))
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let s = match op {
                    BinaryOp::Add => "+",
                    BinaryOp::Sub => "-",
                    BinaryOp::Mul => "*",
                    BinaryOp::Div => "/",
                    BinaryOp::Mod => "%",
                    BinaryOp::Eq => "==",
                    BinaryOp::Neq => "!=",
                    BinaryOp::Lt => "<",
                    BinaryOp::LtEq => "<=",
                    BinaryOp::Gt => ">",
                    BinaryOp::GtEq => ">=",
                    BinaryOp::And => "&&",
                    BinaryOp::Or => "||",
                };
                format!("{} {} {}", self.fmt_expr(lhs), s, self.fmt_expr(rhs))
            }
            ExprKind::Match { scrutinee, arms } => {
                let mut out = format!("match {} {{\n", self.fmt_expr(scrutinee));
                self.indent += 1;
                let pad = "    ".repeat(self.indent);
                for arm in arms {
                    let pat = fmt_pattern(&arm.pattern);
                    let body = self.fmt_expr(&arm.body);
                    if let Some(g) = &arm.guard {
                        out.push_str(&format!("{}{} if {} => {},\n", pad, pat, self.fmt_expr(g), body));
                    } else {
                        out.push_str(&format!("{}{} => {},\n", pad, pat, body));
                    }
                }
                self.indent -= 1;
                out.push_str(&format!("{}}}", "    ".repeat(self.indent)));
                out
            }
            ExprKind::Block(blk) => {
                let mut sub = Formatter {
                    out: String::new(),
                    indent: self.indent,
                };
                sub.fmt_block(blk);
                sub.out
            }
        }
    }
}

fn fmt_type(t: &TypeExpr) -> String {
    match &t.kind {
        TypeExprKind::Named(n) => n.clone(),
        TypeExprKind::Tuple(elems) => {
            let ps: Vec<String> = elems.iter().map(fmt_type).collect();
            format!("({})", ps.join(", "))
        }
        TypeExprKind::Generic(n, args) => {
            let parts: Vec<String> = args.iter().map(fmt_type).collect();
            format!("{}[{}]", n, parts.join(", "))
        }
    }
}

fn fmt_pattern(p: &Pattern) -> String {
    match &p.kind {
        PatternKind::Wildcard => "_".to_string(),
        PatternKind::BoolLit(b) => b.to_string(),
        PatternKind::IntLit(v) => v.to_string(),
        PatternKind::StrLit(s) => format!("{:?}", s),
        PatternKind::Ident(n) => n.clone(),
        PatternKind::Variant { union_name, variant, payload } => {
            let head = match union_name {
                Some(u) => format!("{}::{}", u, variant),
                None => variant.clone(),
            };
            match payload {
                PatternPayload::Unit => head,
                PatternPayload::Tuple(b) => format!("{}({})", head, b),
                PatternPayload::Struct(fs) => {
                    let parts: Vec<String> = fs
                        .iter()
                        .map(|(k, v)| if k == v { k.clone() } else { format!("{}: {}", k, v) })
                        .collect();
                    format!("{} {{ {} }}", head, parts.join(", "))
                }
            }
        }
    }
}
