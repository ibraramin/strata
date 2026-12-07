//! Canonical, deterministic AST dump for `vlang emit-ast` (LANGUAGE.md §8).
//!
//! Symbols are sorted by name in byte order across the whole translation unit (a `(name, file)`
//! tiebreak); imports are sorted by `(importer, path)`; expressions are fully parenthesized so the
//! dump is unambiguous. The dump
//! is a pure function of the parsed unit plus the source paths — running it twice yields identical
//! bytes.

use std::fmt::Write as _;

use crate::ast::*;
use crate::source::Sources;

/// Renders the canonical dump of a translation unit.
pub fn dump(unit: &TranslationUnit, sources: &Sources) -> String {
    let mut dumper = Dumper {
        out: String::new(),
        indent: 0,
        multi_file: unit.files.len() > 1,
        sources,
    };
    dumper.out.push_str("vlang ast v1\n");

    dumper.out.push_str("files {\n");
    for file in &unit.files {
        let path = &dumper.sources.get(file.file).path;
        let _ = writeln!(dumper.out, "  {path}");
    }
    dumper.out.push_str("}\n");

    let mut imports: Vec<(&str, &str)> = Vec::new();
    for file in &unit.files {
        let path = dumper.sources.get(file.file).path.as_str();
        for import in &file.program.imports {
            imports.push((path, import.path.as_str()));
        }
    }
    imports.sort_unstable();
    dumper.out.push_str("imports {\n");
    for (importer, import) in imports {
        let _ = writeln!(dumper.out, "  {importer} -> \"{import}\"");
    }
    dumper.out.push_str("}\n");

    let mut items: Vec<(&str, &str, &Item)> = Vec::new();
    for file in &unit.files {
        let path = dumper.sources.get(file.file).path.as_str();
        for item in &file.program.items {
            items.push((item.name().name.as_str(), path, item));
        }
    }
    items.sort_unstable_by(|a, b| a.0.cmp(b.0).then_with(|| a.1.cmp(b.1)));

    dumper.out.push_str("items {\n");
    dumper.indent = 1;
    for (_, path, item) in items {
        if dumper.multi_file {
            dumper.line(&format!("# {path}"));
        }
        dumper.item(item);
    }
    dumper.indent = 0;
    dumper.out.push_str("}\n");
    dumper.out
}

struct Dumper<'a> {
    out: String,
    indent: usize,
    multi_file: bool,
    sources: &'a Sources,
}

