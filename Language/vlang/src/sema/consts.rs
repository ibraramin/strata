//! Pass 4: lazy, memoized constant evaluation with cycle detection.
//!
//! Constant expressions are typed first with [`Checker::check_expr`] (so every diagnostic about a
//! non-constant initializer is reported exactly once) and then folded by [`Checker::fold`], which
//! trusts the recorded types in `expr_types` and only ever sees well-typed trees.

use std::collections::BTreeMap;

use crate::ast::{BinOp, Expr, ExprKind, UnOp};
use crate::diag::Span;
use crate::sema::types::Type;
use crate::sema::ConstValue;

use super::check::{span_key, Checker};
use super::resolve::GlobalKind;

/// Result of evaluating one `const`/`static` reference.
pub(crate) enum EvalOutcome {
    /// The value was (or already had been) computed.
    Value(ConstValue),
    /// Evaluation failed; the diagnostic (if any) was already reported.
    Failed,
}

/// Why folding stopped.
pub(crate) enum FoldFail {
    /// The expression is well typed but not a constant expression (no diagnostic emitted yet).
    NonConst,
    /// A diagnostic was already reported for this subtree, or a dependency failed.
    Poisoned,
}

impl Checker<'_> {
    /// Pass 4: evaluate every `const` and `static` initializer.
    pub(crate) fn check_constants(&mut self) {
        let names: Vec<String> = self.globals.keys().cloned().collect();
        for name in names {
            let is_const_or_static = matches!(
                self.globals.get(&name).map(|decl| decl.kind),
                Some(GlobalKind::Const(_)) | Some(GlobalKind::Static(_))
            );
            if !is_const_or_static {
                continue;
            }
            let span = self.globals.get(&name).map(|decl| decl.span).unwrap_or(Span::new(0, 0, 0));
            let _ = self.eval_global(&name, span);
        }
    }

    /// Evaluates a named global lazily, detecting cycles through the evaluation stack.
    pub(crate) fn eval_global(&mut self, name: &str, site: Span) -> EvalOutcome {
        if let Some(value) = self.values.get(name) {
            return EvalOutcome::Value(value.clone());
        }
        if self.failed_values.contains(name) {
            return EvalOutcome::Failed;
        }
        if let Some(start) = self.eval_stack.iter().position(|entry| entry == name) {
            let mut chain: Vec<&str> =
                self.eval_stack[start..].iter().map(String::as_str).collect();
            chain.push(name);
            self.err(site, format!("constant cycle: {}", chain.join(" -> ")));
            return EvalOutcome::Failed;
        }
        let Some(kind) = self.globals.get(name).map(|decl| decl.kind) else {
            return EvalOutcome::Failed;
        };
        match kind {
            GlobalKind::Const(def) => self.eval_initializer(name, &def.ty, &def.value, true, site),
            GlobalKind::Static(def) => self.eval_initializer(name, &def.ty, &def.value, false, site),
            _ => EvalOutcome::Failed,
        }
    }

    /// Shared `const`/`static` initializer evaluation.
    fn eval_initializer(
        &mut self,
        name: &str,
        declared: &crate::ast::TypeSyntax,
        value: &Expr,
        is_const: bool,
        _site: Span,
    ) -> EvalOutcome {
        self.eval_stack.push(name.to_string());

        // The declared type may not have been resolved yet if an array length forced evaluation
        // early; resolve it on demand (memoized by span).
        let ty = if is_const {
            if let Some(ty) = self.const_types.get(name) {
                ty.clone()
            } else {
                let ty = self.resolve_decl(declared, super::resolve::DeclCtx::Other);
                self.const_types.insert(name.to_string(), ty.clone());
                ty
            }
        } else if let Some(ty) = self.static_types.get(name) {
            ty.clone()
        } else {
            let ty = self.resolve_decl(declared, super::resolve::DeclCtx::Other);
            self.static_types.insert(name.to_string(), ty.clone());
            ty
        };

        let before = self.diags.len();
        if self.type_errors.contains(&span_key(declared.span)) {
            // The declared type is already invalid; check the initializer for its own errors but
            // do not add a follow-up "type mismatch" cascade.
            let _ = self.value(value);
        } else {
            let _ = self.check_expr(value, Some(&ty));
        }
        let typed_ok = self.diags.len() == before && !self.type_errors.contains(&span_key(declared.span));

        let folded = if typed_ok { self.fold(value) } else { Err(FoldFail::Poisoned) };
        let outcome = match folded {
            Ok(constant) => {
                self.values.insert(name.to_string(), constant.clone());
                EvalOutcome::Value(constant)
            }
            Err(FoldFail::NonConst) => {
                let message = if is_const {
                    "`const` initializer must be a constant expression"
                } else {
                    "static initializer must be a constant expression"
                };
                self.err(value.span, message);
                self.failed_values.insert(name.to_string());
                EvalOutcome::Failed
            }
            Err(FoldFail::Poisoned) => {
                self.failed_values.insert(name.to_string());
                EvalOutcome::Failed
            }
        };

        self.eval_stack.pop();
        outcome
    }

    /// Folds a well-typed constant expression into its value.
    pub(crate) fn fold(&mut self, expr: &Expr) -> Result<ConstValue, FoldFail> {
        let ty = match self.expr_types.get(&span_key(expr.span)) {
            Some(ty) => ty.clone(),
            None => return Err(FoldFail::Poisoned),
        };
        match &expr.kind {
            ExprKind::Int(value) => Ok(int_value(*value, &ty)),
            ExprKind::Char(value) => match ty {
                Type::Char => Ok(ConstValue::Char(*value)),
                _ => Ok(int_value_from_i128(i128::from(*value), &ty)),
            },
            ExprKind::Bool(value) => Ok(ConstValue::Bool(*value)),
            ExprKind::Str(bytes) => Ok(ConstValue::Str(bytes.clone())),
            ExprKind::Null => Ok(ConstValue::Null),
            ExprKind::Name(ident) => match self.globals.get(&ident.name).map(|decl| decl.kind) {
                Some(GlobalKind::Const(_)) => match self.eval_global(&ident.name, expr.span) {
                    EvalOutcome::Value(value) => Ok(value),
                    EvalOutcome::Failed => Err(FoldFail::Poisoned),
                },
                // Statics are only constant through `&global`.
                Some(GlobalKind::Static(_)) => Err(FoldFail::NonConst),
                _ => Err(FoldFail::Poisoned),
            },
            ExprKind::Unary { op, expr: inner } => self.fold_unary(*op, inner, &ty),
            ExprKind::Binary { op, lhs, rhs } => {
                let left = self.fold(lhs)?;
                let right = self.fold(rhs)?;
                self.fold_binary(*op, lhs, &left, &right, &ty)
            }
            ExprKind::Cast { expr: inner, .. } => {
                let value = self.fold(inner)?;
                fold_cast(value, &ty)
            }
            ExprKind::SizeOf(ts) => {
                let target = self.resolve_type(ts);
                self.ensure_layouts_in(&target);
                match self.type_size(&target) {
                    Some(size) => Ok(ConstValue::Int(i64::from(size))),
                    None => Err(FoldFail::Poisoned),
                }
            }
            ExprKind::AlignOf(ts) => {
                let target = self.resolve_type(ts);
                self.ensure_layouts_in(&target);
                match self.type_align(&target) {
                    Some(align) => Ok(ConstValue::Int(i64::from(align))),
                    None => Err(FoldFail::Poisoned),
                }
            }
            ExprKind::StructLit { fields, .. } => {
                let mut folded = BTreeMap::new();
                for field in fields {
                    folded.insert(field.name.name.clone(), self.fold(&field.value)?);
                }
                Ok(ConstValue::Struct(folded))
            }
            _ => Err(FoldFail::NonConst),
        }
    }

    fn fold_unary(&mut self, op: UnOp, inner: &Expr, ty: &Type) -> Result<ConstValue, FoldFail> {
        match op {
            UnOp::Neg => match self.fold(inner)? {
                ConstValue::Int(value) => Ok(ConstValue::Int(truncate(-i128::from(value), ty))),
                _ => Err(FoldFail::Poisoned),
            },
            UnOp::BitNot => match self.fold(inner)? {
                ConstValue::Int(value) => Ok(int_value_from_i128(!i128::from(value), ty)),
                ConstValue::Char(value) if matches!(ty, Type::Char) => {
                    Ok(ConstValue::Char(!value))
                }
                ConstValue::Char(value) => Ok(int_value_from_i128(i128::from(!value), ty)),
                _ => Err(FoldFail::Poisoned),
            },
            UnOp::Not => match self.fold(inner)? {
                ConstValue::Bool(value) => Ok(ConstValue::Bool(!value)),
                _ => Err(FoldFail::Poisoned),
            },
            UnOp::AddrOf => match &inner.kind {
                ExprKind::Name(ident) => match self.globals.get(&ident.name).map(|decl| decl.kind) {
                    Some(GlobalKind::Static(_)) => Ok(ConstValue::Addr(ident.name.clone())),
                    // `&const` was already rejected by the expression checker.
                    Some(GlobalKind::Const(_)) => Err(FoldFail::Poisoned),
                    _ => Err(FoldFail::Poisoned),
                },
                _ => Err(FoldFail::NonConst),
            },
            UnOp::Deref => Err(FoldFail::NonConst),
        }
    }

    fn fold_binary(
        &mut self,
        op: BinOp,
        lhs: &Expr,
        left: &ConstValue,
        right: &ConstValue,
        result_ty: &Type,
    ) -> Result<ConstValue, FoldFail> {
        let operand_ty = self
            .expr_types
            .get(&span_key(lhs.span))
            .cloned()
            .unwrap_or_else(|| result_ty.clone());
        match op {
            BinOp::OrOr | BinOp::AndAnd => match (left, right) {
                (ConstValue::Bool(a), ConstValue::Bool(b)) => {
                    Ok(ConstValue::Bool(if op == BinOp::OrOr { *a || *b } else { *a && *b }))
                }
                _ => Err(FoldFail::Poisoned),
            },
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
                let (Some(a), Some(b)) = (as_int(left), as_int(right)) else {
                    return Err(FoldFail::NonConst);
                };
                let value = match op {
                    BinOp::Eq => a == b,
                    BinOp::Ne => a != b,
                    BinOp::Lt => a < b,
                    BinOp::Le => a <= b,
                    BinOp::Gt => a > b,
                    BinOp::Ge => a >= b,
                    // Unreachable: the outer match admits only the six comparison operators.
                    _ => false,
                };
                Ok(ConstValue::Bool(value))
            }
            BinOp::Add
            | BinOp::Sub
            | BinOp::Mul
            | BinOp::Div
            | BinOp::Rem
            | BinOp::BitAnd
            | BinOp::BitOr
            | BinOp::BitXor
            | BinOp::Shl
            | BinOp::Shr => {
                let (Some(a), Some(b)) = (as_int(left), as_int(right)) else {
                    return Err(FoldFail::NonConst);
                };
                // Shifts use the low five bits of the amount (ISA §2).
                let shift = (b as u32) & 31;
                let folded: i128 = match op {
                    BinOp::Add => i128::from(a) + i128::from(b),
                    BinOp::Sub => i128::from(a) - i128::from(b),
                    BinOp::Mul => i128::from(a) * i128::from(b),
                    BinOp::Div => {
                        if b == 0 {
                            i128::from(truncate(-1, &operand_ty))
                        } else {
                            i128::from(a) / i128::from(b)
                        }
                    }
                    BinOp::Rem => {
                        if b == 0 {
                            i128::from(a)
                        } else {
                            i128::from(a) % i128::from(b)
                        }
                    }
                    BinOp::BitAnd => i128::from(a & b),
                    BinOp::BitOr => i128::from(a | b),
                    BinOp::BitXor => i128::from(a ^ b),
                    BinOp::Shl => i128::from(a) << shift,
                    BinOp::Shr => {
                        if operand_ty.is_signed() {
                            i128::from(a >> shift)
                        } else {
                            i128::from((a as u32) >> shift)
                        }
                    }
                    // Unreachable: the outer match admits only the ten arithmetic operators.
                    _ => 0,
                };
                Ok(int_value_from_i128(folded, result_ty))
            }
        }
    }
}

