//! Spark checking and lowering (`LANGUAGE.md` §9.1–9.2).
//!
//! [`compile`] first runs the restriction checker in [`super::check`]; if it finds any diagnostic
//! the emitter never runs and the caller gets every error. Otherwise this module lowers the single
//! `shade` function to 32-bit spark words in evaluation order (left-to-right).
//!
//! Register allocation (`LANGUAGE.md` §9.1): `x→r0`, `y→r1`, `u0–u3→r4–r7` (r2/r3 are the GPU's
//! `w`/`h`); locals take `r8..` and are never freed; expression temporaries grow above the current
//! locals inside the same `r8–r27` pool; `pack` arguments land in `r28–r30` and the result in
//! `r31`. Running out of the pool is a diagnostic, never a panic.

use crate::ast::{BinOp, Expr, ExprKind, FnDef, Stmt, StmtKind, TranslationUnit, UnOp};
use crate::diag::{Diagnostic, Span};

use super::check;
use super::{op, Op, Program, MAX_INSTRUCTIONS};

/// A register holding an expression value.
#[derive(Clone, Copy)]
struct Value {
    /// Register number.
    reg: u8,
    /// Whether this is an expression temporary that must be released (LIFO) by its user.
    owned: bool,
}

/// Lowers one checked unit to spark words.
pub fn compile(unit: &TranslationUnit) -> Result<Program, Vec<Diagnostic>> {
    let mut checker = check::Checker::new(unit);
    checker.run();
    if !checker.diagnostics.is_empty() {
        return Err(finish(checker.diagnostics));
    }
    let Some(def) = checker.shade else {
        return Err(vec![op::error(
            Span::new(0, 0, 0),
            "spark: missing `shade` function",
        )]);
    };

    let mut emitter = Emitter::new(def);
    emitter.run();
    if !emitter.diagnostics.is_empty() {
        return Err(finish(emitter.diagnostics));
    }
    if emitter.words.len() > MAX_INSTRUCTIONS {
        return Err(vec![op::error(
            def.name.span,
            format!(
                "spark: spark program is {} instructions; the budget is {MAX_INSTRUCTIONS}",
                emitter.words.len()
            ),
        )]);
    }
    Ok(Program::new(emitter.words))
}

/// The lowering state for one `shade` function.
struct Emitter<'a> {
    def: &'a FnDef,
    words: Vec<u32>,
    diagnostics: Vec<Diagnostic>,
    /// Number of local registers reserved so far (`r8 + count` is the first free slot).
    local_count: usize,
    /// Live expression temporaries above the locals.
    temp_depth: usize,
    /// Locals in declaration order for reverse (shadowing) lookup.
    locals: Vec<(String, u8)>,
}

impl<'a> Emitter<'a> {
    fn new(def: &'a FnDef) -> Self {
        Self {
            def,
            words: Vec::new(),
            diagnostics: Vec::new(),
            local_count: 0,
            temp_depth: 0,
            locals: Vec::new(),
        }
    }

    fn run(&mut self) {
        let Some(body) = self.def.body.as_ref() else {
            return;
        };
        for stmt in &body.stmts {
            let mark = self.temp_depth;
            let _ = self.emit_stmt(stmt);
            self.temp_depth = mark;
        }
    }

    fn emit_stmt(&mut self, stmt: &Stmt) -> Option<()> {
        match &stmt.kind {
            StmtKind::Local { name, value, .. } => {
                let reg = self.alloc_local(name.span)?;
                self.lower_into(reg, value)?;
                self.locals.push((name.name.clone(), reg));
                Some(())
            }
            StmtKind::Return(Some(expr)) => {
                if check::is_pack_call(expr) {
                    self.emit_pack(expr)
                } else {
                    self.lower_into(31, expr)?;
                    self.push(Op::Halt, 0, 0, 0, 0);
                    Some(())
                }
            }
            StmtKind::Expr(expr) => {
                self.lower_expr(expr)?;
                Some(())
            }
            _ => Some(()),
        }
    }

    /// `pack(r,g,b)` as the return value: arguments into r28/r29/r30, `PACK r31`, then `HALT`.
    fn emit_pack(&mut self, expr: &Expr) -> Option<()> {
        let ExprKind::Call { args, .. } = &expr.kind else {
            return None;
        };
        if args.len() != 3 {
            return None;
        }
        for (index, arg) in args.iter().enumerate() {
            self.lower_into(28 + index as u8, arg)?;
        }
        self.push(Op::Pack, 31, 0, 0, 0);
        self.push(Op::Halt, 0, 0, 0, 0);
        Some(())
    }