impl Dumper<'_> {
    fn line(&mut self, text: &str) {
        for _ in 0..self.indent {
            self.out.push_str("  ");
        }
        self.out.push_str(text);
        self.out.push('\n');
    }

    fn item(&mut self, item: &Item) {
        match &item.kind {
            ItemKind::Const(def) => {
                let value = self.expr(&def.value);
                self.line(&format!("const {}: {} = {value}", def.name.name, self.ty(&def.ty)));
            }
            ItemKind::Static(def) => {
                let value = self.expr(&def.value);
                let mutable = if def.mutable { "mut " } else { "" };
                self.line(&format!(
                    "static {mutable}{}: {} = {value}",
                    def.name.name,
                    self.ty(&def.ty)
                ));
            }
            ItemKind::Struct(def) => {
                self.line(&format!("struct {} {{", def.name.name));
                self.indent += 1;
                for field in &def.fields {
                    let ty = self.ty(&field.ty);
                    self.line(&format!("{}: {ty}", field.name.name));
                }
                self.indent -= 1;
                self.line("}");
            }
            ItemKind::Fn(def) => {
                let mut head = String::new();
                for attr in &def.attrs {
                    let _ = write!(head, "#[{}] ", attr.name.name);
                }
                if def.is_extern {
                    head.push_str("extern ");
                }
                head.push_str("fn ");
                head.push_str(&def.name.name);
                head.push('(');
                for (index, param) in def.params.iter().enumerate() {
                    if index > 0 {
                        head.push_str(", ");
                    }
                    let ty = self.ty(&param.ty);
                    let _ = write!(head, "{}: {ty}", param.name.name);
                }
                head.push(')');
                if let Some(ret) = &def.ret {
                    let ty = self.ty(ret);
                    let _ = write!(head, " -> {ty}");
                }
                match &def.body {
                    Some(body) => {
                        head.push_str(" {");
                        self.line(&head);
                        self.indent += 1;
                        for stmt in &body.stmts {
                            self.stmt(stmt);
                        }
                        self.indent -= 1;
                        self.line("}");
                    }
                    None => {
                        head.push(';');
                        self.line(&head);
                    }
                }
            }
        }
    }

    fn stmt(&mut self, stmt: &Stmt) {
        match &stmt.kind {
            StmtKind::Block(block) => {
                self.line("{");
                self.indent += 1;
                for inner in &block.stmts {
                    self.stmt(inner);
                }
                self.indent -= 1;
                self.line("}");
            }
            StmtKind::Local { mutable, name, ty, value } => {
                let keyword = if *mutable { "var" } else { "let" };
                let ty = self.ty(ty);
                let value = self.expr(value);
                self.line(&format!("{keyword} {}: {ty} = {value}", name.name));
            }
            StmtKind::If { cond, then_block, else_branch } => {
                let cond = self.expr(cond);
                self.line(&format!("if {cond} {{"));
                self.indent += 1;
                for inner in &then_block.stmts {
                    self.stmt(inner);
                }
                self.indent -= 1;
                match else_branch {
                    None => self.line("}"),
                    Some(ElseBranch::Block(block)) => {
                        self.line("} else {");
                        self.indent += 1;
                        for inner in &block.stmts {
                            self.stmt(inner);
                        }
                        self.indent -= 1;
                        self.line("}");
                    }
                    Some(ElseBranch::If(nested)) => {
                        self.out.push_str("} else ");
                        self.inline_if(nested);
                    }
                }
            }
            StmtKind::While { cond, body } => {
                let cond = self.expr(cond);
                self.line(&format!("while {cond} {{"));
                self.indent += 1;
                for inner in &body.stmts {
                    self.stmt(inner);
                }
                self.indent -= 1;
                self.line("}");
            }
            StmtKind::For { var, lo, hi, body } => {
                let lo = self.expr(lo);
                let hi = self.expr(hi);
                self.line(&format!("for {} in {lo}..{hi} {{", var.name));
                self.indent += 1;
                for inner in &body.stmts {
                    self.stmt(inner);
                }
                self.indent -= 1;
                self.line("}");
            }
            StmtKind::Break => self.line("break"),
            StmtKind::Continue => self.line("continue"),
            StmtKind::Return(value) => match value {
                Some(expr) => {
                    let expr = self.expr(expr);
                    self.line(&format!("return {expr}"));
                }
                None => self.line("return"),
            },
            StmtKind::Assign { target, op, value } => {
                let target = self.lvalue(target);
                let value = self.expr(value);
                self.line(&format!("{target} {} {value}", assign_op(*op)));
            }
            StmtKind::Expr(expr) => {
                let expr = self.expr(expr);
                self.line(&expr);
            }
        }
    }

    /// Renders an `else if` chain on the current line without a line break before `if`.
    fn inline_if(&mut self, stmt: &Stmt) {
        let StmtKind::If { cond, then_block, else_branch } = &stmt.kind else {
            self.line("<non-if else branch>");
            return;
        };
        let cond = self.expr(cond);
        let _ = writeln!(self.out, "if {cond} {{");
        self.indent += 1;
        for inner in &then_block.stmts {
            self.stmt(inner);
        }
        self.indent -= 1;
        match else_branch {
            None => self.line("}"),
            Some(ElseBranch::Block(block)) => {
                self.line("} else {");
                self.indent += 1;
                for inner in &block.stmts {
                    self.stmt(inner);
                }
                self.indent -= 1;
                self.line("}");
            }
            Some(ElseBranch::If(nested)) => {
                self.out.push_str("} else ");
                self.inline_if(nested);
            }
        }
    }

    fn lvalue(&self, target: &LValue) -> String {
        match target {
            LValue::Name(name) => name.name.clone(),
            LValue::Deref { expr, .. } => format!("(*{})", self.expr(expr)),
            LValue::Index { base, index, .. } => {
                format!("{}[{}]", self.lvalue(base), self.expr(index))
            }
            LValue::Field { base, name, .. } => format!("{}.{}", self.lvalue(base), name.name),
        }
    }

    fn expr(&self, expr: &Expr) -> String {
        match &expr.kind {
            ExprKind::Int(value) => value.to_string(),
            ExprKind::Char(byte) => format!("'{}'", escape_char(*byte)),
            ExprKind::Str(bytes) => format!("\"{}\"", escape_str(bytes)),
            ExprKind::Bool(value) => value.to_string(),
            ExprKind::Null => "null".to_string(),
            ExprKind::Name(name) => name.name.clone(),
            ExprKind::Unary { op, expr } => format!("({}{})", un_op(*op), self.expr(expr)),
            ExprKind::Binary { op, lhs, rhs } => {
                format!("({} {} {})", self.expr(lhs), bin_op(*op), self.expr(rhs))
            }
            ExprKind::Call { callee, args } => {
                let args: Vec<String> = args.iter().map(|arg| self.expr(arg)).collect();
                format!("{}({})", self.expr(callee), args.join(", "))
            }
            ExprKind::Index { base, index } => {
                format!("{}[{}]", self.expr(base), self.expr(index))
            }
            ExprKind::Field { base, name } => format!("{}.{}", self.expr(base), name.name),
            ExprKind::Cast { expr, ty } => {
                format!("({} as {})", self.expr(expr), self.ty(ty))
            }
            ExprKind::SizeOf(ty) => format!("sizeof({})", self.ty(ty)),
            ExprKind::AlignOf(ty) => format!("alignof({})", self.ty(ty)),
            ExprKind::StructLit { name, fields } => {
                let fields: Vec<String> = fields
                    .iter()
                    .map(|field| format!("{}: {}", field.name.name, self.expr(&field.value)))
                    .collect();
                if fields.is_empty() {
                    format!("{} {{ }}", name.name)
                } else {
                    format!("{} {{ {} }}", name.name, fields.join(", "))
                }
            }
        }
    }

    fn ty(&self, ty: &TypeSyntax) -> String {
        match &ty.kind {
            TypeSyntaxKind::Named(name) => name.name.clone(),
            TypeSyntaxKind::Pointer(inner) => format!("*{}", self.ty(inner)),
            TypeSyntaxKind::Array { elem, len } => match len {
                ArrayLen::Int { value, .. } => format!("[{}; {}]", self.ty(elem), value),
                ArrayLen::Const(name) => format!("[{}; {}]", self.ty(elem), name.name),
            },
        }
    }
}