fn as_int(value: &ConstValue) -> Option<i64> {
    match value {
        ConstValue::Int(value) => Some(*value),
        ConstValue::Char(value) => Some(i64::from(*value)),
        ConstValue::Bool(value) => Some(i64::from(*value)),
        _ => None,
    }
}

/// Converts a literal to its declared-type representation (sign-extended for signed types).
fn int_value(raw: u64, ty: &Type) -> ConstValue {
    match ty {
        Type::Char => ConstValue::Char((raw & 0xFF) as u8),
        Type::Bool => ConstValue::Bool(raw != 0),
        _ => int_value_from_i128(i128::from(raw), ty),
    }
}

fn int_value_from_i128(value: i128, ty: &Type) -> ConstValue {
    let wrapped = truncate(value, ty);
    match ty {
        Type::Char => ConstValue::Char((wrapped & 0xFF) as u8),
        Type::Bool => ConstValue::Bool(wrapped != 0),
        _ => ConstValue::Int(wrapped),
    }
}

/// Wraps `value` to the width of `ty` (two's complement, sign-extended for signed types).
fn truncate(value: i128, ty: &Type) -> i64 {
    let bits = ty.bits().unwrap_or(32);
    let modulus: i128 = 1i128 << bits;
    let mut wrapped = value % modulus;
    if wrapped < 0 {
        wrapped += modulus;
    }
    if ty.is_signed() && wrapped >= modulus / 2 {
        (wrapped - modulus) as i64
    } else {
        wrapped as i64
    }
}

fn fold_cast(value: ConstValue, target: &Type) -> Result<ConstValue, FoldFail> {
    match (&value, target) {
        (ConstValue::Int(raw), ty) if ty.is_integer() || *ty == Type::Char => {
            Ok(int_value_from_i128(i128::from(*raw), ty))
        }
        (ConstValue::Char(raw), Type::Char) => Ok(ConstValue::Char(*raw)),
        (ConstValue::Char(raw), ty) if ty.is_integer() => {
            Ok(int_value_from_i128(i128::from(u64::from(*raw)), ty))
        }
        _ => Err(FoldFail::NonConst),
    }
}