    /// Evaluates `expr` into an existing register.
    fn lower_into(&mut self, dest: u8, expr: &Expr) -> Option<()> {
        match &expr.kind {
            ExprKind::Int(value) => self.movi(dest, i128::from(*value) * 64, expr.span),
            ExprKind::Name(ident) => {
                let reg = self.lookup(&ident.name, ident.span)?;
                if reg != dest {
                    self.push(Op::Mov, dest, reg, 0, 0);
                }
                Some(())
            }
            ExprKind::Unary { op: UnOp::Neg, expr: inner } => {
                if let ExprKind::Int(value) = inner.kind {
                    return self.movi(dest, -i128::from(value) * 64, inner.span);
                }
                self.movi(dest, 0, expr.span)?;
                let value = self.lower_expr(inner)?;
                self.push(Op::Sub, dest, dest, value.reg, 0);
                if value.owned {
                    self.free_temp();
                }
                Some(())
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let opcode = match op {
                    BinOp::Add => Op::Add,
                    BinOp::Sub => Op::Sub,
                    BinOp::Mul => Op::Mul,
                    BinOp::Div => Op::Div,
                    _ => return None,
                };
                let left = self.lower_expr(lhs)?;
                let right = self.lower_expr(rhs)?;
                self.push(opcode, dest, left.reg, right.reg, 0);
                self.release_left_right(left, right);
                Some(())
            }
            ExprKind::Cast { expr: inner, .. } => self.lower_into(dest, inner),
            ExprKind::Call { callee, args } => {
                let ExprKind::Name(ident) = &callee.kind else {
                    return None;
                };
                match ident.name.as_str() {
                    "sin" => self.emit_unary(dest, Op::Sin, args),
                    "cos" => self.emit_unary(dest, Op::Cos, args),
                    "sqrt" => self.emit_unary(dest, Op::Sqrt, args),
                    "abs" => self.emit_unary(dest, Op::Abs, args),
                    "floor" => self.emit_unary(dest, Op::Floor, args),
                    "frac" => self.emit_unary(dest, Op::Frac, args),
                    "clamp01" => self.emit_unary(dest, Op::Clamp01, args),
                    "min" => self.emit_binary(dest, Op::Min, args),
                    "max" => self.emit_binary(dest, Op::Max, args),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Evaluates `expr` into a temporary (or forwards a local/parameter register).
    fn lower_expr(&mut self, expr: &Expr) -> Option<Value> {
        match &expr.kind {
            ExprKind::Name(ident) => {
                let reg = self.lookup(&ident.name, ident.span)?;
                Some(Value { reg, owned: false })
            }
            ExprKind::Cast { expr: inner, .. } => self.lower_expr(inner),
            ExprKind::Int(value) => {
                let dest = self.alloc_temp(expr.span)?;
                self.movi(dest, i128::from(*value) * 64, expr.span)?;
                Some(Value { reg: dest, owned: true })
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let opcode = match op {
                    BinOp::Add => Op::Add,
                    BinOp::Sub => Op::Sub,
                    BinOp::Mul => Op::Mul,
                    BinOp::Div => Op::Div,
                    _ => return None,
                };
                let left = self.lower_expr(lhs)?;
                let right = self.lower_expr(rhs)?;
                let dest = self.binary_result(expr.span, left, right)?;
                self.push(opcode, dest, left.reg, right.reg, 0);
                if left.owned && right.owned {
                    self.free_temp();
                }
                Some(Value { reg: dest, owned: true })
            }
            ExprKind::Unary { op: UnOp::Neg, expr: inner } => {
                if let ExprKind::Int(value) = inner.kind {
                    let dest = self.alloc_temp(expr.span)?;
                    self.movi(dest, -i128::from(value) * 64, inner.span)?;
                    return Some(Value { reg: dest, owned: true });
                }
                let zero = self.alloc_temp(expr.span)?;
                self.movi(zero, 0, expr.span)?;
                let value = self.lower_expr(inner)?;
                self.push(Op::Sub, zero, zero, value.reg, 0);
                if value.owned {
                    self.free_temp();
                }
                Some(Value { reg: zero, owned: true })
            }
            ExprKind::Unary { .. } => None,
            ExprKind::Call { callee, args } => {
                let ExprKind::Name(ident) = &callee.kind else {
                    return None;
                };
                let opcode = match ident.name.as_str() {
                    "sin" => Op::Sin,
                    "cos" => Op::Cos,
                    "sqrt" => Op::Sqrt,
                    "abs" => Op::Abs,
                    "floor" => Op::Floor,
                    "frac" => Op::Frac,
                    "clamp01" => Op::Clamp01,
                    _ => {
                        return match ident.name.as_str() {
                            "min" => self.lower_min_max(expr.span, Op::Min, args),
                            "max" => self.lower_min_max(expr.span, Op::Max, args),
                            _ => None,
                        };
                    }
                };
                let arg = self.lower_expr(args.first()?)?;
                let dest = if arg.owned {
                    arg.reg
                } else {
                    self.alloc_temp(expr.span)?
                };
                self.push(opcode, dest, arg.reg, 0, 0);
                Some(Value { reg: dest, owned: true })
            }
            _ => None,
        }
    }

    fn lower_min_max(&mut self, span: Span, opcode: Op, args: &[Expr]) -> Option<Value> {
        let left = self.lower_expr(args.first()?)?;
        let right = self.lower_expr(args.get(1)?)?;
        let dest = self.binary_result(span, left, right)?;
        self.push(opcode, dest, left.reg, right.reg, 0);
        if left.owned && right.owned {
            self.free_temp();
        }
        Some(Value { reg: dest, owned: true })
    }

    /// Picks the result register for a binary operation, reusing an owned operand when possible.
    fn binary_result(&mut self, span: Span, left: Value, right: Value) -> Option<u8> {
        if left.owned {
            Some(left.reg)
        } else if right.owned {
            Some(right.reg)
        } else {
            self.alloc_temp(span)
        }
    }

    fn emit_unary(&mut self, dest: u8, opcode: Op, args: &[Expr]) -> Option<()> {
        let arg = self.lower_expr(args.first()?)?;
        self.push(opcode, dest, arg.reg, 0, 0);
        if arg.owned {
            self.free_temp();
        }
        Some(())
    }

    fn emit_binary(&mut self, dest: u8, opcode: Op, args: &[Expr]) -> Option<()> {
        let left = self.lower_expr(args.first()?)?;
        let right = self.lower_expr(args.get(1)?)?;
        self.push(opcode, dest, left.reg, right.reg, 0);
        self.release_left_right(left, right);
        Some(())
    }

    /// Releases the operand temporaries in LIFO order after an instruction consumed them.
    fn release_left_right(&mut self, left: Value, right: Value) {
        if right.owned {
            self.free_temp();
        }
        if left.owned {
            self.free_temp();
        }
    }

    fn alloc_local(&mut self, span: Span) -> Option<u8> {
        let reg = 8 + self.local_count;
        if reg > 27 {
            self.diagnostics.push(op::error(
                span,
                "spark: out of spark registers",
            ));
            return None;
        }
        self.local_count += 1;
        Some(reg as u8)
    }

    fn alloc_temp(&mut self, span: Span) -> Option<u8> {
        let reg = 8 + self.local_count + self.temp_depth;
        if reg > 27 {
            self.diagnostics.push(op::error(
                span,
                "spark: out of spark registers",
            ));
            return None;
        }
        self.temp_depth += 1;
        Some(reg as u8)
    }

    fn free_temp(&mut self) {
        self.temp_depth = self.temp_depth.saturating_sub(1);
    }

    fn lookup(&mut self, name: &str, span: Span) -> Option<u8> {
        if let Some((_, reg)) = self.locals.iter().rev().find(|(local, _)| local == name) {
            return Some(*reg);
        }
        if let Some(reg) = param_reg(name) {
            return Some(reg);
        }
        self.diagnostics.push(op::error(
            span,
            format!("spark: unknown variable `{name}`"),
        ));
        None
    }

    /// Emits `MOVI rd, imm11` for a value expressed in 1/64 units.
    fn movi(&mut self, rd: u8, units: i128, span: Span) -> Option<()> {
        if !(-1024..=1023).contains(&units) {
            self.diagnostics.push(op::error(
                span,
                "spark: literal is outside the spark MOVI range [-16, 16) in 1/64 steps; pass \
                 large values through a uniform",
            ));
            return None;
        }
        self.push(Op::Movi, rd, 0, 0, units as i32);
        Some(())
    }

    fn push(&mut self, opcode: Op, rd: u8, ra: u8, rb: u8, imm: i32) {
        self.words.push(op::encode(opcode, rd, ra, rb, imm));
    }
}

/// Parameter register map (`LANGUAGE.md` §9.1): x, y and the four uniforms.
fn param_reg(name: &str) -> Option<u8> {
    Some(match name {
        "x" => 0,
        "y" => 1,
        "u0" => 4,
        "u1" => 5,
        "u2" => 6,
        "u3" => 7,
        _ => return None,
    })
}

/// Sorts diagnostics by `(file, span.start, message)` and removes exact duplicates.
fn finish(mut diagnostics: Vec<Diagnostic>) -> Vec<Diagnostic> {
    diagnostics.sort_by(|a, b| {
        (a.span.file, a.span.start, a.message.as_str()).cmp(&(
            b.span.file,
            b.span.start,
            b.message.as_str(),
        ))
    });
    diagnostics.dedup_by(|a, b| a.span == b.span && a.message == b.message);
    diagnostics
}
