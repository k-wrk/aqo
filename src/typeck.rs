use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt;

use crate::ast::*;
use crate::span::{Diagnostic, Span};

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Type {
    Int,
    Float,
    Bool,
    String,
    Unit,
    Struct(String),
    Union(String),
    Slice(Box<Type>),
    Map(Box<Type>, Box<Type>),
    Option(Box<Type>),
    Result(Box<Type>, Box<Type>),
    Tuple(Vec<Type>),
}

impl Type {
    #[allow(dead_code)]
    pub fn mangle(&self) -> String {
        match self {
            Type::Int => "int".to_string(),
            Type::Float => "float".to_string(),
            Type::Bool => "bool".to_string(),
            Type::String => "string".to_string(),
            Type::Unit => "unit".to_string(),
            Type::Struct(n) => format!("S_{}", n),
            Type::Union(n) => format!("U_{}", n),
            Type::Slice(inner) => format!("Slice_{}", inner.mangle()),
            Type::Map(k, v) => format!("Map_{}_{}", k.mangle(), v.mangle()),
            Type::Option(inner) => format!("Option_{}", inner.mangle()),
            Type::Result(ok, err) => format!("Result_{}_{}", ok.mangle(), err.mangle()),
            Type::Tuple(elems) => {
                let parts: Vec<String> = elems.iter().map(|t| t.mangle()).collect();
                format!("Tuple_{}", parts.join("_"))
            }
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Int => write!(f, "int"),
            Type::Float => write!(f, "float"),
            Type::Bool => write!(f, "bool"),
            Type::String => write!(f, "string"),
            Type::Unit => write!(f, "unit"),
            Type::Struct(n) | Type::Union(n) => write!(f, "{}", n),
            Type::Slice(t) => write!(f, "Slice[{}]", t),
            Type::Map(k, v) => write!(f, "Map[{}, {}]", k, v),
            Type::Option(t) => write!(f, "Option[{}]", t),
            Type::Result(ok, err) => write!(f, "Result[{}, {}]", ok, err),
            Type::Tuple(elems) => {
                let parts: Vec<String> = elems.iter().map(|t| t.to_string()).collect();
                write!(f, "({})", parts.join(", "))
            }
        }
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct StructInfo {
    pub name: String,
    pub fields: Vec<(String, Type)>,
}

#[derive(Debug, Clone)]
pub enum VariantInfoPayload {
    Unit,
    Tuple(Type),
    Struct(Vec<(String, Type)>),
}

#[derive(Debug, Clone)]
pub struct VariantInfo {
    pub name: String,
    pub payload: VariantInfoPayload,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct UnionInfo {
    pub name: String,
    pub variants: Vec<VariantInfo>,
}

#[derive(Debug, Clone)]
pub struct FnSig {
    pub params: Vec<(String, Type)>,
    pub defaults: Vec<Option<Expr>>,
    pub ret: Type,
}

#[derive(Debug, Clone)]
pub struct CheckedProgram {
    pub program: Program,
    pub structs: HashMap<String, StructInfo>,
    pub unions: HashMap<String, UnionInfo>,
    pub fns: HashMap<String, FnSig>,
    pub resolved_calls: HashMap<(usize, usize), Vec<Expr>>,
    pub extern_fns: HashSet<String>,
    pub expr_types: HashMap<(usize, usize), Type>,
    #[allow(dead_code)]
    pub option_types: BTreeSet<Type>,
    #[allow(dead_code)]
    pub result_types: BTreeSet<(Type, Type)>,
}

pub struct TypeChecker {
    structs: HashMap<String, StructInfo>,
    unions: HashMap<String, UnionInfo>,
    fns: HashMap<String, FnSig>,
    resolved_calls: HashMap<(usize, usize), Vec<Expr>>,
    extern_fns: HashSet<String>,
    expr_types: HashMap<(usize, usize), Type>,
    option_types: BTreeSet<Type>,
    result_types: BTreeSet<(Type, Type)>,
    scopes: Vec<HashMap<String, Type>>,
    current_ret: Type,
}

impl TypeChecker {
    pub fn check(program: Program) -> Result<CheckedProgram, Diagnostic> {
        let mut tc = Self {
            structs: HashMap::new(),
            unions: HashMap::new(),
            fns: HashMap::new(),
            resolved_calls: HashMap::new(),
            extern_fns: HashSet::new(),
            expr_types: HashMap::new(),
            option_types: BTreeSet::new(),
            result_types: BTreeSet::new(),
            scopes: Vec::new(),
            current_ret: Type::Unit,
        };

        // Pass 1: register type names
        for item in &program.items {
            match item {
                Item::Struct(s) => {
                    if tc.structs.contains_key(&s.name) || tc.unions.contains_key(&s.name) {
                        return Err(Diagnostic::new(
                            format!("duplicate type name '{}'", s.name),
                            s.span,
                        ));
                    }
                    tc.structs.insert(
                        s.name.clone(),
                        StructInfo {
                            name: s.name.clone(),
                            fields: Vec::new(),
                        },
                    );
                }
                Item::Union(u) => {
                    if tc.structs.contains_key(&u.name) || tc.unions.contains_key(&u.name) {
                        return Err(Diagnostic::new(
                            format!("duplicate type name '{}'", u.name),
                            u.span,
                        ));
                    }
                    tc.unions.insert(
                        u.name.clone(),
                        UnionInfo {
                            name: u.name.clone(),
                            variants: Vec::new(),
                        },
                    );
                }
                Item::Fn(_) | Item::ExternFn(_) | Item::Import(_, _) | Item::Test(_) => {}
            }
        }

        // Pass 2: resolve struct fields, union variants, and function signatures
        for item in &program.items {
            match item {
                Item::Struct(s) => {
                    let mut fields = Vec::new();
                    for f in &s.fields {
                        let ty = tc.resolve_type(&f.ty)?;
                        fields.push((f.name.clone(), ty));
                    }
                    tc.structs.get_mut(&s.name).unwrap().fields = fields;
                }
                Item::Union(u) => {
                    let mut variants = Vec::new();
                    for v in &u.variants {
                        let payload = match &v.payload {
                            VariantPayload::Unit => VariantInfoPayload::Unit,
                            VariantPayload::Tuple(t) => VariantInfoPayload::Tuple(tc.resolve_type(t)?),
                            VariantPayload::Struct(fs) => {
                                let mut resolved = Vec::new();
                                for f in fs {
                                    resolved.push((f.name.clone(), tc.resolve_type(&f.ty)?));
                                }
                                VariantInfoPayload::Struct(resolved)
                            }
                        };
                        variants.push(VariantInfo {
                            name: v.name.clone(),
                            payload,
                        });
                    }
                    tc.unions.get_mut(&u.name).unwrap().variants = variants;
                }
                Item::Import(_, _) | Item::Test(_) => {}
                Item::ExternFn(ef) => {
                    if tc.fns.contains_key(&ef.name) {
                        return Err(Diagnostic::new(
                            format!("duplicate function '{}'", ef.name),
                            ef.span,
                        ));
                    }
                    let mut params = Vec::new();
                    for p in &ef.params {
                        params.push((p.name.clone(), tc.resolve_type(&p.ty)?));
                    }
                    let ret = tc.resolve_type(&ef.ret_ty)?;
                    let defaults = vec![None; params.len()];
                    tc.fns.insert(ef.name.clone(), FnSig { params, defaults, ret });
                    tc.extern_fns.insert(ef.name.clone());
                }
                Item::Fn(f) => {
                    if tc.fns.contains_key(&f.name) {
                        return Err(Diagnostic::new(
                            format!("duplicate function '{}'", f.name),
                            f.span,
                        ));
                    }
                    let mut params = Vec::new();
                    for p in &f.params {
                        params.push((p.name.clone(), tc.resolve_type(&p.ty)?));
                    }
                    let ret = tc.resolve_type(&f.ret_ty)?;
                    let defaults: Vec<Option<Expr>> = f.params.iter().map(|p| p.default.clone()).collect();
                    tc.fns.insert(f.name.clone(), FnSig { params, defaults, ret });
                }
            }
        }

        // Pass 3: type-check function bodies and test blocks
        for item in &program.items {
            match item {
                Item::Fn(f) => tc.check_fn(f)?,
                Item::Test(t) => {
                    tc.current_ret = Type::Unit;
                    tc.check_block(&t.body, None)?;
                }
                _ => {}
            }
        }

        Ok(CheckedProgram {
            program,
            structs: tc.structs,
            unions: tc.unions,
            fns: tc.fns,
            resolved_calls: tc.resolved_calls,
            extern_fns: tc.extern_fns,
            expr_types: tc.expr_types,
            option_types: tc.option_types,
            result_types: tc.result_types,
        })
    }

    fn resolve_type(&mut self, te: &TypeExpr) -> Result<Type, Diagnostic> {
        let ty = match &te.kind {
            TypeExprKind::Named(name) => match name.as_str() {
                "int" => Type::Int,
                "float" => Type::Float,
                "bool" => Type::Bool,
                "string" => Type::String,
                "unit" | "void" => Type::Unit,
                other => {
                    if self.structs.contains_key(other) {
                        Type::Struct(other.to_string())
                    } else if self.unions.contains_key(other) {
                        Type::Union(other.to_string())
                    } else {
                        return Err(Diagnostic::new(
                            format!("unknown type '{}'", other),
                            te.span,
                        ));
                    }
                }
            },
            TypeExprKind::Tuple(elems) => {
                let mut out = Vec::new();
                for e in elems {
                    out.push(self.resolve_type(e)?);
                }
                Type::Tuple(out)
            }
            TypeExprKind::Generic(name, args) => match name.as_str() {
                "Slice" => {
                    if args.len() != 1 {
                        return Err(Diagnostic::new("Slice expects 1 type argument", te.span));
                    }
                    Type::Slice(Box::new(self.resolve_type(&args[0])?))
                }
                "Map" => {
                    if args.len() != 2 {
                        return Err(Diagnostic::new("Map expects 2 type arguments: Map[string, V]", te.span));
                    }
                    let k = self.resolve_type(&args[0])?;
                    if k != Type::String {
                        return Err(Diagnostic::new("Map key type must be 'string' in v0", args[0].span));
                    }
                    let v = self.resolve_type(&args[1])?;
                    Type::Map(Box::new(k), Box::new(v))
                }
                "Option" => {
                    if args.len() != 1 {
                        return Err(Diagnostic::new("Option expects 1 type argument", te.span));
                    }
                    let inner = self.resolve_type(&args[0])?;
                    self.option_types.insert(inner.clone());
                    Type::Option(Box::new(inner))
                }
                "Result" => {
                    if args.len() != 2 {
                        return Err(Diagnostic::new("Result expects 2 type arguments", te.span));
                    }
                    let ok = self.resolve_type(&args[0])?;
                    let err = self.resolve_type(&args[1])?;
                    self.result_types.insert((ok.clone(), err.clone()));
                    Type::Result(Box::new(ok), Box::new(err))
                }
                other => {
                    return Err(Diagnostic::new(
                        format!("unknown generic type '{}'", other),
                        te.span,
                    ));
                }
            },
        };
        Ok(ty)
    }

    fn check_fn(&mut self, f: &FnDecl) -> Result<(), Diagnostic> {
        let sig = self.fns[&f.name].clone();
        self.current_ret = sig.ret.clone();
        self.push_scope();
        for (pname, pty) in &sig.params {
            self.define_var(pname.clone(), pty.clone());
        }
        if let Some(tail) = &f.body.tail {
            if sig.ret != Type::Unit {
                self.pop_scope();
                return Err(Diagnostic::new(
                    format!(
                        "explicit 'return' is required in function '{}' returning '{}'",
                        f.name, sig.ret
                    ),
                    tail.span,
                ));
            }
        }
        let _ = self.check_block(&f.body, Some(&sig.ret))?;
        self.pop_scope();
        Ok(())
    }

    fn check_block(&mut self, blk: &Block, expected: Option<&Type>) -> Result<Type, Diagnostic> {
        self.push_scope();
        for stmt in &blk.stmts {
            self.check_stmt(stmt)?;
        }
        let ty = if let Some(tail) = &blk.tail {
            self.check_expr(tail, expected)?
        } else {
            Type::Unit
        };
        self.pop_scope();
        Ok(ty)
    }

    fn check_stmt(&mut self, stmt: &Stmt) -> Result<(), Diagnostic> {
        match &stmt.kind {
            StmtKind::LetTuple { names, value } => {
                let vty = self.check_expr(value, None)?;
                let Type::Tuple(elem_tys) = vty else {
                    return Err(Diagnostic::new(
                        format!("cannot destructure non-tuple type '{}'", vty),
                        value.span,
                    ));
                };
                if names.len() != elem_tys.len() {
                    return Err(Diagnostic::new(
                        format!("tuple destructuring expects {} binding(s), found {}", elem_tys.len(), names.len()),
                        stmt.span,
                    ));
                }
                for (n, t) in names.iter().zip(elem_tys.into_iter()) {
                    if n != "_" {
                        self.define_var(n.clone(), t);
                    }
                }
            }
            StmtKind::LetStruct { struct_name, fields, value } => {
                let vty = self.check_expr(value, Some(&Type::Struct(struct_name.clone())))?;
                if vty != Type::Struct(struct_name.clone()) {
                    return Err(Diagnostic::new(
                        format!("struct destructuring expects '{}', found '{}'", struct_name, vty),
                        value.span,
                    ));
                }
                let Some(sinfo) = self.structs.get(struct_name).cloned() else {
                    return Err(Diagnostic::new(
                        format!("unknown struct '{}'", struct_name),
                        stmt.span,
                    ));
                };
                for (fname, binding) in fields {
                    let Some((_, fty)) = sinfo.fields.iter().find(|(n, _)| n == fname) else {
                        return Err(Diagnostic::new(
                            format!("struct '{}' has no field '{}'", struct_name, fname),
                            stmt.span,
                        ));
                    };
                    if binding != "_" {
                        self.define_var(binding.clone(), fty.clone());
                    }
                }
            }
            StmtKind::Let { name, ty, value } => {
                let expected = match ty {
                    Some(te) => Some(self.resolve_type(te)?),
                    None => None,
                };
                let val_ty = self.check_expr(value, expected.as_ref())?;
                if let Some(exp) = expected {
                    if val_ty != exp {
                        return Err(Diagnostic::new(
                            format!("type mismatch in 'let {}': expected '{}', found '{}'", name, exp, val_ty),
                            value.span,
                        ));
                    }
                    self.define_var(name.clone(), exp);
                } else {
                    self.define_var(name.clone(), val_ty);
                }
            }
            StmtKind::Assign { name, value } => {
                let Some(var_ty) = self.lookup_var(name) else {
                    return Err(Diagnostic::new(
                        format!("cannot assign to undefined variable '{}'", name),
                        stmt.span,
                    ));
                };
                let val_ty = self.check_expr(value, Some(&var_ty))?;
                if val_ty != var_ty {
                    return Err(Diagnostic::new(
                        format!("type mismatch in assignment to '{}': expected '{}', found '{}'", name, var_ty, val_ty),
                        value.span,
                    ));
                }
            }
            StmtKind::If {
                cond,
                then_block,
                else_block,
            } => {
                let cty = self.check_expr(cond, Some(&Type::Bool))?;
                if cty != Type::Bool {
                    return Err(Diagnostic::new(
                        format!("if condition must be 'bool', found '{}'", cty),
                        cond.span,
                    ));
                }
                self.check_block(then_block, None)?;
                if let Some(eb) = else_block {
                    self.check_block(eb, None)?;
                }
            }
            StmtKind::For { index, var, iter, body } => {
                let iter_ty = self.check_expr(iter, None)?;
                match iter_ty {
                    Type::Slice(elem_ty) => {
                        self.push_scope();
                        if let Some(idx) = index {
                            self.define_var(idx.clone(), Type::Int);
                        }
                        self.define_var(var.clone(), *elem_ty);
                        for s in &body.stmts {
                            self.check_stmt(s)?;
                        }
                        if let Some(tail) = &body.tail {
                            self.check_expr(tail, None)?;
                        }
                        self.pop_scope();
                    }
                    Type::Map(k_ty, v_ty) => {
                        let Some(k_name) = index else {
                            return Err(Diagnostic::new(
                                "iterating over Map requires two bindings: `for k, v in my_map { ... }`",
                                iter.span,
                            ));
                        };
                        self.push_scope();
                        self.define_var(k_name.clone(), *k_ty);
                        self.define_var(var.clone(), *v_ty);
                        for s in &body.stmts {
                            self.check_stmt(s)?;
                        }
                        if let Some(tail) = &body.tail {
                            self.check_expr(tail, None)?;
                        }
                        self.pop_scope();
                    }
                    other => {
                        return Err(Diagnostic::new(
                            format!("for loop expects Slice[T] or Map[string, V], found '{}'", other),
                            iter.span,
                        ));
                    }
                }
            }
            StmtKind::Break | StmtKind::Continue => {}
            StmtKind::While { cond, body } => {
                let cty = self.check_expr(cond, Some(&Type::Bool))?;
                if cty != Type::Bool {
                    return Err(Diagnostic::new(
                        format!("while condition must be 'bool', found '{}'", cty),
                        cond.span,
                    ));
                }
                self.check_block(body, None)?;
            }
            StmtKind::Return(expr) => {
                let ret_expected = self.current_ret.clone();
                match expr {
                    Some(e) => {
                        let ety = self.check_expr(e, Some(&ret_expected))?;
                        if ety != ret_expected {
                            return Err(Diagnostic::new(
                                format!("return type mismatch: expected '{}', found '{}'", ret_expected, ety),
                                e.span,
                            ));
                        }
                    }
                    None => {
                        if ret_expected != Type::Unit {
                            return Err(Diagnostic::new(
                                format!("expected return value of type '{}'", ret_expected),
                                stmt.span,
                            ));
                        }
                    }
                }
            }
            StmtKind::Expr(e) => {
                self.check_expr(e, None)?;
            }
        }
        Ok(())
    }

    fn check_expr(&mut self, expr: &Expr, expected: Option<&Type>) -> Result<Type, Diagnostic> {
        let ty = match &expr.kind {
            ExprKind::IntLit(_) => Type::Int,
            ExprKind::FloatLit(_) => Type::Float,
            ExprKind::BoolLit(_) => Type::Bool,
            ExprKind::StrLit(_) => Type::String,
            ExprKind::Ident(name) => self.lookup_var(name).ok_or_else(|| {
                Diagnostic::new(format!("undefined variable '{}'", name), expr.span)
            })?,
            ExprKind::NamedArg { .. } => {
                return Err(Diagnostic::new(
                    "named argument 'name: value' is only valid inside a function call",
                    expr.span,
                ));
            }
            ExprKind::TupleLit(elems) => {
                let exp_elems = match expected {
                    Some(Type::Tuple(ts)) if ts.len() == elems.len() => Some(ts),
                    _ => None,
                };
                let mut tys = Vec::new();
                for (i, e) in elems.iter().enumerate() {
                    let exp = exp_elems.map(|ts| &ts[i]);
                    tys.push(self.check_expr(e, exp)?);
                }
                Type::Tuple(tys)
            }
            ExprKind::MapLit(entries) => {
                if entries.is_empty() {
                    if let Some(Type::Map(k, v)) = expected {
                        Type::Map(k.clone(), v.clone())
                    } else {
                        return Err(Diagnostic::new(
                            "cannot infer type of empty map literal #{}; add a type annotation like `let m: Map[string, int] = #{};`",
                            expr.span,
                        ));
                    }
                } else {
                    let exp_val = match expected {
                        Some(Type::Map(_, v)) => Some(v.as_ref()),
                        _ => None,
                    };
                    let mut val_ty: Option<Type> = None;
                    for (k, v) in entries {
                        let kt = self.check_expr(k, Some(&Type::String))?;
                        if kt != Type::String {
                            return Err(Diagnostic::new(
                                format!("map literal key must be 'string', found '{}'", kt),
                                k.span,
                            ));
                        }
                        let vt = self.check_expr(v, val_ty.as_ref().or(exp_val))?;
                        if let Some(ref prev) = val_ty {
                            if vt != *prev {
                                return Err(Diagnostic::new(
                                    format!("map literal value type mismatch: expected '{}', found '{}'", prev, vt),
                                    v.span,
                                ));
                            }
                        } else {
                            val_ty = Some(vt);
                        }
                    }
                    Type::Map(Box::new(Type::String), Box::new(val_ty.unwrap()))
                }
            }
            ExprKind::SliceLit(elems) => {
                if elems.is_empty() {
                    if let Some(Type::Slice(elem_ty)) = expected {
                        Type::Slice(elem_ty.clone())
                    } else {
                        return Err(Diagnostic::new(
                            "cannot infer element type of empty slice literal; add a type annotation like `let xs: Slice[int] = [];`",
                            expr.span,
                        ));
                    }
                } else {
                    let elem_expected = match expected {
                        Some(Type::Slice(t)) => Some(t.as_ref()),
                        _ => None,
                    };
                    let first_ty = self.check_expr(&elems[0], elem_expected)?;
                    for e in &elems[1..] {
                        let ety = self.check_expr(e, Some(&first_ty))?;
                        if ety != first_ty {
                            return Err(Diagnostic::new(
                                format!("slice element type mismatch: expected '{}', found '{}'", first_ty, ety),
                                e.span,
                            ));
                        }
                    }
                    Type::Slice(Box::new(first_ty))
                }
            }
            ExprKind::StructLit { name, fields, base } => {
                let info = self.structs.get(name).cloned().ok_or_else(|| {
                    Diagnostic::new(format!("unknown struct '{}'", name), expr.span)
                })?;
                if let Some(base_expr) = base {
                    let bty = self.check_expr(base_expr, Some(&Type::Struct(name.clone())))?;
                    if bty != Type::Struct(name.clone()) {
                        return Err(Diagnostic::new(
                            format!("struct update '..base' expects '{}', found '{}'", name, bty),
                            base_expr.span,
                        ));
                    }
                } else if fields.len() != info.fields.len() {
                    return Err(Diagnostic::new(
                        format!(
                            "struct '{}' expects {} fields, got {}",
                            name,
                            info.fields.len(),
                            fields.len()
                        ),
                        expr.span,
                    ));
                }
                let mut seen = HashSet::new();
                for (fname, fexpr) in fields {
                    let Some((_, expected_fty)) = info.fields.iter().find(|(n, _)| n == fname) else {
                        return Err(Diagnostic::new(
                            format!("struct '{}' has no field '{}'", name, fname),
                            fexpr.span,
                        ));
                    };
                    if !seen.insert(fname.clone()) {
                        return Err(Diagnostic::new(
                            format!("duplicate field '{}' in struct '{}'", fname, name),
                            fexpr.span,
                        ));
                    }
                    let actual = self.check_expr(fexpr, Some(expected_fty))?;
                    if actual != *expected_fty {
                        return Err(Diagnostic::new(
                            format!(
                                "field '{}' of struct '{}' expects '{}', found '{}'",
                                fname, name, expected_fty, actual
                            ),
                            fexpr.span,
                        ));
                    }
                }
                Type::Struct(name.clone())
            }
            ExprKind::Try(inner) => {
                let ity = self.check_expr(inner, None)?;
                match ity {
                    Type::Result(ok_t, err_t) => {
                        match &self.current_ret {
                            Type::Result(_, ret_err) if ret_err == &err_t => *ok_t,
                            other => {
                                return Err(Diagnostic::new(
                                    format!(
                                        "operator '?' on Result[_, {}] requires enclosing function to return Result[_, {}], found '{}'",
                                        err_t, err_t, other
                                    ),
                                    expr.span,
                                ));
                            }
                        }
                    }
                    Type::Option(inner_t) => {
                        if !matches!(self.current_ret, Type::Option(_)) {
                            return Err(Diagnostic::new(
                                format!(
                                    "operator '?' on Option requires enclosing function to return Option[_], found '{}'",
                                    self.current_ret
                                ),
                                expr.span,
                            ));
                        }
                        *inner_t
                    }
                    other => {
                        return Err(Diagnostic::new(
                            format!("operator '?' expects Result or Option, found '{}'", other),
                            expr.span,
                        ));
                    }
                }
            }
            ExprKind::Lambda { .. } => {
                return Err(Diagnostic::new(
                    "lambdas are currently supported as arguments to slice::map, slice::filter, and slice::fold",
                    expr.span,
                ));
            }
            ExprKind::VariantLit {
                union_name,
                variant,
                payload,
            } => self.check_variant_lit(union_name.as_deref(), variant, payload, expected, expr.span)?,
            ExprKind::Call { callee, args } => self.check_call(callee, args, expected, expr.span)?,
            ExprKind::FieldAccess { object, field } => {
                let obj_ty = self.check_expr(object, None)?;
                let Type::Struct(sname) = obj_ty else {
                    return Err(Diagnostic::new(
                        format!("cannot access field '{}' on non-struct type '{}'", field, obj_ty),
                        expr.span,
                    ));
                };
                let info = &self.structs[&sname];
                let Some((_, fty)) = info.fields.iter().find(|(n, _)| n == field) else {
                    return Err(Diagnostic::new(
                        format!("struct '{}' has no field '{}'", sname, field),
                        expr.span,
                    ));
                };
                fty.clone()
            }
            ExprKind::Index { object, index } => {
                let obj_ty = self.check_expr(object, None)?;
                let Type::Slice(elem_ty) = obj_ty else {
                    return Err(Diagnostic::new(
                        format!("cannot index into non-slice type '{}'", obj_ty),
                        expr.span,
                    ));
                };
                let idx_ty = self.check_expr(index, Some(&Type::Int))?;
                if idx_ty != Type::Int {
                    return Err(Diagnostic::new(
                        format!("slice index must be 'int', found '{}'", idx_ty),
                        index.span,
                    ));
                }
                *elem_ty
            }
            ExprKind::Unary { op, expr: inner } => {
                let ity = self.check_expr(inner, None)?;
                match op {
                    UnaryOp::Neg => match ity {
                        Type::Int | Type::Float => ity,
                        _ => {
                            return Err(Diagnostic::new(
                                format!("cannot negate value of type '{}'", ity),
                                expr.span,
                            ));
                        }
                    },
                    UnaryOp::Not => {
                        if ity != Type::Bool {
                            return Err(Diagnostic::new(
                                format!("logical '!' expects 'bool', found '{}'", ity),
                                expr.span,
                            ));
                        }
                        Type::Bool
                    }
                }
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let lty = self.check_expr(lhs, None)?;
                let rty = self.check_expr(rhs, Some(&lty))?;
                match op {
                    BinaryOp::Add => {
                        if lty == rty && matches!(lty, Type::Int | Type::Float | Type::String) {
                            lty
                        } else {
                            return Err(Diagnostic::new(
                                format!("operator '+' not supported for '{}' and '{}'", lty, rty),
                                expr.span,
                            ));
                        }
                    }
                    BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div => {
                        if lty == rty && matches!(lty, Type::Int | Type::Float) {
                            lty
                        } else {
                            return Err(Diagnostic::new(
                                format!("arithmetic operator not supported for '{}' and '{}'", lty, rty),
                                expr.span,
                            ));
                        }
                    }
                    BinaryOp::Mod => {
                        if lty == Type::Int && rty == Type::Int {
                            Type::Int
                        } else {
                            return Err(Diagnostic::new(
                                format!("operator '%' expects 'int', found '{}' and '{}'", lty, rty),
                                expr.span,
                            ));
                        }
                    }
                    BinaryOp::Eq | BinaryOp::Neq => {
                        if lty == rty && matches!(lty, Type::Int | Type::Float | Type::Bool | Type::String) {
                            Type::Bool
                        } else {
                            return Err(Diagnostic::new(
                                format!("cannot compare '{}' and '{}'", lty, rty),
                                expr.span,
                            ));
                        }
                    }
                    BinaryOp::Lt | BinaryOp::LtEq | BinaryOp::Gt | BinaryOp::GtEq => {
                        if lty == rty && matches!(lty, Type::Int | Type::Float) {
                            Type::Bool
                        } else {
                            return Err(Diagnostic::new(
                                format!("ordering comparison not supported for '{}' and '{}'", lty, rty),
                                expr.span,
                            ));
                        }
                    }
                    BinaryOp::And | BinaryOp::Or => {
                        if lty == Type::Bool && rty == Type::Bool {
                            Type::Bool
                        } else {
                            return Err(Diagnostic::new(
                                format!("logical operator expects 'bool', found '{}' and '{}'", lty, rty),
                                expr.span,
                            ));
                        }
                    }
                }
            }
            ExprKind::Match { scrutinee, arms } => {
                self.check_match(scrutinee, arms, expected, expr.span)?
            }
            ExprKind::Block(blk) => self.check_block(blk, expected)?,
        };

        self.expr_types.insert((expr.span.start, expr.span.end), ty.clone());
        Ok(ty)
    }

    fn check_variant_lit(
        &mut self,
        union_name: Option<&str>,
        variant: &str,
        payload: &VariantInit,
        expected: Option<&Type>,
        span: Span,
    ) -> Result<Type, Diagnostic> {
        // Prelude Option / Result constructors
        if union_name.is_none() {
            match variant {
                "Some" => {
                    let VariantInit::Tuple(inner) = payload else {
                        return Err(Diagnostic::new("Some expects a single argument: Some(value)", span));
                    };
                    let inner_exp = match expected {
                        Some(Type::Option(t)) => Some(t.as_ref()),
                        _ => None,
                    };
                    let ity = self.check_expr(inner, inner_exp)?;
                    self.option_types.insert(ity.clone());
                    return Ok(Type::Option(Box::new(ity)));
                }
                "None" => {
                    if let Some(Type::Option(t)) = expected {
                        self.option_types.insert(t.as_ref().clone());
                        return Ok(Type::Option(t.clone()));
                    }
                    return Err(Diagnostic::new(
                        "cannot infer type of 'None'; add a type annotation like `let x: Option[int] = None;`",
                        span,
                    ));
                }
                "Ok" => {
                    let VariantInit::Tuple(inner) = payload else {
                        return Err(Diagnostic::new("Ok expects a single argument: Ok(value)", span));
                    };
                    let Some(Type::Result(ok_t, err_t)) = expected else {
                        return Err(Diagnostic::new(
                            "cannot infer error type of 'Ok(...)'; annotate as Result[T, E] or return from a Result-returning function",
                            span,
                        ));
                    };
                    let ity = self.check_expr(inner, Some(ok_t))?;
                    if ity != **ok_t {
                        return Err(Diagnostic::new(
                            format!("Ok payload mismatch: expected '{}', found '{}'", ok_t, ity),
                            inner.span,
                        ));
                    }
                    self.result_types.insert((ok_t.as_ref().clone(), err_t.as_ref().clone()));
                    return Ok(Type::Result(ok_t.clone(), err_t.clone()));
                }
                "Err" => {
                    let VariantInit::Tuple(inner) = payload else {
                        return Err(Diagnostic::new("Err expects a single argument: Err(value)", span));
                    };
                    let Some(Type::Result(ok_t, err_t)) = expected else {
                        return Err(Diagnostic::new(
                            "cannot infer ok type of 'Err(...)'; annotate as Result[T, E] or return from a Result-returning function",
                            span,
                        ));
                    };
                    let ity = self.check_expr(inner, Some(err_t))?;
                    if ity != **err_t {
                        return Err(Diagnostic::new(
                            format!("Err payload mismatch: expected '{}', found '{}'", err_t, ity),
                            inner.span,
                        ));
                    }
                    self.result_types.insert((ok_t.as_ref().clone(), err_t.as_ref().clone()));
                    return Ok(Type::Result(ok_t.clone(), err_t.clone()));
                }
                _ => {
                    return Err(Diagnostic::new(
                        format!("unknown variant constructor '{}'", variant),
                        span,
                    ));
                }
            }
        }

        // User-defined union: UnionName::Variant
        let uname = union_name.unwrap();
        let uinfo = self.unions.get(uname).cloned().ok_or_else(|| {
            Diagnostic::new(format!("unknown union '{}'", uname), span)
        })?;
        let Some(vinfo) = uinfo.variants.iter().find(|v| v.name == variant) else {
            return Err(Diagnostic::new(
                format!("union '{}' has no variant '{}'", uname, variant),
                span,
            ));
        };
        match (&vinfo.payload, payload) {
            (VariantInfoPayload::Unit, VariantInit::Unit) => {}
            (VariantInfoPayload::Tuple(expected_ty), VariantInit::Tuple(expr)) => {
                let actual = self.check_expr(expr, Some(expected_ty))?;
                if actual != *expected_ty {
                    return Err(Diagnostic::new(
                        format!(
                            "variant '{}::{}' expects '{}', found '{}'",
                            uname, variant, expected_ty, actual
                        ),
                        expr.span,
                    ));
                }
            }
            (VariantInfoPayload::Struct(expected_fields), VariantInit::Struct(inits)) => {
                if inits.len() != expected_fields.len() {
                    return Err(Diagnostic::new(
                        format!(
                            "variant '{}::{}' expects {} fields, got {}",
                            uname,
                            variant,
                            expected_fields.len(),
                            inits.len()
                        ),
                        span,
                    ));
                }
                for (fname, fexpr) in inits {
                    let Some((_, exp_ty)) = expected_fields.iter().find(|(n, _)| n == fname) else {
                        return Err(Diagnostic::new(
                            format!("variant '{}::{}' has no field '{}'", uname, variant, fname),
                            fexpr.span,
                        ));
                    };
                    let actual = self.check_expr(fexpr, Some(exp_ty))?;
                    if actual != *exp_ty {
                        return Err(Diagnostic::new(
                            format!(
                                "field '{}' of '{}::{}' expects '{}', found '{}'",
                                fname, uname, variant, exp_ty, actual
                            ),
                            fexpr.span,
                        ));
                    }
                }
            }
            _ => {
                return Err(Diagnostic::new(
                    format!("payload kind mismatch for variant '{}::{}'", uname, variant),
                    span,
                ));
            }
        }
        Ok(Type::Union(uname.to_string()))
    }

    fn check_call(
        &mut self,
        callee: &str,
        args: &[Expr],
        expected: Option<&Type>,
        span: Span,
    ) -> Result<Type, Diagnostic> {
        // Built-in prelude & std/* functions
        match callee {
            "println" | "print" | "eprintln" | "io::write_stdout" | "io::write_stderr" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(format!("{} expects 1 argument", callee), span));
                }
                let ty = self.check_expr(&args[0], Some(&Type::String))?;
                if ty != Type::String {
                    return Err(Diagnostic::new(
                        format!("{} expects 'string', found '{}'", callee, ty),
                        args[0].span,
                    ));
                }
                return Ok(Type::Unit);
            }
            "__to_str" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new("__to_str expects 1 argument", span));
                }
                let ty = self.check_expr(&args[0], None)?;
                if !matches!(ty, Type::Int | Type::Float | Type::Bool | Type::String) {
                    return Err(Diagnostic::new(
                        format!("cannot interpolate value of type '{}'", ty),
                        args[0].span,
                    ));
                }
                return Ok(Type::String);
            }
            "assert" => {
                return self.check_fixed_call(callee, args, &[Type::Bool], Type::Unit, span);
            }
            "assert_eq" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("assert_eq expects 2 arguments", span));
                }
                let a = self.check_expr(&args[0], None)?;
                let b = self.check_expr(&args[1], Some(&a))?;
                if a != b {
                    return Err(Diagnostic::new(
                        format!("assert_eq type mismatch: '{}' vs '{}'", a, b),
                        span,
                    ));
                }
                return Ok(Type::Unit);
            }
            // std/fs::each_line (streaming O(1) memory)
            "fs::each_line" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("fs::each_line expects 2 arguments (path, |line| body)", span));
                }
                let pty = self.check_expr(&args[0], Some(&Type::String))?;
                if pty != Type::String {
                    return Err(Diagnostic::new("fs::each_line path must be 'string'", args[0].span));
                }
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new("fs::each_line expects a lambda |line| { ... }", args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new("fs::each_line lambda expects 1 parameter |line|", args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), Type::String);
                self.check_expr(body, None)?;
                self.pop_scope();
                self.result_types.insert((Type::Unit, Type::String));
                return Ok(Type::Result(Box::new(Type::Unit), Box::new(Type::String)));
            }
            // std/json
            "json::is_valid" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::Bool, span);
            }
            // std/runner
            "runner::is_dry_run" => {
                return self.check_fixed_call(callee, args, &[], Type::Bool, span);
            }
            "runner::is_headless" => {
                return self.check_fixed_call(callee, args, &[], Type::Bool, span);
            }
            "runner::sample_limit" => {
                self.option_types.insert(Type::Int);
                return self.check_fixed_call(
                    callee,
                    args,
                    &[],
                    Type::Option(Box::new(Type::Int)),
                    span,
                );
            }
            "runner::dlq_path" => {
                return self.check_fixed_call(callee, args, &[], Type::String, span);
            }
            "runner::dlq_write" => {
                self.result_types.insert((Type::Unit, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(Type::Unit), Box::new(Type::String)),
                    span,
                );
            }
            "runner::mask_secret" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::String, span);
            }
            "runner::retry" => {
                if args.len() != 3 {
                    return Err(Diagnostic::new(
                        "runner::retry expects 3 arguments (attempts, backoff_ms, || Result[T, E])",
                        span,
                    ));
                }
                let aty = self.check_expr(&args[0], Some(&Type::Int))?;
                let bty = self.check_expr(&args[1], Some(&Type::Int))?;
                if aty != Type::Int || bty != Type::Int {
                    return Err(Diagnostic::new(
                        "runner::retry attempts and backoff_ms must be 'int'",
                        span,
                    ));
                }
                let ExprKind::Lambda { params, body } = &args[2].kind else {
                    return Err(Diagnostic::new(
                        "runner::retry expects a 0-arg lambda || expr returning Result[T, E]",
                        args[2].span,
                    ));
                };
                if !params.is_empty() {
                    return Err(Diagnostic::new(
                        "runner::retry lambda expects 0 parameters: || expr",
                        args[2].span,
                    ));
                }
                let rty = self.check_expr(body, expected)?;
                if !matches!(rty, Type::Result(_, _)) {
                    return Err(Diagnostic::new(
                        format!("runner::retry lambda must return Result[T, E], found '{}'", rty),
                        body.span,
                    ));
                }
                return Ok(rty);
            }
            // std/sqlite
            "sqlite::exec" => {
                self.result_types.insert((Type::Int, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(Type::Int), Box::new(Type::String)),
                    span,
                );
            }
            "sqlite::exec_params" => {
                self.result_types.insert((Type::Int, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[
                        Type::String,
                        Type::String,
                        Type::Slice(Box::new(Type::String)),
                    ],
                    Type::Result(Box::new(Type::Int), Box::new(Type::String)),
                    span,
                );
            }
            "sqlite::query_json" => {
                let slice_str = Type::Slice(Box::new(Type::String));
                self.result_types.insert((slice_str.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String, slice_str.clone()],
                    Type::Result(Box::new(slice_str), Box::new(Type::String)),
                    span,
                );
            }
            "sqlite::query_scalar" => {
                self.option_types.insert(Type::String);
                let opt_str = Type::Option(Box::new(Type::String));
                self.result_types.insert((opt_str.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[
                        Type::String,
                        Type::String,
                        Type::Slice(Box::new(Type::String)),
                    ],
                    Type::Result(Box::new(opt_str), Box::new(Type::String)),
                    span,
                );
            }
            "json::stringify_string" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::String, span);
            }
            "json::stringify_map" => {
                let map_str = Type::Map(Box::new(Type::String), Box::new(Type::String));
                return self.check_fixed_call(callee, args, &[map_str], Type::String, span);
            }
            "json::stringify_slice" => {
                let slice_str = Type::Slice(Box::new(Type::String));
                return self.check_fixed_call(callee, args, &[slice_str], Type::String, span);
            }
            "json::get_string" => {
                self.option_types.insert(Type::String);
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Option(Box::new(Type::String)),
                    span,
                );
            }
            "json::get_int" => {
                self.option_types.insert(Type::Int);
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Option(Box::new(Type::Int)),
                    span,
                );
            }
            "json::get_float" => {
                self.option_types.insert(Type::Float);
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Option(Box::new(Type::Float)),
                    span,
                );
            }
            "json::get_bool" => {
                self.option_types.insert(Type::Bool);
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Option(Box::new(Type::Bool)),
                    span,
                );
            }
            "json::get_path" => {
                self.option_types.insert(Type::String);
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Option(Box::new(Type::String)),
                    span,
                );
            }
            "csv::decode" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("csv::decode expects 2 arguments (content, sep)", span));
                }
                let cty = self.check_expr(&args[0], Some(&Type::String))?;
                let sty = self.check_expr(&args[1], Some(&Type::String))?;
                if cty != Type::String || sty != Type::String {
                    return Err(Diagnostic::new("csv::decode expects (string, string)", span));
                }
                if let Some(Type::Result(ok_ty, err_ty)) = expected {
                    if **err_ty != Type::String {
                        return Err(Diagnostic::new("csv::decode returns Result[Slice[T], string]", span));
                    }
                    if matches!(ok_ty.as_ref(), Type::Slice(_)) {
                        self.result_types.insert(((**ok_ty).clone(), Type::String));
                        return Ok(Type::Result(ok_ty.clone(), Box::new(Type::String)));
                    }
                }
                return Err(Diagnostic::new(
                    "cannot infer target type of csv::decode(); add a type annotation like `let rows: Result[Slice[Sale], string] = csv::decode(text, \",\");`",
                    span,
                ));
            }
            "csv::encode" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("csv::encode expects 2 arguments (rows, sep)", span));
                }
                let rty = self.check_expr(&args[0], None)?;
                if !matches!(rty, Type::Slice(_)) {
                    return Err(Diagnostic::new(format!("csv::encode expects Slice[T], found {}", rty), args[0].span));
                }
                let sty = self.check_expr(&args[1], Some(&Type::String))?;
                if sty != Type::String {
                    return Err(Diagnostic::new("csv::encode separator must be 'string'", args[1].span));
                }
                self.result_types.insert((Type::String, Type::String));
                return Ok(Type::Result(Box::new(Type::String), Box::new(Type::String)));
            }
            "csv::stream_file" => {
                if args.len() != 3 {
                    return Err(Diagnostic::new("csv::stream_file expects 3 arguments (path, sep, |row| body)", span));
                }
                let pty = self.check_expr(&args[0], Some(&Type::String))?;
                let sty = self.check_expr(&args[1], Some(&Type::String))?;
                if pty != Type::String || sty != Type::String {
                    return Err(Diagnostic::new("csv::stream_file path and sep must be 'string'", span));
                }
                let ExprKind::Lambda { params, body } = &args[2].kind else {
                    return Err(Diagnostic::new("csv::stream_file expects a lambda |row| { ... }", args[2].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new("csv::stream_file lambda expects 1 parameter |row|", args[2].span));
                }
                let row_ty = Type::Map(Box::new(Type::String), Box::new(Type::String));
                self.push_scope();
                self.define_var(params[0].clone(), row_ty);
                self.check_expr(body, None)?;
                self.pop_scope();
                self.result_types.insert((Type::Unit, Type::String));
                return Ok(Type::Result(Box::new(Type::Unit), Box::new(Type::String)));
            }
            "json::stream_ndjson" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("json::stream_ndjson expects 2 arguments (path, |line| body)", span));
                }
                let pty = self.check_expr(&args[0], Some(&Type::String))?;
                if pty != Type::String {
                    return Err(Diagnostic::new("json::stream_ndjson path must be 'string'", args[0].span));
                }
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new("json::stream_ndjson expects a lambda |line| { ... }", args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new("json::stream_ndjson lambda expects 1 parameter |line|", args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), Type::String);
                self.check_expr(body, None)?;
                self.pop_scope();
                self.result_types.insert((Type::Unit, Type::String));
                return Ok(Type::Result(Box::new(Type::Unit), Box::new(Type::String)));
            }
            "json::parse_array" | "json::keys" => {
                let s_str = Type::Slice(Box::new(Type::String));
                self.result_types.insert((s_str.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(s_str), Box::new(Type::String)),
                    span,
                );
            }
            "json::get_array" => {
                let s_str = Type::Slice(Box::new(Type::String));
                self.option_types.insert(s_str.clone());
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Option(Box::new(s_str)),
                    span,
                );
            }
            "json::merge" => {
                self.result_types.insert((Type::String, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(Type::String), Box::new(Type::String)),
                    span,
                );
            }
            "json::encode" | "json::encode_pretty" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(format!("{} expects 1 argument", callee), span));
                }
                let _ = self.check_expr(&args[0], None)?;
                return Ok(Type::String);
            }
            "json::decode" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new("json::decode expects 1 argument", span));
                }
                let arg_ty = self.check_expr(&args[0], Some(&Type::String))?;
                if arg_ty != Type::String {
                    return Err(Diagnostic::new(
                        format!("json::decode expects string, found {}", arg_ty),
                        span,
                    ));
                }
                if let Some(Type::Result(ok_ty, err_ty)) = expected {
                    if **err_ty != Type::String {
                        return Err(Diagnostic::new(
                            format!("json::decode returns Result[T, string], found err type {}", err_ty),
                            span,
                        ));
                    }
                    self.result_types.insert(((**ok_ty).clone(), Type::String));
                    return Ok(Type::Result(ok_ty.clone(), Box::new(Type::String)));
                }
                return Err(Diagnostic::new(
                    "cannot infer target type of json::decode(); add a type annotation like `let res: Result[MyStruct, string] = json::decode(s);`",
                    span,
                ));
            }
            // std/tui
            "tui::bold" | "tui::dim" | "tui::italic" | "tui::underline" | "tui::box_rounded" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::String, span);
            }
            "tui::fg" | "tui::bg" => {
                return self.check_fixed_call(callee, args, &[Type::String, Type::String], Type::String, span);
            }
            "tui::progress_bar" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::Int, Type::Int, Type::Int],
                    Type::String,
                    span,
                );
            }
            "tui::table" => {
                let s_str = Type::Slice(Box::new(Type::String));
                let s_rows = Type::Slice(Box::new(s_str.clone()));
                return self.check_fixed_call(callee, args, &[s_str, s_rows], Type::String, span);
            }
            "tui::enter_alt_screen"
            | "tui::leave_alt_screen"
            | "tui::clear"
            | "tui::hide_cursor"
            | "tui::show_cursor" => {
                return self.check_fixed_call(callee, args, &[], Type::Unit, span);
            }
            "tui::read_key" => {
                return self.check_fixed_call(callee, args, &[], Type::String, span);
            }
            "tui::read_key_timeout" => {
                return self.check_fixed_call(callee, args, &[Type::Int], Type::String, span);
            }
            "tui::render" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::Unit, span);
            }
            "tui::term_width" | "tui::term_height" => {
                return self.check_fixed_call(callee, args, &[], Type::Int, span);
            }
            "tui::fg_hex" | "tui::bg_hex" | "tui::badge" | "tui::input" => {
                return self.check_fixed_call(callee, args, &[Type::String, Type::String], Type::String, span);
            }
            "tui::panel" | "tui::hstack" | "tui::vstack" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String, Type::Int],
                    Type::String,
                    span,
                );
            }
            "tui::spinner" => {
                return self.check_fixed_call(callee, args, &[Type::Int], Type::String, span);
            }
            "tui::list" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::Slice(Box::new(Type::String)), Type::Int],
                    Type::String,
                    span,
                );
            }
            "tui::markdown" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::String, span);
            }
            "tui::confirm" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::Bool, span);
            }
            "tui::select" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::Slice(Box::new(Type::String))],
                    Type::Int,
                    span,
                );
            }
            "tui::sparkline" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::Slice(Box::new(Type::Int))],
                    Type::String,
                    span,
                );
            }
            "tui::bar_chart" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[
                        Type::Slice(Box::new(Type::String)),
                        Type::Slice(Box::new(Type::Int)),
                        Type::Int,
                    ],
                    Type::String,
                    span,
                );
            }
            "tui::gauge" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::Int, Type::Int, Type::Int, Type::String],
                    Type::String,
                    span,
                );
            }
            "tui::tabs" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::Slice(Box::new(Type::String)), Type::Int],
                    Type::String,
                    span,
                );
            }
            "tui::kpi" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String, Type::String, Type::String],
                    Type::String,
                    span,
                );
            }
            "tui::status_bar" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String, Type::Int],
                    Type::String,
                    span,
                );
            }
            "tui::divider" => {
                return self.check_fixed_call(callee, args, &[Type::Int], Type::String, span);
            }
            "tui::log_view" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::Slice(Box::new(Type::String)), Type::Int],
                    Type::String,
                    span,
                );
            }
            "tui::toast" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::String,
                    span,
                );
            }
            "tui::callout" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String, Type::String],
                    Type::String,
                    span,
                );
            }
            "tui::pad" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::Int, Type::Int],
                    Type::String,
                    span,
                );
            }
            "tui::center" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::Int],
                    Type::String,
                    span,
                );
            }
            "tui::password" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::String, span);
            }
            "tui::multi_select" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::Slice(Box::new(Type::String))],
                    Type::Slice(Box::new(Type::Int)),
                    span,
                );
            }
            "tui::render_image" => {
                self.result_types.insert((Type::String, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::Int],
                    Type::Result(Box::new(Type::String), Box::new(Type::String)),
                    span,
                );
            }
            "tui::play_gif" => {
                self.result_types.insert((Type::Unit, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::Int, Type::Int],
                    Type::Result(Box::new(Type::Unit), Box::new(Type::String)),
                    span,
                );
            }
            "int_to_string" => {
                return self.check_fixed_call(callee, args, &[Type::Int], Type::String, span);
            }
            "float_to_string" => {
                return self.check_fixed_call(callee, args, &[Type::Float], Type::String, span);
            }
            "bool_to_string" => {
                return self.check_fixed_call(callee, args, &[Type::Bool], Type::String, span);
            }
            // std/str
            "str_concat" | "str::concat" => {
                return self.check_fixed_call(callee, args, &[Type::String, Type::String], Type::String, span);
            }
            "str_len" | "str::len" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::Int, span);
            }
            "str::trim" | "str::to_lower" | "str::to_upper" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::String, span);
            }
            "str::split" | "csv::parse_line" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Slice(Box::new(Type::String)),
                    span,
                );
            }
            "str::join" | "csv::format_row" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::Slice(Box::new(Type::String)), Type::String],
                    Type::String,
                    span,
                );
            }
            "csv::parse_with_headers" => {
                let map_str = Type::Map(Box::new(Type::String), Box::new(Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Slice(Box::new(map_str)),
                    span,
                );
            }
            "str::contains" | "str::starts_with" | "str::ends_with" => {
                return self.check_fixed_call(callee, args, &[Type::String, Type::String], Type::Bool, span);
            }
            "str::replace" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String, Type::String],
                    Type::String,
                    span,
                );
            }
            "str::slice" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::Int, Type::Int],
                    Type::String,
                    span,
                );
            }
            "str::pad_left" | "str::pad_right" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::Int, Type::String],
                    Type::String,
                    span,
                );
            }
            "str::parse_int" => {
                self.result_types.insert((Type::Int, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(Type::Int), Box::new(Type::String)),
                    span,
                );
            }
            "str::parse_float" => {
                self.result_types.insert((Type::Float, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(Type::Float), Box::new(Type::String)),
                    span,
                );
            }
            // std/fs
            "fs::read_to_string" => {
                self.result_types.insert((Type::String, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(Type::String), Box::new(Type::String)),
                    span,
                );
            }
            "fs::write_string" | "fs::append_string" => {
                self.result_types.insert((Type::Unit, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(Type::Unit), Box::new(Type::String)),
                    span,
                );
            }
            "fs::exists" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::Bool, span);
            }
            "fs::remove" => {
                self.result_types.insert((Type::Unit, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(Type::Unit), Box::new(Type::String)),
                    span,
                );
            }
            "fs::read_lines" | "fs::glob" | "fs::list_dir" => {
                let s_str = Type::Slice(Box::new(Type::String));
                self.result_types.insert((s_str.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(s_str), Box::new(Type::String)),
                    span,
                );
            }
            "fs::write_lines" => {
                self.result_types.insert((Type::Unit, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::Slice(Box::new(Type::String))],
                    Type::Result(Box::new(Type::Unit), Box::new(Type::String)),
                    span,
                );
            }
            // option / result helpers (opt:: and res:: kept as aliases)
            "option::unwrap_or" | "opt::unwrap_or" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new(format!("{} expects 2 arguments (opt, default)", callee), span));
                }
                let oty = self.check_expr(&args[0], None)?;
                let Type::Option(inner) = oty else {
                    return Err(Diagnostic::new(format!("{} expects Option[T], found '{}'", callee, oty), args[0].span));
                };
                let dty = self.check_expr(&args[1], Some(&inner))?;
                if dty != *inner {
                    return Err(Diagnostic::new(format!("{} default mismatch: expected '{}', found '{}'", callee, inner, dty), args[1].span));
                }
                return Ok(*inner);
            }
            "option::is_some" | "opt::is_some" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(format!("{} expects 1 argument", callee), span));
                }
                let oty = self.check_expr(&args[0], None)?;
                if !matches!(oty, Type::Option(_)) {
                    return Err(Diagnostic::new(format!("{} expects Option[T], found '{}'", callee, oty), args[0].span));
                }
                return Ok(Type::Bool);
            }
            "option::map" | "opt::map" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new(format!("{} expects 2 arguments (opt, |x| expr)", callee), span));
                }
                let oty = self.check_expr(&args[0], None)?;
                let Type::Option(inner) = oty else {
                    return Err(Diagnostic::new(format!("{} expects Option[T], found '{}'", callee, oty), args[0].span));
                };
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new(format!("{} expects a lambda |x| expr", callee), args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new(format!("{} lambda expects 1 parameter", callee), args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), *inner);
                let out_ty = self.check_expr(body, None)?;
                self.pop_scope();
                self.option_types.insert(out_ty.clone());
                return Ok(Type::Option(Box::new(out_ty)));
            }
            "result::map" | "res::map" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new(format!("{} expects 2 arguments (res, |x| expr)", callee), span));
                }
                let rty = self.check_expr(&args[0], None)?;
                let Type::Result(ok_ty, err_ty) = rty else {
                    return Err(Diagnostic::new(format!("{} expects Result[T, E], found '{}'", callee, rty), args[0].span));
                };
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new(format!("{} expects a lambda |x| expr", callee), args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new(format!("{} lambda expects 1 parameter", callee), args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), *ok_ty);
                let out_ty = self.check_expr(body, None)?;
                self.pop_scope();
                self.result_types.insert((out_ty.clone(), (*err_ty).clone()));
                return Ok(Type::Result(Box::new(out_ty), err_ty));
            }
            "result::map_err" | "res::map_err" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new(format!("{} expects 2 arguments (res, |e| expr)", callee), span));
                }
                let rty = self.check_expr(&args[0], None)?;
                let Type::Result(ok_ty, err_ty) = rty else {
                    return Err(Diagnostic::new(format!("{} expects Result[T, E], found '{}'", callee, rty), args[0].span));
                };
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new(format!("{} expects a lambda |e| expr", callee), args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new(format!("{} lambda expects 1 parameter", callee), args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), *err_ty);
                let out_err = self.check_expr(body, None)?;
                self.pop_scope();
                self.result_types.insert(((*ok_ty).clone(), out_err.clone()));
                return Ok(Type::Result(ok_ty, Box::new(out_err)));
            }
            "result::unwrap_or" | "res::unwrap_or" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new(format!("{} expects 2 arguments (res, default)", callee), span));
                }
                let rty = self.check_expr(&args[0], None)?;
                let Type::Result(ok_t, _) = rty else {
                    return Err(Diagnostic::new(format!("{} expects Result[T, E], found '{}'", callee, rty), args[0].span));
                };
                let dty = self.check_expr(&args[1], Some(&ok_t))?;
                if dty != *ok_t {
                    return Err(Diagnostic::new(format!("{} default mismatch: expected '{}', found '{}'", callee, ok_t, dty), args[1].span));
                }
                return Ok(*ok_t);
            }
            "result::is_ok" | "res::is_ok" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(format!("{} expects 1 argument", callee), span));
                }
                let rty = self.check_expr(&args[0], None)?;
                if !matches!(rty, Type::Result(_, _)) {
                    return Err(Diagnostic::new(format!("{} expects Result[T, E], found '{}'", callee, rty), args[0].span));
                }
                return Ok(Type::Bool);
            }
            // std/io
            "io::read_line" => {
                self.option_types.insert(Type::String);
                return self.check_fixed_call(
                    callee,
                    args,
                    &[],
                    Type::Option(Box::new(Type::String)),
                    span,
                );
            }
            "io::read_stdin" => {
                self.result_types.insert((Type::String, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[],
                    Type::Result(Box::new(Type::String), Box::new(Type::String)),
                    span,
                );
            }
            // std/env
            "env::args" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[],
                    Type::Slice(Box::new(Type::String)),
                    span,
                );
            }
            "env::var" => {
                self.option_types.insert(Type::String);
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Option(Box::new(Type::String)),
                    span,
                );
            }
            "env::cwd" => {
                self.result_types.insert((Type::String, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[],
                    Type::Result(Box::new(Type::String), Box::new(Type::String)),
                    span,
                );
            }
            "env::exit" => {
                return self.check_fixed_call(callee, args, &[Type::Int], Type::Unit, span);
            }
            // std/path
            "path::join" => {
                return self.check_fixed_call(callee, args, &[Type::String, Type::String], Type::String, span);
            }
            "path::basename" | "path::dirname" | "path::extension" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::String, span);
            }
            // std/time
            "time::now_unix_ms" => {
                return self.check_fixed_call(callee, args, &[], Type::Int, span);
            }
            "time::elapsed_ms" => {
                return self.check_fixed_call(callee, args, &[Type::Int], Type::Int, span);
            }
            "time::sleep_ms" => {
                return self.check_fixed_call(callee, args, &[Type::Int], Type::Unit, span);
            }
            "time::now_iso" => {
                return self.check_fixed_call(callee, args, &[], Type::String, span);
            }
            "time::format_unix" => {
                return self.check_fixed_call(callee, args, &[Type::Int, Type::String], Type::String, span);
            }
            "time::parse_iso" => {
                self.result_types.insert((Type::Int, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(Type::Int), Box::new(Type::String)),
                    span,
                );
            }
            // std/regex
            "regex::is_match" => {
                self.result_types.insert((Type::Bool, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(Type::Bool), Box::new(Type::String)),
                    span,
                );
            }
            "regex::find" => {
                let opt_s = Type::Option(Box::new(Type::String));
                self.option_types.insert(Type::String);
                self.result_types.insert((opt_s.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(opt_s), Box::new(Type::String)),
                    span,
                );
            }
            "regex::find_all" => {
                let s_str = Type::Slice(Box::new(Type::String));
                self.result_types.insert((s_str.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(s_str), Box::new(Type::String)),
                    span,
                );
            }
            "regex::replace_all" => {
                self.result_types.insert((Type::String, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String, Type::String],
                    Type::Result(Box::new(Type::String), Box::new(Type::String)),
                    span,
                );
            }
            // std/hash
            "hash::sha256" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::String, span);
            }
            "hash::fnv1a" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::Int, span);
            }
            // std/base64
            "base64::encode" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::String, span);
            }
            "base64::decode" => {
                self.result_types.insert((Type::String, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(Type::String), Box::new(Type::String)),
                    span,
                );
            }
            // std/id
            "id::ulid" | "id::uuid_v4" => {
                return self.check_fixed_call(callee, args, &[], Type::String, span);
            }
            // std/env additions
            "env::require" => {
                self.result_types.insert((Type::String, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(Type::String), Box::new(Type::String)),
                    span,
                );
            }
            "env::set" => {
                return self.check_fixed_call(callee, args, &[Type::String, Type::String], Type::Unit, span);
            }
            "fs::mkdir" => {
                let specs: [(&str, Type, Option<Expr>); 2] = [
                    ("path", Type::String, None),
                    ("recursive", Type::Bool, Some(Expr { kind: ExprKind::BoolLit(false), span })),
                ];
                let resolved = self.resolve_named_typed_args(callee, args, &specs, span)?;
                self.resolved_calls.insert((span.start, span.end), resolved);
                self.result_types.insert((Type::Unit, Type::String));
                return Ok(Type::Result(Box::new(Type::Unit), Box::new(Type::String)));
            }
            "fs::copy" | "fs::rename" | "fs::chmod" => {
                self.result_types.insert((Type::Unit, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(Type::Unit), Box::new(Type::String)),
                    span,
                );
            }
            "process::stream" => {
                let specs: [(&str, Type, Option<Expr>); 2] = [
                    ("cmd", Type::String, None),
                    ("dir", Type::String, Some(Expr { kind: ExprKind::StrLit(String::new()), span })),
                ];
                let resolved = self.resolve_named_typed_args(callee, args, &specs, span)?;
                self.resolved_calls.insert((span.start, span.end), resolved);
                self.result_types.insert((Type::Unit, Type::String));
                return Ok(Type::Result(Box::new(Type::Unit), Box::new(Type::String)));
            }
            "process::which" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::Bool, span);
            }
            "env::load_dotenv" => {
                self.result_types.insert((Type::Unit, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(Type::Unit), Box::new(Type::String)),
                    span,
                );
            }
            // std/ssh
            "ssh::exec" => {
                self.result_types.insert((Type::String, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(Type::String), Box::new(Type::String)),
                    span,
                );
            }
            "ssh::upload" | "ssh::download" => {
                self.result_types.insert((Type::Unit, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String, Type::String],
                    Type::Result(Box::new(Type::Unit), Box::new(Type::String)),
                    span,
                );
            }
            // std/ai
            "ai::chat" => {
                let param_names = ["model", "prompt", "system", "url", "api_key"];
                let defaults: [Option<&str>; 5] = [None, None, Some(""), Some(""), Some("")];
                let resolved = self.resolve_named_str_args(callee, args, &param_names, &defaults, span)?;
                self.resolved_calls.insert((span.start, span.end), resolved);
                self.result_types.insert((Type::String, Type::String));
                return Ok(Type::Result(Box::new(Type::String), Box::new(Type::String)));
            }
            "ai::extract" => {
                let param_specs: [(&str, Type, Option<Expr>); 6] = [
                    ("model", Type::String, None),
                    ("prompt", Type::String, None),
                    ("system", Type::String, Some(Expr { kind: ExprKind::StrLit(String::new()), span })),
                    ("url", Type::String, Some(Expr { kind: ExprKind::StrLit(String::new()), span })),
                    ("api_key", Type::String, Some(Expr { kind: ExprKind::StrLit(String::new()), span })),
                    ("retries", Type::Int, Some(Expr { kind: ExprKind::IntLit(0), span })),
                ];
                let resolved = self.resolve_named_typed_args(callee, args, &param_specs, span)?;
                self.resolved_calls.insert((span.start, span.end), resolved);
                if let Some(Type::Result(ok_ty, err_ty)) = expected {
                    if **err_ty != Type::String {
                        return Err(Diagnostic::new("ai::extract returns Result[T, string]", span));
                    }
                    self.result_types.insert(((**ok_ty).clone(), Type::String));
                    return Ok(Type::Result(ok_ty.clone(), Box::new(Type::String)));
                }
                return Err(Diagnostic::new(
                    "cannot infer target type of ai::extract(); add a type annotation like `let res: Result[Expense, string] = ai::extract(...);`",
                    span,
                ));
            }
            "ai::chat_cached" => {
                let param_specs: [(&str, Type, Option<Expr>); 8] = [
                    ("cache_db", Type::String, None),
                    ("model", Type::String, None),
                    ("prompt", Type::String, None),
                    ("system", Type::String, Some(Expr { kind: ExprKind::StrLit(String::new()), span })),
                    ("url", Type::String, Some(Expr { kind: ExprKind::StrLit(String::new()), span })),
                    ("api_key", Type::String, Some(Expr { kind: ExprKind::StrLit(String::new()), span })),
                    ("tag", Type::String, Some(Expr { kind: ExprKind::StrLit("default".to_string()), span })),
                    ("expire", Type::Int, Some(Expr { kind: ExprKind::IntLit(0), span })),
                ];
                let resolved = self.resolve_named_typed_args(callee, args, &param_specs, span)?;
                self.resolved_calls.insert((span.start, span.end), resolved);
                self.result_types.insert((Type::String, Type::String));
                return Ok(Type::Result(Box::new(Type::String), Box::new(Type::String)));
            }
            "ai::cache_clear" => {
                self.result_types.insert((Type::Int, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(Type::Int), Box::new(Type::String)),
                    span,
                );
            }
            "ai::cache_clear_tag" => {
                self.result_types.insert((Type::Int, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(Type::Int), Box::new(Type::String)),
                    span,
                );
            }
            "ai::embed" => {
                let param_names = ["model", "text", "url", "api_key"];
                let defaults: [Option<&str>; 4] = [None, None, Some(""), Some("")];
                let resolved = self.resolve_named_str_args(callee, args, &param_names, &defaults, span)?;
                self.resolved_calls.insert((span.start, span.end), resolved);
                let vec_f = Type::Slice(Box::new(Type::Float));
                self.result_types.insert((vec_f.clone(), Type::String));
                return Ok(Type::Result(Box::new(vec_f), Box::new(Type::String)));
            }
            "ai::similarity" => {
                let vec_f = Type::Slice(Box::new(Type::Float));
                return self.check_fixed_call(callee, args, &[vec_f.clone(), vec_f], Type::Float, span);
            }
            "ai::chunk_text" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::Int, Type::Int],
                    Type::Slice(Box::new(Type::String)),
                    span,
                );
            }
            "ai::estimate_tokens" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::Int, span);
            }
            "ai::compact" | "ai::compact_json" => {
                return self.check_fixed_call(callee, args, &[Type::String], Type::String, span);
            }
            "ai::truncate_tokens" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::Int],
                    Type::String,
                    span,
                );
            }
            // std/toml & std/yaml
            "toml::encode" | "yaml::encode" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(format!("{} expects 1 argument", callee), span));
                }
                let _ = self.check_expr(&args[0], None)?;
                self.result_types.insert((Type::String, Type::String));
                return Ok(Type::Result(Box::new(Type::String), Box::new(Type::String)));
            }
            "toml::decode" | "yaml::decode" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(format!("{} expects 1 argument", callee), span));
                }
                let arg_ty = self.check_expr(&args[0], Some(&Type::String))?;
                if arg_ty != Type::String {
                    return Err(Diagnostic::new(
                        format!("{} expects string, found {}", callee, arg_ty),
                        span,
                    ));
                }
                if let Some(Type::Result(ok_ty, err_ty)) = expected {
                    if **err_ty != Type::String {
                        return Err(Diagnostic::new(
                            format!("{} returns Result[T, string], found err type {}", callee, err_ty),
                            span,
                        ));
                    }
                    self.result_types.insert(((**ok_ty).clone(), Type::String));
                    return Ok(Type::Result(ok_ty.clone(), Box::new(Type::String)));
                }
                return Err(Diagnostic::new(
                    format!("cannot infer target type of {}(); add a type annotation like `let cfg: Result[Config, string] = {}(s);`", callee, callee),
                    span,
                ));
            }
            // std/math
            "math::abs" => {
                return self.check_fixed_call(callee, args, &[Type::Int], Type::Int, span);
            }
            "math::abs_f" | "math::floor" | "math::ceil" | "math::round" => {
                return self.check_fixed_call(callee, args, &[Type::Float], Type::Float, span);
            }
            "math::min" | "math::max" => {
                return self.check_fixed_call(callee, args, &[Type::Int, Type::Int], Type::Int, span);
            }
            "math::clamp" => {
                return self.check_fixed_call(callee, args, &[Type::Int, Type::Int, Type::Int], Type::Int, span);
            }
            // std/process
            "process::run" => {
                let specs: [(&str, Type, Option<Expr>); 2] = [
                    ("cmd", Type::String, None),
                    ("dir", Type::String, Some(Expr { kind: ExprKind::StrLit(String::new()), span })),
                ];
                let resolved = self.resolve_named_typed_args(callee, args, &specs, span)?;
                self.resolved_calls.insert((span.start, span.end), resolved);
                self.result_types.insert((Type::String, Type::String));
                return Ok(Type::Result(Box::new(Type::String), Box::new(Type::String)));
            }
            // std/http
            "http::get" => {
                self.result_types.insert((Type::String, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(Type::String), Box::new(Type::String)),
                    span,
                );
            }
            "http::post_json" => {
                self.result_types.insert((Type::String, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(Type::String), Box::new(Type::String)),
                    span,
                );
            }
            "http::post_json_auth" => {
                self.result_types.insert((Type::String, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String, Type::String],
                    Type::Result(Box::new(Type::String), Box::new(Type::String)),
                    span,
                );
            }
            "http::request" => {
                let map_str = Type::Map(Box::new(Type::String), Box::new(Type::String));
                self.result_types.insert((map_str.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String, Type::String, map_str.clone()],
                    Type::Result(Box::new(map_str), Box::new(Type::String)),
                    span,
                );
            }
            // std/compress
            "compress::gzip_read" | "compress::zstd_read" => {
                self.result_types.insert((Type::String, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(Type::String), Box::new(Type::String)),
                    span,
                );
            }
            "compress::gzip_write" | "compress::zstd_write" => {
                self.result_types.insert((Type::Unit, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(Type::Unit), Box::new(Type::String)),
                    span,
                );
            }
            // std/xlsx
            "xlsx::sheet_names" => {
                let slice_str = Type::Slice(Box::new(Type::String));
                self.result_types.insert((slice_str.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(slice_str), Box::new(Type::String)),
                    span,
                );
            }
            "xlsx::read_sheet_json" => {
                let slice_str = Type::Slice(Box::new(Type::String));
                self.result_types.insert((slice_str.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(slice_str), Box::new(Type::String)),
                    span,
                );
            }
            // std/parquet
            "parquet::read_json" => {
                let slice_str = Type::Slice(Box::new(Type::String));
                self.result_types.insert((slice_str.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String],
                    Type::Result(Box::new(slice_str), Box::new(Type::String)),
                    span,
                );
            }
            // std/pg
            "pg::exec" => {
                self.result_types.insert((Type::Int, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(Type::Int), Box::new(Type::String)),
                    span,
                );
            }
            "pg::query_json" => {
                let slice_str = Type::Slice(Box::new(Type::String));
                self.result_types.insert((slice_str.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(slice_str), Box::new(Type::String)),
                    span,
                );
            }
            "pg::query_scalar" => {
                let opt_str = Type::Option(Box::new(Type::String));
                self.option_types.insert(Type::String);
                self.result_types.insert((opt_str.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(opt_str), Box::new(Type::String)),
                    span,
                );
            }
            // std/mysql
            "mysql::exec" => {
                self.result_types.insert((Type::Int, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(Type::Int), Box::new(Type::String)),
                    span,
                );
            }
            "mysql::query_json" => {
                let slice_str = Type::Slice(Box::new(Type::String));
                self.result_types.insert((slice_str.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(slice_str), Box::new(Type::String)),
                    span,
                );
            }
            "mysql::query_scalar" => {
                let opt_str = Type::Option(Box::new(Type::String));
                self.option_types.insert(Type::String);
                self.result_types.insert((opt_str.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String],
                    Type::Result(Box::new(opt_str), Box::new(Type::String)),
                    span,
                );
            }
            // std/mongo
            "mongo::find_json" => {
                let slice_str = Type::Slice(Box::new(Type::String));
                self.result_types.insert((slice_str.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String, Type::String, Type::String],
                    Type::Result(Box::new(slice_str), Box::new(Type::String)),
                    span,
                );
            }
            "mongo::insert_json" => {
                self.result_types.insert((Type::String, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::String, Type::String, Type::String, Type::String],
                    Type::Result(Box::new(Type::String), Box::new(Type::String)),
                    span,
                );
            }
            // std/s3
            "s3::get_object" => {
                self.result_types.insert((Type::String, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[
                        Type::String,
                        Type::String,
                        Type::String,
                        Type::String,
                        Type::String,
                        Type::String,
                    ],
                    Type::Result(Box::new(Type::String), Box::new(Type::String)),
                    span,
                );
            }
            "s3::put_object" => {
                self.result_types.insert((Type::Unit, Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[
                        Type::String,
                        Type::String,
                        Type::String,
                        Type::String,
                        Type::String,
                        Type::String,
                        Type::String,
                    ],
                    Type::Result(Box::new(Type::Unit), Box::new(Type::String)),
                    span,
                );
            }
            "s3::list_keys" => {
                let slice_str = Type::Slice(Box::new(Type::String));
                self.result_types.insert((slice_str.clone(), Type::String));
                return self.check_fixed_call(
                    callee,
                    args,
                    &[
                        Type::String,
                        Type::String,
                        Type::String,
                        Type::String,
                        Type::String,
                        Type::String,
                    ],
                    Type::Result(Box::new(slice_str), Box::new(Type::String)),
                    span,
                );
            }
            // std/map
            "map::new" => {
                if !args.is_empty() {
                    return Err(Diagnostic::new("map::new expects 0 arguments", span));
                }
                if let Some(Type::Map(k, v)) = expected {
                    return Ok(Type::Map(k.clone(), v.clone()));
                }
                return Err(Diagnostic::new(
                    "cannot infer type of map::new(); add a type annotation like `let m: Map[string, int] = map::new();`",
                    span,
                ));
            }
            "map::len" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new("map::len expects 1 argument", span));
                }
                let ty = self.check_expr(&args[0], None)?;
                if !matches!(ty, Type::Map(_, _)) {
                    return Err(Diagnostic::new(format!("map::len expects Map[string, V], found '{}'", ty), args[0].span));
                }
                return Ok(Type::Int);
            }
            "map::keys" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new("map::keys expects 1 argument", span));
                }
                let ty = self.check_expr(&args[0], None)?;
                if !matches!(ty, Type::Map(_, _)) {
                    return Err(Diagnostic::new(format!("map::keys expects Map[string, V], found '{}'", ty), args[0].span));
                }
                return Ok(Type::Slice(Box::new(Type::String)));
            }
            "map::has" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("map::has expects 2 arguments (map, key)", span));
                }
                let ty = self.check_expr(&args[0], None)?;
                if !matches!(ty, Type::Map(_, _)) {
                    return Err(Diagnostic::new(format!("map::has expects Map[string, V], found '{}'", ty), args[0].span));
                }
                let kty = self.check_expr(&args[1], Some(&Type::String))?;
                if kty != Type::String {
                    return Err(Diagnostic::new("map::has key must be 'string'", args[1].span));
                }
                return Ok(Type::Bool);
            }
            "map::get" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("map::get expects 2 arguments (map, key)", span));
                }
                let ty = self.check_expr(&args[0], None)?;
                let Type::Map(_, val_ty) = ty else {
                    return Err(Diagnostic::new(format!("map::get expects Map[string, V], found '{}'", ty), args[0].span));
                };
                let kty = self.check_expr(&args[1], Some(&Type::String))?;
                if kty != Type::String {
                    return Err(Diagnostic::new("map::get key must be 'string'", args[1].span));
                }
                self.option_types.insert(val_ty.as_ref().clone());
                return Ok(Type::Option(val_ty));
            }
            "map::get_or" => {
                if args.len() != 3 {
                    return Err(Diagnostic::new("map::get_or expects 3 arguments (map, key, default)", span));
                }
                let ty = self.check_expr(&args[0], None)?;
                let Type::Map(_, val_ty) = ty else {
                    return Err(Diagnostic::new(format!("map::get_or expects Map[string, V], found '{}'", ty), args[0].span));
                };
                let kty = self.check_expr(&args[1], Some(&Type::String))?;
                if kty != Type::String {
                    return Err(Diagnostic::new("map::get_or key must be 'string'", args[1].span));
                }
                let dty = self.check_expr(&args[2], Some(&val_ty))?;
                if dty != *val_ty {
                    return Err(Diagnostic::new(format!("map::get_or default mismatch: expected '{}', found '{}'", val_ty, dty), args[2].span));
                }
                return Ok(*val_ty);
            }
            "map::values" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new("map::values expects 1 argument", span));
                }
                let ty = self.check_expr(&args[0], None)?;
                let Type::Map(_, val_ty) = ty else {
                    return Err(Diagnostic::new(format!("map::values expects Map[string, V], found '{}'", ty), args[0].span));
                };
                return Ok(Type::Slice(val_ty));
            }
            "map::merge" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("map::merge expects 2 arguments", span));
                }
                let a = self.check_expr(&args[0], None)?;
                if !matches!(a, Type::Map(_, _)) {
                    return Err(Diagnostic::new(format!("map::merge expects Map[string, V], found '{}'", a), args[0].span));
                }
                let b = self.check_expr(&args[1], Some(&a))?;
                if a != b {
                    return Err(Diagnostic::new(format!("map::merge type mismatch: '{}' vs '{}'", a, b), args[1].span));
                }
                return Ok(a);
            }
            "map::set" => {
                if args.len() != 3 {
                    return Err(Diagnostic::new("map::set expects 3 arguments (map, key, val)", span));
                }
                let mty = self.check_expr(&args[0], None)?;
                let Type::Map(_, val_ty) = mty.clone() else {
                    return Err(Diagnostic::new(format!("map::set expects Map[string, V], found '{}'", mty), args[0].span));
                };
                let kty = self.check_expr(&args[1], Some(&Type::String))?;
                if kty != Type::String {
                    return Err(Diagnostic::new("map::set key must be 'string'", args[1].span));
                }
                let vty = self.check_expr(&args[2], Some(&val_ty))?;
                if vty != *val_ty {
                    return Err(Diagnostic::new(
                        format!("map::set value mismatch: expected '{}', found '{}'", val_ty, vty),
                        args[2].span,
                    ));
                }
                return Ok(mty);
            }
            "map::remove" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("map::remove expects 2 arguments (map, key)", span));
                }
                let mty = self.check_expr(&args[0], None)?;
                if !matches!(mty, Type::Map(_, _)) {
                    return Err(Diagnostic::new(format!("map::remove expects Map[string, V], found '{}'", mty), args[0].span));
                }
                let kty = self.check_expr(&args[1], Some(&Type::String))?;
                if kty != Type::String {
                    return Err(Diagnostic::new("map::remove key must be 'string'", args[1].span));
                }
                return Ok(mty);
            }
            // std/slice (generic)
            "slice::chunk" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("slice::chunk expects 2 arguments (slice, size)", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                if !matches!(sty, Type::Slice(_)) {
                    return Err(Diagnostic::new(format!("slice::chunk expects Slice[T], found '{}'", sty), args[0].span));
                }
                let nty = self.check_expr(&args[1], Some(&Type::Int))?;
                if nty != Type::Int {
                    return Err(Diagnostic::new("slice::chunk size must be 'int'", args[1].span));
                }
                return Ok(Type::Slice(Box::new(sty)));
            }
            "slice::find" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("slice::find expects 2 arguments (slice, |x| cond)", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty else {
                    return Err(Diagnostic::new(format!("slice::find expects Slice[T], found '{}'", sty), args[0].span));
                };
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new("slice::find expects a lambda |x| cond", args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new("slice::find lambda expects 1 parameter", args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), elem_ty.as_ref().clone());
                let cty = self.check_expr(body, Some(&Type::Bool))?;
                self.pop_scope();
                if cty != Type::Bool {
                    return Err(Diagnostic::new(format!("slice::find predicate must return 'bool', found '{}'", cty), body.span));
                }
                self.option_types.insert(elem_ty.as_ref().clone());
                return Ok(Type::Option(elem_ty));
            }
            "slice::any" | "slice::all" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new(format!("{} expects 2 arguments (slice, |x| cond)", callee), span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty else {
                    return Err(Diagnostic::new(format!("{} expects Slice[T], found '{}'", callee, sty), args[0].span));
                };
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new(format!("{} expects a lambda |x| cond", callee), args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new(format!("{} lambda expects 1 parameter", callee), args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), *elem_ty);
                let cty = self.check_expr(body, Some(&Type::Bool))?;
                self.pop_scope();
                if cty != Type::Bool {
                    return Err(Diagnostic::new(format!("{} predicate must return 'bool', found '{}'", callee, cty), body.span));
                }
                return Ok(Type::Bool);
            }
            "slice::count" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("slice::count expects 2 arguments (slice, |x| cond)", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty else {
                    return Err(Diagnostic::new(format!("slice::count expects Slice[T], found '{}'", sty), args[0].span));
                };
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new("slice::count expects a lambda |x| cond", args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new("slice::count lambda expects 1 parameter", args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), *elem_ty);
                let cty = self.check_expr(body, Some(&Type::Bool))?;
                self.pop_scope();
                if cty != Type::Bool {
                    return Err(Diagnostic::new(format!("slice::count predicate must return 'bool', found '{}'", cty), body.span));
                }
                return Ok(Type::Int);
            }
            "slice::sum_by" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("slice::sum_by expects 2 arguments (slice, |x| int)", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty else {
                    return Err(Diagnostic::new(format!("slice::sum_by expects Slice[T], found '{}'", sty), args[0].span));
                };
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new("slice::sum_by expects a lambda |x| expr", args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new("slice::sum_by lambda expects 1 parameter", args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), *elem_ty);
                let vty = self.check_expr(body, Some(&Type::Int))?;
                self.pop_scope();
                if vty != Type::Int {
                    return Err(Diagnostic::new(format!("slice::sum_by lambda must return 'int', found '{}'", vty), body.span));
                }
                return Ok(Type::Int);
            }
            "slice::sort_by" | "slice::sort_desc_by" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("slice::sort_by expects 2 arguments (slice, |x| int)", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty else {
                    return Err(Diagnostic::new(format!("slice::sort_by expects Slice[T], found '{}'", sty), args[0].span));
                };
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new("slice::sort_by expects a lambda |x| expr", args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new("slice::sort_by lambda expects 1 parameter", args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), (*elem_ty).clone());
                let vty = self.check_expr(body, Some(&Type::Int))?;
                self.pop_scope();
                if vty != Type::Int {
                    return Err(Diagnostic::new(format!("slice::sort_by key must be 'int', found '{}'", vty), body.span));
                }
                return Ok(Type::Slice(elem_ty));
            }
            "slice::min_by" | "slice::max_by" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new(format!("{} expects 2 arguments (slice, |x| int)", callee), span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty else {
                    return Err(Diagnostic::new(format!("{} expects Slice[T], found '{}'", callee, sty), args[0].span));
                };
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new(format!("{} expects a lambda |x| expr", callee), args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new(format!("{} lambda expects 1 parameter", callee), args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), (*elem_ty).clone());
                let vty = self.check_expr(body, Some(&Type::Int))?;
                self.pop_scope();
                if vty != Type::Int {
                    return Err(Diagnostic::new(format!("{} key must be 'int', found '{}'", callee, vty), body.span));
                }
                self.option_types.insert((*elem_ty).clone());
                return Ok(Type::Option(elem_ty));
            }
            "slice::avg_by" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("slice::avg_by expects 2 arguments (slice, |x| int)", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty else {
                    return Err(Diagnostic::new(format!("slice::avg_by expects Slice[T], found '{}'", sty), args[0].span));
                };
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new("slice::avg_by expects a lambda |x| expr", args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new("slice::avg_by lambda expects 1 parameter", args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), *elem_ty);
                let vty = self.check_expr(body, Some(&Type::Int))?;
                self.pop_scope();
                if vty != Type::Int {
                    return Err(Diagnostic::new(format!("slice::avg_by key must be 'int', found '{}'", vty), body.span));
                }
                return Ok(Type::Float);
            }
            "slice::sliding" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("slice::sliding expects 2 arguments (slice, size)", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty else {
                    return Err(Diagnostic::new(format!("slice::sliding expects Slice[T], found '{}'", sty), args[0].span));
                };
                let nty = self.check_expr(&args[1], Some(&Type::Int))?;
                if nty != Type::Int {
                    return Err(Diagnostic::new("slice::sliding size must be 'int'", args[1].span));
                }
                let inner = Type::Slice(elem_ty);
                return Ok(Type::Slice(Box::new(inner)));
            }
            "slice::range" => {
                return self.check_fixed_call(
                    callee,
                    args,
                    &[Type::Int, Type::Int],
                    Type::Slice(Box::new(Type::Int)),
                    span,
                );
            }
            "slice::partition" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("slice::partition expects 2 arguments (slice, |x| bool)", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty else {
                    return Err(Diagnostic::new(format!("slice::partition expects Slice[T], found '{}'", sty), args[0].span));
                };
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new("slice::partition expects a lambda |x| bool", args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new("slice::partition lambda expects 1 parameter", args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), (*elem_ty).clone());
                let bty = self.check_expr(body, Some(&Type::Bool))?;
                self.pop_scope();
                if bty != Type::Bool {
                    return Err(Diagnostic::new(format!("slice::partition predicate must return 'bool', found '{}'", bty), body.span));
                }
                let st = Type::Slice(elem_ty);
                return Ok(Type::Tuple(vec![st.clone(), st]));
            }
            "slice::zip" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("slice::zip expects 2 arguments (slice_a, slice_b)", span));
                }
                let aty = self.check_expr(&args[0], None)?;
                let bty = self.check_expr(&args[1], None)?;
                let Type::Slice(ea) = aty else {
                    return Err(Diagnostic::new(format!("slice::zip first arg expects Slice[T], found '{}'", aty), args[0].span));
                };
                let Type::Slice(eb) = bty else {
                    return Err(Diagnostic::new(format!("slice::zip second arg expects Slice[U], found '{}'", bty), args[1].span));
                };
                return Ok(Type::Slice(Box::new(Type::Tuple(vec![*ea, *eb]))));
            }
            "slice::flat_map" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("slice::flat_map expects 2 arguments (slice, |x| Slice[U])", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty else {
                    return Err(Diagnostic::new(format!("slice::flat_map expects Slice[T], found '{}'", sty), args[0].span));
                };
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new("slice::flat_map expects a lambda |x| expr", args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new("slice::flat_map lambda expects 1 parameter", args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), *elem_ty);
                let out_ty = self.check_expr(body, None)?;
                self.pop_scope();
                if !matches!(out_ty, Type::Slice(_)) {
                    return Err(Diagnostic::new(format!("slice::flat_map lambda must return Slice[U], found '{}'", out_ty), body.span));
                }
                return Ok(out_ty);
            }
            "slice::unique_by" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("slice::unique_by expects 2 arguments (slice, |x| string)", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty.clone() else {
                    return Err(Diagnostic::new(format!("slice::unique_by expects Slice[T], found '{}'", sty), args[0].span));
                };
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new("slice::unique_by expects a lambda |x| key_str", args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new("slice::unique_by lambda expects 1 parameter", args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), *elem_ty);
                let kty = self.check_expr(body, Some(&Type::String))?;
                self.pop_scope();
                if kty != Type::String {
                    return Err(Diagnostic::new(format!("slice::unique_by key must be 'string', found '{}'", kty), body.span));
                }
                return Ok(sty);
            }
            "slice::group_by" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("slice::group_by expects 2 arguments (slice, |x| string)", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty.clone() else {
                    return Err(Diagnostic::new(format!("slice::group_by expects Slice[T], found '{}'", sty), args[0].span));
                };
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new("slice::group_by expects a lambda |x| key_str", args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new("slice::group_by lambda expects 1 parameter", args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), *elem_ty);
                let kty = self.check_expr(body, Some(&Type::String))?;
                self.pop_scope();
                if kty != Type::String {
                    return Err(Diagnostic::new(format!("slice::group_by key must be 'string', found '{}'", kty), body.span));
                }
                return Ok(Type::Map(Box::new(Type::String), Box::new(sty)));
            }
            "slice::count_by" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("slice::count_by expects 2 arguments (slice, |x| string)", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty else {
                    return Err(Diagnostic::new(format!("slice::count_by expects Slice[T], found '{}'", sty), args[0].span));
                };
                let ExprKind::Lambda { params, body } = &args[1].kind else {
                    return Err(Diagnostic::new("slice::count_by expects a lambda |x| key_str", args[1].span));
                };
                if params.len() != 1 {
                    return Err(Diagnostic::new("slice::count_by lambda expects 1 parameter", args[1].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), *elem_ty);
                let kty = self.check_expr(body, Some(&Type::String))?;
                self.pop_scope();
                if kty != Type::String {
                    return Err(Diagnostic::new(format!("slice::count_by key must be 'string', found '{}'", kty), body.span));
                }
                return Ok(Type::Map(Box::new(Type::String), Box::new(Type::Int)));
            }
            "slice::filter" => {
                if args.len() != 2 && args.len() != 3 {
                    return Err(Diagnostic::new("slice::filter expects (slice, |x| cond) or (slice, workers: N, |x| cond)", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty.clone() else {
                    return Err(Diagnostic::new(
                        format!("slice::filter expects Slice[T], found '{}'", sty),
                        args[0].span,
                    ));
                };
                let mut lambda_expr: Option<Expr> = None;
                let mut workers_expr: Option<Expr> = None;
                for arg in &args[1..] {
                    match &arg.kind {
                        ExprKind::NamedArg { name, value } if name == "workers" => {
                            let wty = self.check_expr(value, Some(&Type::Int))?;
                            if wty != Type::Int {
                                return Err(Diagnostic::new(format!("slice::filter workers must be 'int', found '{}'", wty), value.span));
                            }
                            workers_expr = Some((**value).clone());
                        }
                        ExprKind::NamedArg { name, .. } => {
                            return Err(Diagnostic::new(format!("slice::filter has no parameter '{}'", name), arg.span));
                        }
                        ExprKind::Lambda { .. } => {
                            lambda_expr = Some(arg.clone());
                        }
                        _ => {
                            return Err(Diagnostic::new("slice::filter expects a lambda |x| cond (and optional workers: int)", arg.span));
                        }
                    }
                }
                let Some(lam) = lambda_expr else {
                    return Err(Diagnostic::new("slice::filter expects a lambda |x| cond", span));
                };
                let ExprKind::Lambda { params, body } = &lam.kind else { unreachable!() };
                if params.len() != 1 {
                    return Err(Diagnostic::new("slice::filter lambda expects 1 parameter", lam.span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), *elem_ty);
                let cty = self.check_expr(body, Some(&Type::Bool))?;
                self.pop_scope();
                if cty != Type::Bool {
                    return Err(Diagnostic::new(
                        format!("slice::filter predicate must return 'bool', found '{}'", cty),
                        body.span,
                    ));
                }
                let mut resolved = vec![args[0].clone(), lam];
                if let Some(w) = workers_expr {
                    resolved.push(w);
                }
                self.resolved_calls.insert((span.start, span.end), resolved);
                return Ok(sty);
            }
            "slice::map" | "slice::map_parallel" => {
                if args.len() != 2 && args.len() != 3 {
                    return Err(Diagnostic::new("slice::map expects (slice, |x| expr) or (slice, workers: N, |x| expr)", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty else {
                    return Err(Diagnostic::new(
                        format!("slice::map expects Slice[T], found '{}'", sty),
                        args[0].span,
                    ));
                };
                let mut lambda_expr: Option<Expr> = None;
                let mut workers_expr: Option<Expr> = None;
                for arg in &args[1..] {
                    match &arg.kind {
                        ExprKind::NamedArg { name, value } if name == "workers" => {
                            let wty = self.check_expr(value, Some(&Type::Int))?;
                            if wty != Type::Int {
                                return Err(Diagnostic::new(format!("slice::map workers must be 'int', found '{}'", wty), value.span));
                            }
                            workers_expr = Some((**value).clone());
                        }
                        ExprKind::NamedArg { name, .. } => {
                            return Err(Diagnostic::new(format!("slice::map has no parameter '{}'", name), arg.span));
                        }
                        ExprKind::Lambda { .. } => {
                            lambda_expr = Some(arg.clone());
                        }
                        _ => {
                            return Err(Diagnostic::new("slice::map expects a lambda |x| expr (and optional workers: int)", arg.span));
                        }
                    }
                }
                let Some(lam) = lambda_expr else {
                    return Err(Diagnostic::new("slice::map expects a lambda |x| expr", span));
                };
                let ExprKind::Lambda { params, body } = &lam.kind else { unreachable!() };
                if params.len() != 1 {
                    return Err(Diagnostic::new("slice::map lambda expects 1 parameter", lam.span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), *elem_ty);
                let out_elem = self.check_expr(body, None)?;
                self.pop_scope();
                let mut resolved = vec![args[0].clone(), lam];
                if let Some(w) = workers_expr {
                    resolved.push(w);
                }
                self.resolved_calls.insert((span.start, span.end), resolved);
                return Ok(Type::Slice(Box::new(out_elem)));
            }
            "slice::each" => {
                if args.len() != 2 && args.len() != 3 {
                    return Err(Diagnostic::new("slice::each expects (slice, |x| expr) or (slice, workers: N, |x| expr)", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty else {
                    return Err(Diagnostic::new(
                        format!("slice::each expects Slice[T], found '{}'", sty),
                        args[0].span,
                    ));
                };
                let mut lambda_expr: Option<Expr> = None;
                let mut workers_expr: Option<Expr> = None;
                for arg in &args[1..] {
                    match &arg.kind {
                        ExprKind::NamedArg { name, value } if name == "workers" => {
                            let wty = self.check_expr(value, Some(&Type::Int))?;
                            if wty != Type::Int {
                                return Err(Diagnostic::new(format!("slice::each workers must be 'int', found '{}'", wty), value.span));
                            }
                            workers_expr = Some((**value).clone());
                        }
                        ExprKind::NamedArg { name, .. } => {
                            return Err(Diagnostic::new(format!("slice::each has no parameter '{}'", name), arg.span));
                        }
                        ExprKind::Lambda { .. } => {
                            lambda_expr = Some(arg.clone());
                        }
                        _ => {
                            return Err(Diagnostic::new("slice::each expects a lambda |x| expr (and optional workers: int)", arg.span));
                        }
                    }
                }
                let Some(lam) = lambda_expr else {
                    return Err(Diagnostic::new("slice::each expects a lambda |x| expr", span));
                };
                let ExprKind::Lambda { params, body } = &lam.kind else { unreachable!() };
                if params.len() != 1 {
                    return Err(Diagnostic::new("slice::each lambda expects 1 parameter", lam.span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), *elem_ty);
                let _ = self.check_expr(body, None)?;
                self.pop_scope();
                let mut resolved = vec![args[0].clone(), lam];
                if let Some(w) = workers_expr {
                    resolved.push(w);
                }
                self.resolved_calls.insert((span.start, span.end), resolved);
                return Ok(Type::Unit);
            }
            "slice::fold" => {
                if args.len() != 3 {
                    return Err(Diagnostic::new("slice::fold expects 3 arguments (slice, init, |acc, x| expr)", span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty else {
                    return Err(Diagnostic::new(
                        format!("slice::fold expects Slice[T], found '{}'", sty),
                        args[0].span,
                    ));
                };
                let acc_ty = self.check_expr(&args[1], None)?;
                let ExprKind::Lambda { params, body } = &args[2].kind else {
                    return Err(Diagnostic::new("slice::fold expects a lambda |acc, x| expr", args[2].span));
                };
                if params.len() != 2 {
                    return Err(Diagnostic::new("slice::fold lambda expects 2 parameters |acc, x|", args[2].span));
                }
                self.push_scope();
                self.define_var(params[0].clone(), acc_ty.clone());
                self.define_var(params[1].clone(), *elem_ty);
                let next_ty = self.check_expr(body, Some(&acc_ty))?;
                self.pop_scope();
                if next_ty != acc_ty {
                    return Err(Diagnostic::new(
                        format!("slice::fold lambda must return '{}', found '{}'", acc_ty, next_ty),
                        body.span,
                    ));
                }
                return Ok(acc_ty);
            }
            "slice_len" | "slice::len" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new(format!("{} expects 1 argument", callee), span));
                }
                let ty = self.check_expr(&args[0], None)?;
                if !matches!(ty, Type::Slice(_)) {
                    return Err(Diagnostic::new(
                        format!("{} expects Slice[T], found '{}'", callee, ty),
                        args[0].span,
                    ));
                }
                return Ok(Type::Int);
            }
            "slice::is_empty" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new("slice::is_empty expects 1 argument", span));
                }
                let ty = self.check_expr(&args[0], None)?;
                if !matches!(ty, Type::Slice(_)) {
                    return Err(Diagnostic::new(
                        format!("slice::is_empty expects Slice[T], found '{}'", ty),
                        args[0].span,
                    ));
                }
                return Ok(Type::Bool);
            }
            "slice::reverse" => {
                if args.len() != 1 {
                    return Err(Diagnostic::new("slice::reverse expects 1 argument", span));
                }
                let ty = self.check_expr(&args[0], None)?;
                if !matches!(ty, Type::Slice(_)) {
                    return Err(Diagnostic::new(
                        format!("slice::reverse expects Slice[T], found '{}'", ty),
                        args[0].span,
                    ));
                }
                return Ok(ty);
            }
            "slice::take" | "slice::skip" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new(format!("{} expects 2 arguments (slice, count)", callee), span));
                }
                let sty = self.check_expr(&args[0], None)?;
                if !matches!(sty, Type::Slice(_)) {
                    return Err(Diagnostic::new(
                        format!("{} expects Slice[T], found '{}'", callee, sty),
                        args[0].span,
                    ));
                }
                let nty = self.check_expr(&args[1], Some(&Type::Int))?;
                if nty != Type::Int {
                    return Err(Diagnostic::new(format!("{} count must be 'int'", callee), args[1].span));
                }
                return Ok(sty);
            }
            "slice::concat" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new("slice::concat expects 2 arguments", span));
                }
                let a = self.check_expr(&args[0], None)?;
                if !matches!(a, Type::Slice(_)) {
                    return Err(Diagnostic::new(
                        format!("slice::concat expects Slice[T], found '{}'", a),
                        args[0].span,
                    ));
                }
                let b = self.check_expr(&args[1], Some(&a))?;
                if a != b {
                    return Err(Diagnostic::new(
                        format!("slice::concat type mismatch: '{}' vs '{}'", a, b),
                        args[1].span,
                    ));
                }
                return Ok(a);
            }
            "slice_push" | "slice::push" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new(format!("{} expects 2 arguments (slice, elem)", callee), span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty.clone() else {
                    return Err(Diagnostic::new(
                        format!("{} expects Slice[T] as first argument, found '{}'", callee, sty),
                        args[0].span,
                    ));
                };
                let ety = self.check_expr(&args[1], Some(&elem_ty))?;
                if ety != *elem_ty {
                    return Err(Diagnostic::new(
                        format!("{} element mismatch: expected '{}', found '{}'", callee, elem_ty, ety),
                        args[1].span,
                    ));
                }
                return Ok(sty);
            }
            "slice_set" | "slice::set" => {
                if args.len() != 3 {
                    return Err(Diagnostic::new(format!("{} expects 3 arguments (slice, index, elem)", callee), span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty.clone() else {
                    return Err(Diagnostic::new(
                        format!("{} expects Slice[T] as first argument, found '{}'", callee, sty),
                        args[0].span,
                    ));
                };
                let ity = self.check_expr(&args[1], Some(&Type::Int))?;
                if ity != Type::Int {
                    return Err(Diagnostic::new(format!("{} index must be 'int'", callee), args[1].span));
                }
                let ety = self.check_expr(&args[2], Some(&elem_ty))?;
                if ety != *elem_ty {
                    return Err(Diagnostic::new(
                        format!("{} element mismatch: expected '{}', found '{}'", callee, elem_ty, ety),
                        args[2].span,
                    ));
                }
                return Ok(sty);
            }
            "slice_get" | "slice::get" => {
                if args.len() != 2 {
                    return Err(Diagnostic::new(format!("{} expects 2 arguments (slice, index)", callee), span));
                }
                let sty = self.check_expr(&args[0], None)?;
                let Type::Slice(elem_ty) = sty else {
                    return Err(Diagnostic::new(
                        format!("{} expects Slice[T] as first argument, found '{}'", callee, sty),
                        args[0].span,
                    ));
                };
                let ity = self.check_expr(&args[1], Some(&Type::Int))?;
                if ity != Type::Int {
                    return Err(Diagnostic::new(format!("{} index must be 'int'", callee), args[1].span));
                }
                return Ok(*elem_ty);
            }
            _ => {}
        }

        // User-defined function
        let sig = self.fns.get(callee).cloned().ok_or_else(|| {
            Diagnostic::new(format!("undefined function '{}'", callee), span)
        })?;
        let n = sig.params.len();
        let mut slots: Vec<Option<Expr>> = vec![None; n];
        let mut seen_named = false;
        let mut pos_idx = 0usize;
        for arg in args {
            match &arg.kind {
                ExprKind::NamedArg { name, value } => {
                    seen_named = true;
                    let Some(idx) = sig.params.iter().position(|(pn, _)| pn == name) else {
                        return Err(Diagnostic::new(
                            format!("function '{}' has no parameter named '{}'", callee, name),
                            arg.span,
                        ));
                    };
                    if slots[idx].is_some() {
                        return Err(Diagnostic::new(
                            format!("parameter '{}' to '{}' specified more than once", name, callee),
                            arg.span,
                        ));
                    }
                    slots[idx] = Some((**value).clone());
                }
                _ => {
                    if seen_named {
                        return Err(Diagnostic::new(
                            "positional argument cannot follow a named argument",
                            arg.span,
                        ));
                    }
                    if pos_idx >= n {
                        return Err(Diagnostic::new(
                            format!("function '{}' expects at most {} arguments, got {}", callee, n, args.len()),
                            span,
                        ));
                    }
                    slots[pos_idx] = Some(arg.clone());
                    pos_idx += 1;
                }
            }
        }
        let mut resolved = Vec::with_capacity(n);
        for i in 0..n {
            let (pname, pty) = &sig.params[i];
            let expr_to_check = match slots[i].take() {
                Some(e) => e,
                None => match sig.defaults.get(i).and_then(|d| d.clone()) {
                    Some(def) => def,
                    None => {
                        return Err(Diagnostic::new(
                            format!("missing required argument '{}' in call to '{}'", pname, callee),
                            span,
                        ));
                    }
                },
            };
            let aty = self.check_expr(&expr_to_check, Some(pty))?;
            if aty != *pty {
                return Err(Diagnostic::new(
                    format!(
                        "argument '{}' to '{}' expects '{}', found '{}'",
                        pname, callee, pty, aty
                    ),
                    expr_to_check.span,
                ));
            }
            resolved.push(expr_to_check);
        }
        self.resolved_calls.insert((span.start, span.end), resolved);
        Ok(sig.ret)
    }

    fn resolve_named_typed_args(
        &mut self,
        callee: &str,
        args: &[Expr],
        specs: &[(&str, Type, Option<Expr>)],
        span: Span,
    ) -> Result<Vec<Expr>, Diagnostic> {
        let n = specs.len();
        let mut slots: Vec<Option<Expr>> = vec![None; n];
        let mut seen_named = false;
        let mut pos_idx = 0usize;
        for arg in args {
            match &arg.kind {
                ExprKind::NamedArg { name, value } => {
                    seen_named = true;
                    let Some(idx) = specs.iter().position(|(pn, _, _)| *pn == name.as_str()) else {
                        return Err(Diagnostic::new(
                            format!("function '{}' has no parameter named '{}'", callee, name),
                            arg.span,
                        ));
                    };
                    if slots[idx].is_some() {
                        return Err(Diagnostic::new(
                            format!("parameter '{}' to '{}' specified more than once", name, callee),
                            arg.span,
                        ));
                    }
                    slots[idx] = Some((**value).clone());
                }
                _ => {
                    if seen_named {
                        return Err(Diagnostic::new(
                            "positional argument cannot follow a named argument",
                            arg.span,
                        ));
                    }
                    if pos_idx >= n {
                        return Err(Diagnostic::new(
                            format!("function '{}' expects at most {} arguments, got {}", callee, n, args.len()),
                            span,
                        ));
                    }
                    slots[pos_idx] = Some(arg.clone());
                    pos_idx += 1;
                }
            }
        }
        let mut resolved = Vec::with_capacity(n);
        for i in 0..n {
            let (pname, ref pty, ref default) = specs[i];
            let expr = match slots[i].take() {
                Some(e) => e,
                None => match default {
                    Some(def) => def.clone(),
                    None => {
                        return Err(Diagnostic::new(
                            format!("missing required argument '{}' in call to '{}'", pname, callee),
                            span,
                        ));
                    }
                },
            };
            let ty = self.check_expr(&expr, Some(pty))?;
            if ty != *pty {
                return Err(Diagnostic::new(
                    format!("argument '{}' to '{}' expects '{}', found '{}'", pname, callee, pty, ty),
                    expr.span,
                ));
            }
            resolved.push(expr);
        }
        Ok(resolved)
    }

    fn resolve_named_str_args(
        &mut self,
        callee: &str,
        args: &[Expr],
        param_names: &[&str],
        defaults: &[Option<&str>],
        span: Span,
    ) -> Result<Vec<Expr>, Diagnostic> {
        let n = param_names.len();
        let mut slots: Vec<Option<Expr>> = vec![None; n];
        let mut seen_named = false;
        let mut pos_idx = 0usize;
        for arg in args {
            match &arg.kind {
                ExprKind::NamedArg { name, value } => {
                    seen_named = true;
                    let Some(idx) = param_names.iter().position(|pn| *pn == name.as_str()) else {
                        return Err(Diagnostic::new(
                            format!("function '{}' has no parameter named '{}'", callee, name),
                            arg.span,
                        ));
                    };
                    if slots[idx].is_some() {
                        return Err(Diagnostic::new(
                            format!("parameter '{}' to '{}' specified more than once", name, callee),
                            arg.span,
                        ));
                    }
                    slots[idx] = Some((**value).clone());
                }
                _ => {
                    if seen_named {
                        return Err(Diagnostic::new(
                            "positional argument cannot follow a named argument",
                            arg.span,
                        ));
                    }
                    if pos_idx >= n {
                        return Err(Diagnostic::new(
                            format!("function '{}' expects at most {} arguments, got {}", callee, n, args.len()),
                            span,
                        ));
                    }
                    slots[pos_idx] = Some(arg.clone());
                    pos_idx += 1;
                }
            }
        }
        let mut resolved = Vec::with_capacity(n);
        for i in 0..n {
            let expr = match slots[i].take() {
                Some(e) => e,
                None => match defaults[i] {
                    Some(def) => Expr {
                        kind: ExprKind::StrLit(def.to_string()),
                        span,
                    },
                    None => {
                        return Err(Diagnostic::new(
                            format!("missing required argument '{}' in call to '{}'", param_names[i], callee),
                            span,
                        ));
                    }
                },
            };
            let ty = self.check_expr(&expr, Some(&Type::String))?;
            if ty != Type::String {
                return Err(Diagnostic::new(
                    format!("argument '{}' to '{}' expects 'string', found '{}'", param_names[i], callee, ty),
                    expr.span,
                ));
            }
            resolved.push(expr);
        }
        Ok(resolved)
    }

    fn check_fixed_call(
        &mut self,
        callee: &str,
        args: &[Expr],
        expected_params: &[Type],
        ret: Type,
        span: Span,
    ) -> Result<Type, Diagnostic> {
        if args.len() != expected_params.len() {
            return Err(Diagnostic::new(
                format!(
                    "{} expects {} argument(s), got {}",
                    callee,
                    expected_params.len(),
                    args.len()
                ),
                span,
            ));
        }
        for (i, (arg, exp)) in args.iter().zip(expected_params.iter()).enumerate() {
            let actual = self.check_expr(arg, Some(exp))?;
            if actual != *exp {
                return Err(Diagnostic::new(
                    format!(
                        "argument #{} to '{}' expects '{}', found '{}'",
                        i + 1,
                        callee,
                        exp,
                        actual
                    ),
                    arg.span,
                ));
            }
        }
        Ok(ret)
    }

    fn check_match(
        &mut self,
        scrutinee: &Expr,
        arms: &[MatchArm],
        expected: Option<&Type>,
        span: Span,
    ) -> Result<Type, Diagnostic> {
        if arms.is_empty() {
            return Err(Diagnostic::new("match expression must have at least one arm", span));
        }
        let scr_ty = self.check_expr(scrutinee, None)?;
        let mut covered_variants: HashSet<String> = HashSet::new();
        let mut covered_bools: HashSet<bool> = HashSet::new();
        let mut has_wildcard = false;
        let mut result_ty: Option<Type> = expected.cloned();

        for arm in arms {
            self.push_scope();
            match &arm.pattern.kind {
                PatternKind::Wildcard => {
                    has_wildcard = true;
                }
                PatternKind::Ident(name) => {
                    has_wildcard = true;
                    self.define_var(name.clone(), scr_ty.clone());
                }
                PatternKind::BoolLit(b) => {
                    if scr_ty != Type::Bool {
                        return Err(Diagnostic::new(
                            format!("bool pattern cannot match '{}'", scr_ty),
                            arm.pattern.span,
                        ));
                    }
                    covered_bools.insert(*b);
                }
                PatternKind::IntLit(_) => {
                    if scr_ty != Type::Int {
                        return Err(Diagnostic::new(
                            format!("int pattern cannot match '{}'", scr_ty),
                            arm.pattern.span,
                        ));
                    }
                }
                PatternKind::StrLit(_) => {
                    if scr_ty != Type::String {
                        return Err(Diagnostic::new(
                            format!("string pattern cannot match '{}'", scr_ty),
                            arm.pattern.span,
                        ));
                    }
                }
                PatternKind::Variant {
                    union_name,
                    variant,
                    payload,
                } => {
                    match &scr_ty {
                        Type::Option(inner) => {
                            if union_name.is_some() && union_name.as_deref() != Some("Option") {
                                return Err(Diagnostic::new(
                                    "expected Option pattern",
                                    arm.pattern.span,
                                ));
                            }
                            match (variant.as_str(), payload) {
                                ("Some", PatternPayload::Tuple(binding)) => {
                                    self.define_var(binding.clone(), inner.as_ref().clone());
                                    covered_variants.insert("Some".to_string());
                                }
                                ("None", PatternPayload::Unit) => {
                                    covered_variants.insert("None".to_string());
                                }
                                _ => {
                                    return Err(Diagnostic::new(
                                        format!("invalid Option pattern '{}'", variant),
                                        arm.pattern.span,
                                    ));
                                }
                            }
                        }
                        Type::Result(ok_t, err_t) => {
                            if union_name.is_some() && union_name.as_deref() != Some("Result") {
                                return Err(Diagnostic::new(
                                    "expected Result pattern",
                                    arm.pattern.span,
                                ));
                            }
                            match (variant.as_str(), payload) {
                                ("Ok", PatternPayload::Tuple(binding)) => {
                                    self.define_var(binding.clone(), ok_t.as_ref().clone());
                                    covered_variants.insert("Ok".to_string());
                                }
                                ("Err", PatternPayload::Tuple(binding)) => {
                                    self.define_var(binding.clone(), err_t.as_ref().clone());
                                    covered_variants.insert("Err".to_string());
                                }
                                _ => {
                                    return Err(Diagnostic::new(
                                        format!("invalid Result pattern '{}'", variant),
                                        arm.pattern.span,
                                    ));
                                }
                            }
                        }
                        Type::Union(uname) => {
                            if let Some(pat_u) = union_name {
                                if pat_u != uname {
                                    return Err(Diagnostic::new(
                                        format!("pattern for union '{}' cannot match '{}'", pat_u, uname),
                                        arm.pattern.span,
                                    ));
                                }
                            }
                            let uinfo = self.unions[uname].clone();
                            let Some(vinfo) = uinfo.variants.iter().find(|v| v.name == *variant) else {
                                return Err(Diagnostic::new(
                                    format!("union '{}' has no variant '{}'", uname, variant),
                                    arm.pattern.span,
                                ));
                            };
                            match (&vinfo.payload, payload) {
                                (VariantInfoPayload::Unit, PatternPayload::Unit) => {}
                                (VariantInfoPayload::Tuple(ty), PatternPayload::Tuple(binding)) => {
                                    self.define_var(binding.clone(), ty.clone());
                                }
                                (VariantInfoPayload::Struct(fields), PatternPayload::Struct(pfields)) => {
                                    for (fname, binding) in pfields {
                                        let Some((_, fty)) = fields.iter().find(|(n, _)| n == fname) else {
                                            return Err(Diagnostic::new(
                                                format!("variant '{}::{}' has no field '{}'", uname, variant, fname),
                                                arm.pattern.span,
                                            ));
                                        };
                                        self.define_var(binding.clone(), fty.clone());
                                    }
                                }
                                _ => {
                                    return Err(Diagnostic::new(
                                        format!("pattern payload mismatch for '{}::{}'", uname, variant),
                                        arm.pattern.span,
                                    ));
                                }
                            }
                            covered_variants.insert(variant.clone());
                        }
                        _ => {
                            return Err(Diagnostic::new(
                                format!("variant pattern cannot match type '{}'", scr_ty),
                                arm.pattern.span,
                            ));
                        }
                    }
                }
            }

            if let Some(guard) = &arm.guard {
                let gty = self.check_expr(guard, Some(&Type::Bool))?;
                if gty != Type::Bool {
                    return Err(Diagnostic::new(
                        format!("match guard must be 'bool', found '{}'", gty),
                        guard.span,
                    ));
                }
            }

            let arm_ty = self.check_expr(&arm.body, result_ty.as_ref())?;
            self.pop_scope();

            if let Some(ref exp) = result_ty {
                if arm_ty != *exp {
                    return Err(Diagnostic::new(
                        format!("match arm type mismatch: expected '{}', found '{}'", exp, arm_ty),
                        arm.body.span,
                    ));
                }
            } else {
                result_ty = Some(arm_ty);
            }
        }

        // Exhaustiveness check
        if !has_wildcard {
            match &scr_ty {
                Type::Union(uname) => {
                    let uinfo = &self.unions[uname];
                    let missing: Vec<&str> = uinfo
                        .variants
                        .iter()
                        .filter(|v| !covered_variants.contains(&v.name))
                        .map(|v| v.name.as_str())
                        .collect();
                    if !missing.is_empty() {
                        return Err(Diagnostic::new(
                            format!(
                                "non-exhaustive match on union '{}': missing variant(s): {}",
                                uname,
                                missing.join(", ")
                            ),
                            span,
                        ));
                    }
                }
                Type::Option(_) => {
                    let mut missing = Vec::new();
                    if !covered_variants.contains("Some") {
                        missing.push("Some");
                    }
                    if !covered_variants.contains("None") {
                        missing.push("None");
                    }
                    if !missing.is_empty() {
                        return Err(Diagnostic::new(
                            format!(
                                "non-exhaustive match on Option: missing {}",
                                missing.join(", ")
                            ),
                            span,
                        ));
                    }
                }
                Type::Result(_, _) => {
                    let mut missing = Vec::new();
                    if !covered_variants.contains("Ok") {
                        missing.push("Ok");
                    }
                    if !covered_variants.contains("Err") {
                        missing.push("Err");
                    }
                    if !missing.is_empty() {
                        return Err(Diagnostic::new(
                            format!(
                                "non-exhaustive match on Result: missing {}",
                                missing.join(", ")
                            ),
                            span,
                        ));
                    }
                }
                Type::Bool => {
                    if !(covered_bools.contains(&true) && covered_bools.contains(&false)) {
                        return Err(Diagnostic::new(
                            "non-exhaustive match on bool: must cover both 'true' and 'false'",
                            span,
                        ));
                    }
                }
                _ => {
                    return Err(Diagnostic::new(
                        format!("non-exhaustive match on '{}': add a wildcard '_' arm", scr_ty),
                        span,
                    ));
                }
            }
        }

        Ok(result_ty.unwrap_or(Type::Unit))
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn define_var(&mut self, name: String, ty: Type) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, ty);
        }
    }

    fn lookup_var(&self, name: &str) -> Option<Type> {
        for scope in self.scopes.iter().rev() {
            if let Some(ty) = scope.get(name) {
                return Some(ty.clone());
            }
        }
        None
    }
}