fn un_op(op: UnOp) -> &'static str {
    match op {
        UnOp::Neg => "-",
        UnOp::Not => "!",
        UnOp::BitNot => "~",
        UnOp::AddrOf => "&",
        UnOp::Deref => "*",
    }
}

fn bin_op(op: BinOp) -> &'static str {
    match op {
        BinOp::OrOr => "||",
        BinOp::AndAnd => "&&",
        BinOp::BitOr => "|",
        BinOp::BitXor => "^",
        BinOp::BitAnd => "&",
        BinOp::Eq => "==",
        BinOp::Ne => "!=",
        BinOp::Lt => "<",
        BinOp::Le => "<=",
        BinOp::Gt => ">",
        BinOp::Ge => ">=",
        BinOp::Shl => "<<",
        BinOp::Shr => ">>",
        BinOp::Add => "+",
        BinOp::Sub => "-",
        BinOp::Mul => "*",
        BinOp::Div => "/",
        BinOp::Rem => "%",
    }
}

fn assign_op(op: AssignOp) -> &'static str {
    match op {
        AssignOp::Assign => "=",
        AssignOp::Add => "+=",
        AssignOp::Sub => "-=",
        AssignOp::Mul => "*=",
        AssignOp::Div => "/=",
        AssignOp::Rem => "%=",
        AssignOp::BitAnd => "&=",
        AssignOp::BitOr => "|=",
        AssignOp::BitXor => "^=",
        AssignOp::Shl => "<<=",
        AssignOp::Shr => ">>=",
    }
}

fn escape_char(byte: u8) -> String {
    match byte {
        b'\n' => "\\n".to_string(),
        b'\t' => "\\t".to_string(),
        b'\r' => "\\r".to_string(),
        b'\\' => "\\\\".to_string(),
        b'\'' => "\\'".to_string(),
        0 => "\\0".to_string(),
        0x20..=0x7E => (byte as char).to_string(),
        _ => format!("\\x{byte:02x}"),
    }
}

fn escape_str(bytes: &[u8]) -> String {
    let mut out = String::new();
    for &byte in bytes {
        match byte {
            b'\n' => out.push_str("\\n"),
            b'\t' => out.push_str("\\t"),
            b'\r' => out.push_str("\\r"),
            b'\\' => out.push_str("\\\\"),
            b'"' => out.push_str("\\\""),
            0 => out.push_str("\\0"),
            0x20..=0x7E => out.push(byte as char),
            _ => {
                let _ = write!(out, "\\x{byte:02x}");
            }
        }
    }
    out
}
