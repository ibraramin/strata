//! Linear IR and the AST → IR lowering pass.
//!
//! The IR is deliberately small: a per-function list of operations over virtual registers, with
//! explicit labels for control flow. Lowering never reuses a virtual register; the emitter gives
//! every register its own 4-byte frame slot ("spill-all"), so lowering and emission stay
//! independent and the output is a pure function of the checked unit.

use std::collections::BTreeMap;
use std::fmt::Write;

use crate::ast::{
    AssignOp, BinOp as AstBinOp, Block, ElseBranch, Expr, ExprKind, FnDef, Ident, ItemKind, LValue,
    StaticDef, Stmt, StmtKind, TranslationUnit, TypeSyntax, UnOp as AstUnOp,
};
use crate::diag::{Diagnostic, Span};
use crate::sema::types::Type;
use crate::sema::{Checked, ConstValue, StructLayout};

/// Index of one virtual register inside a function.
pub(crate) type VReg = u32;

/// Index of one control-flow label inside a function.
pub(crate) type Label = u32;

/// IR unary operator (the value-producing subset of [`AstUnOp`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum UnOp {
    /// Two's-complement negation.
    Neg,
    /// Logical not (operand is `bool`).
    Not,
    /// Bitwise complement.
    BitNot,
}

/// IR binary operator (the value-producing subset of [`AstBinOp`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BinOp {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/` (signed or unsigned per the operand type).
    Div,
    /// `%` (signed or unsigned per the operand type).
    Rem,
    /// `&`
    And,
    /// `|`
    Or,
    /// `^`
    Xor,
    /// `<<`
    Shl,
    /// `>>` (arithmetic or logical per the operand type).
    Shr,
}

/// IR comparison operator. Every comparison produces `0` or `1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CmpOp {
    /// `==`
    Eq,
    /// `!=`
    Ne,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
}

/// One IR operation. Operands are virtual registers; results are stored into a fresh register.
#[derive(Clone, Debug)]
pub(crate) enum Op {
    /// Copy incoming argument `index` (ABI §2) into `dst`.
    Arg {
        /// Destination register.
        dst: VReg,
        /// Zero-based parameter index.
        index: usize,
    },
    /// Load a 32-bit immediate (bit pattern; sub-word types are already canonical).
    Imm {
        /// Destination register.
        dst: VReg,
        /// Immediate bits.
        value: u32,
    },
    /// Load the address of a label (a string literal or a static symbol).
    ImmLabel {
        /// Destination register.
        dst: VReg,
        /// Assembly label.
        label: String,
    },
    /// Copy one register into another.
    Copy {
        /// Destination register.
        dst: VReg,
        /// Source register.
        src: VReg,
    },
    /// Unary operation.
    Unary {
        /// Operator.
        op: UnOp,
        /// Destination register.
        dst: VReg,
        /// Operand.
        src: VReg,
    },
    /// Binary operation.
    Binary {
        /// Operator.
        op: BinOp,
        /// Destination register.
        dst: VReg,
        /// Left operand.
        lhs: VReg,
        /// Right operand.
        rhs: VReg,
        /// Whether `div`/`rem`/`shr` use their signed forms.
        signed: bool,
    },
    /// Comparison producing `0` or `1`.
    Cmp {
        /// Operator.
        op: CmpOp,
        /// Destination register.
        dst: VReg,
        /// Left operand.
        lhs: VReg,
        /// Right operand.
        rhs: VReg,
        /// Whether relational operators are signed.
        signed: bool,
    },
    /// Canonicalize a register to the 32-bit representation of `ty`.
    Truncate {
        /// Destination register.
        dst: VReg,
        /// Source register.
        src: VReg,
        /// Target type.
        ty: Type,
    },
    /// Load a static (global) variable.
    LoadGlobal {
        /// Destination register.
        dst: VReg,
        /// V-lang symbol name.
        name: String,
        /// Declared type.
        ty: Type,
    },
    /// Store into a static (global) variable.
    StoreGlobal {
        /// V-lang symbol name.
        name: String,
        /// Value to store.
        src: VReg,
        /// Declared type.
        ty: Type,
    },
    /// Call a V-lang or assembly function (ABI §2).
    Call {
        /// Callee symbol.
        name: String,
        /// Arguments in source order.
        args: Vec<VReg>,
        /// Result register; `None` for `void` callees.
        dst: Option<VReg>,
        /// Declared return type.
        ret: Type,
    },
    /// `syscall(n, a0, a1, a2, a3)`.
    Syscall {
        /// Syscall number.
        nr: VReg,
        /// Argument registers `a0`–`a3`.
        args: Vec<VReg>,
        /// Result register.
        dst: VReg,
    },
    /// Volatile MMIO read of `width` bytes.
    MmioRead {
        /// Access width in bytes (1, 2 or 4).
        width: u32,
        /// Physical address.
        addr: VReg,
        /// Result register.
        dst: VReg,
    },
    /// Volatile MMIO write of `width` bytes.
    MmioWrite {
        /// Access width in bytes (1, 2 or 4).
        width: u32,
        /// Physical address.
        addr: VReg,
        /// Value to store.
        value: VReg,
    },
    /// `ebreak`.
    Unreachable,
    /// `HALT(status)`.
    Halt {
        /// Machine stop status.
        status: VReg,
    },
    /// Define a control-flow label here.
    Label(Label),
    /// Unconditional jump.
    Jump(Label),
    /// Jump when the condition register is zero.
    BranchIfZero {
        /// Condition register.
        cond: VReg,
        /// Jump target.
        target: Label,
    },
    /// Return from the current function.
    Ret {
        /// Returned value; `None` for `void` (materializes `a0 = 0`).
        value: Option<VReg>,
    },
}

/// One function parameter after lowering.
#[derive(Clone, Debug)]
pub(crate) struct Param {
    /// Parameter name (diagnostics and the IR dump only).
    pub(crate) name: String,
    /// Declared type.
    pub(crate) ty: Type,
}

/// One lowered function.
#[derive(Clone, Debug)]
pub(crate) struct Function {
    /// Symbol name (ABI §2: no mangling).
    pub(crate) name: String,
    /// Parameters in ABI order.
    pub(crate) params: Vec<Param>,
    /// Declared return type (`void` when absent).
    pub(crate) ret: Type,
    /// Number of virtual registers (the frame reserves one slot each).
    pub(crate) nregs: u32,
    /// Linear operation list.
    pub(crate) ops: Vec<Op>,
}

/// One emitted static (global) variable.
#[derive(Clone, Debug)]
pub(crate) struct StaticData {
    /// Symbol name.
    pub(crate) name: String,
    /// Declared type.
    pub(crate) ty: Type,
    /// Folded initializer; `None` only for a frontend contract violation.
    pub(crate) value: Option<ConstValue>,
}

/// Everything the emitter needs: code, data and the layout table for struct data.
#[derive(Clone, Debug)]
pub(crate) struct Program {
    /// Struct layouts (for `sizeof`/`alignof` in data and nested struct statics).
    pub(crate) layouts: BTreeMap<String, StructLayout>,
    /// Functions sorted by symbol name.
    pub(crate) functions: Vec<Function>,
    /// Statics sorted by symbol name.
    pub(crate) statics: Vec<StaticData>,
    /// String literal bytes → assembly label, sorted by bytes.
    pub(crate) strings: BTreeMap<Vec<u8>, String>,
}

/// Lowers a checked translation unit into IR.
pub(crate) fn lower(unit: &TranslationUnit, checked: &Checked) -> Result<Program, Vec<Diagnostic>> {
    let mut lowerer = Lowerer::new(unit, checked);
    lowerer.collect_statics();

    let defs: Vec<(String, &FnDef)> = lowerer
        .functions
        .iter()
        .map(|(name, def)| (name.clone(), *def))
        .collect();
    let mut functions = Vec::new();
    for (name, def) in defs {
        if def.body.is_none() {
            continue;
        }
        if let Some(function) = lowerer.lower_function(&name, def) {
            functions.push(function);
        }
    }

    let Lowerer { diags, static_data, strings, .. } = lowerer;
    if !diags.is_empty() {
        return Err(diags);
    }
    Ok(Program {
        layouts: checked.layouts.clone(),
        functions,
        statics: static_data,
        strings: strings.labels,
    })
}

/// Renders the deterministic textual IR dump (`vrun lang build --emit=ir`).
pub(crate) fn dump(program: &Program) -> String {
    let mut out = String::new();
    for function in &program.functions {
        let params = function
            .params
            .iter()
            .map(|param| format!("{}: {}", param.name, param.ty.render()))
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(
            out,
            "fn {}({}) -> {} {{",
            function.name,
            params,
            function.ret.render()
        );
        for op in &function.ops {
            let _ = writeln!(out, "  {}", op.dump());
        }
        let _ = writeln!(out, "}}");
    }
    out
}

impl Op {
    /// One stable text line per operation.
    fn dump(&self) -> String {
        match self {
            Op::Arg { dst, index } => format!("v{dst} = arg {index}"),
            Op::Imm { dst, value } => format!("v{dst} = imm {value}"),
            Op::ImmLabel { dst, label } => format!("v{dst} = addr {label}"),
            Op::Copy { dst, src } => format!("v{dst} = copy v{src}"),
            Op::Unary { op, dst, src } => format!("v{dst} = {} v{src}", op.dump()),
            Op::Binary { op, dst, lhs, rhs, signed } => {
                format!("v{dst} = {} v{lhs}, v{rhs}", op.dump(*signed))
            }
            Op::Cmp { op, dst, lhs, rhs, signed } => {
                format!("v{dst} = {} v{lhs}, v{rhs}", op.dump(*signed))
            }
            Op::Truncate { dst, src, ty } => {
                format!("v{dst} = trunc.{} v{src}", ty.render())
            }
            Op::LoadGlobal { dst, name, ty } => {
                format!("v{dst} = load {name}: {}", ty.render())
            }
            Op::StoreGlobal { name, src, ty } => {
                format!("store {name}: {} = v{src}", ty.render())
            }
            Op::Call { name, args, dst, ret } => {
                let args = args
                    .iter()
                    .map(|arg| format!("v{arg}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                match dst {
                    Some(dst) => format!("v{dst} = call {name}({args}) -> {}", ret.render()),
                    None => format!("call {name}({args})"),
                }
            }
            Op::Syscall { nr, args, dst } => {
                let args = args
                    .iter()
                    .map(|arg| format!("v{arg}"))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("v{dst} = syscall v{nr}, {args}")
            }
            Op::MmioRead { width, addr, dst } => {
                format!("v{dst} = mmio.read{} v{addr}", width * 8)
            }
            Op::MmioWrite { width, addr, value } => {
                format!("mmio.write{} v{addr}, v{value}", width * 8)
            }
            Op::Unreachable => "unreachable".to_string(),
            Op::Halt { status } => format!("halt v{status}"),
            Op::Label(label) => format!("L{label}:"),
            Op::Jump(label) => format!("jump L{label}"),
            Op::BranchIfZero { cond, target } => format!("branch_zero v{cond}, L{target}"),
            Op::Ret { value: Some(reg) } => format!("ret v{reg}"),
            Op::Ret { value: None } => "ret".to_string(),
        }
    }
}

impl UnOp {
    /// Textual mnemonic.
    fn dump(self) -> &'static str {
        match self {
            UnOp::Neg => "neg",
            UnOp::Not => "not",
            UnOp::BitNot => "bnot",
        }
    }
}

impl BinOp {
    /// Textual mnemonic; `div`/`rem`/`shr` carry their signedness.
    fn dump(self, signed: bool) -> &'static str {
        match self {
            BinOp::Add => "add",
            BinOp::Sub => "sub",
            BinOp::Mul => "mul",
            BinOp::Div if signed => "div",
            BinOp::Div => "divu",
            BinOp::Rem if signed => "rem",
            BinOp::Rem => "remu",
            BinOp::And => "and",
            BinOp::Or => "or",
            BinOp::Xor => "xor",
            BinOp::Shl => "shl",
            BinOp::Shr if signed => "sra",
            BinOp::Shr => "srl",
        }
    }
}

impl CmpOp {
    /// Textual mnemonic; relational operators carry their signedness.
    fn dump(self, signed: bool) -> &'static str {
        match self {
            CmpOp::Eq => "eq",
            CmpOp::Ne => "ne",
            CmpOp::Lt if signed => "lt.s",
            CmpOp::Lt => "lt.u",
            CmpOp::Le if signed => "le.s",
            CmpOp::Le => "le.u",
            CmpOp::Gt if signed => "gt.s",
            CmpOp::Gt => "gt.u",
            CmpOp::Ge if signed => "ge.s",
            CmpOp::Ge => "ge.u",
        }
    }
}

/// A local binding: its storage register and declared type.
#[derive(Clone, Debug)]
struct Binding {
    reg: VReg,
    ty: Type,
}

/// An assignment destination resolved by name.
enum Place {
    Local(VReg),
    Static(String),
}

/// Per-function lowering state.
struct FnCtx {
    regs: u32,
    labels: u32,
    ops: Vec<Op>,
    scopes: Vec<BTreeMap<String, Binding>>,
    loops: Vec<(Label, Label)>,
}

impl FnCtx {
    fn new() -> Self {
        Self {
            regs: 0,
            labels: 0,
            ops: Vec::new(),
            scopes: vec![BTreeMap::new()],
            loops: Vec::new(),
        }
    }

    fn fresh(&mut self) -> VReg {
        let reg = self.regs;
        self.regs += 1;
        reg
    }

    fn label(&mut self) -> Label {
        let label = self.labels;
        self.labels += 1;
        label
    }

    fn push(&mut self, op: Op) {
        self.ops.push(op);
    }

    fn declare(&mut self, name: &str, reg: VReg, ty: Type) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), Binding { reg, ty });
        }
    }

    fn lookup(&self, name: &str) -> Option<&Binding> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }
}

/// String literal table: deduplicated by bytes, labels numbered on first use.
struct StringTable {
    labels: BTreeMap<Vec<u8>, String>,
    next: usize,
}

impl StringTable {
    fn new() -> Self {
        Self { labels: BTreeMap::new(), next: 0 }
    }

    fn intern(&mut self, bytes: &[u8]) -> String {
        if let Some(label) = self.labels.get(bytes) {
            return label.clone();
        }
        let label = format!("__vl.str.{}", self.next);
        self.next += 1;
        self.labels.insert(bytes.to_vec(), label.clone());
        label
    }
}

/// The lowering pass over one translation unit.
struct Lowerer<'a> {
    checked: &'a Checked,
    functions: BTreeMap<String, &'a FnDef>,
    statics: BTreeMap<String, &'a StaticDef>,
    static_types: BTreeMap<String, Type>,
    static_data: Vec<StaticData>,
    strings: StringTable,
    diags: Vec<Diagnostic>,
}

impl<'a> Lowerer<'a> {
    fn new(unit: &'a TranslationUnit, checked: &'a Checked) -> Self {
        let mut functions = BTreeMap::new();
        let mut statics = BTreeMap::new();
        for file in &unit.files {
            for item in &file.program.items {
                match &item.kind {
                    ItemKind::Fn(def) => {
                        functions.entry(def.name.name.clone()).or_insert(def);
                    }
                    ItemKind::Static(def) => {
                        statics.entry(def.name.name.clone()).or_insert(def);
                    }
                    ItemKind::Const(_) | ItemKind::Struct(_) => {}
                }
            }
        }
        Self {
            checked,
            functions,
            statics,
            static_types: BTreeMap::new(),
            static_data: Vec::new(),
            strings: StringTable::new(),
            diags: Vec::new(),
        }
    }

    fn out_of_scope(&mut self, span: Span, what: &str) {
        self.diags.push(Diagnostic::error(
            span,
            format!("backend: {what} is implemented in S4b"),
        ));
    }

    fn expr_type(&mut self, expr: &Expr) -> Option<Type> {
        match self.checked.expr_type(expr.span) {
            Some(ty) => Some(ty.clone()),
            None => {
                self.diags.push(Diagnostic::error(
                    expr.span,
                    "backend: internal error: no type recorded for expression",
                ));
                None
            }
        }
    }

    fn type_syntax(&mut self, ts: &TypeSyntax) -> Option<Type> {
        match self.checked.type_syntax(ts.span) {
            Some(ty) => Some(ty.clone()),
            None => {
                self.diags.push(Diagnostic::error(
                    ts.span,
                    "backend: internal error: no type recorded for type syntax",
                ));
                None
            }
        }
    }

    fn type_size(&self, ty: &Type) -> Option<u32> {
        match ty {
            Type::Struct(name) => self.checked.layouts.get(name).map(|layout| layout.size),
            other => other.size(),
        }
    }

    fn type_align(&self, ty: &Type) -> Option<u32> {
        match ty {
            Type::Struct(name) => self.checked.layouts.get(name).map(|layout| layout.align),
            other => other.align(),
        }
    }

    // ------------------------------------------------------------------------------------
    // Statics
    // ------------------------------------------------------------------------------------

    fn collect_statics(&mut self) {
        let statics: Vec<(String, &'a StaticDef)> = self
            .statics
            .iter()
            .map(|(name, def)| (name.clone(), *def))
            .collect();
        for (name, def) in statics {
            let Some(ty) = self.type_syntax(&def.ty) else { continue };
            let value = self.checked.statics.get(&name).cloned();
            if value.is_none() {
                self.diags.push(Diagnostic::error(
                    def.name.span,
                    format!("backend: internal error: no initializer recorded for static `{name}`"),
                ));
            }
            if let Some(value) = &value {
                self.intern_value(&ty, value);
            }
            self.static_types.insert(name.clone(), ty.clone());
            self.static_data.push(StaticData { name, ty, value });
        }
    }

    /// Registers every string literal reachable from a constant/static value.
    fn intern_value(&mut self, ty: &Type, value: &ConstValue) {
        let checked = self.checked;
        match value {
            ConstValue::Str(bytes) => {
                self.strings.intern(bytes);
            }
            ConstValue::Struct(fields) => {
                let Type::Struct(name) = ty else { return };
                let Some(layout) = checked.layouts.get(name) else { return };
                for field in &layout.fields {
                    if let Some(field_value) = fields.get(&field.name) {
                        self.intern_value(&field.ty, field_value);
                    }
                }
            }
            ConstValue::Int(_) | ConstValue::Bool(_) | ConstValue::Char(_) | ConstValue::Null
            | ConstValue::Addr(_) => {}
        }
    }

    // ------------------------------------------------------------------------------------
    // Functions
    // ------------------------------------------------------------------------------------

    fn lower_function(&mut self, name: &str, def: &FnDef) -> Option<Function> {
        let ret = match &def.ret {
            Some(ts) => {
                let ty = self.type_syntax(ts)?;
                if ty.is_aggregate() {
                    self.out_of_scope(ts.span, "aggregate return values");
                }
                ty
            }
            None => Type::Void,
        };

        let mut params = Vec::new();
        for param in &def.params {
            let ty = self.type_syntax(&param.ty)?;
            if ty.is_aggregate() {
                self.out_of_scope(param.ty.span, "aggregate parameters");
            }
            params.push(Param { name: param.name.name.clone(), ty });
        }
        if params.len() > 8 {
            self.diags.push(Diagnostic::error(
                def.name.span,
                "backend: functions with more than 8 parameters are not supported (ABI §2)",
            ));
            return None;
        }

        let mut f = FnCtx::new();
        for (index, param) in params.iter().enumerate() {
            let reg = f.fresh();
            f.push(Op::Arg { dst: reg, index });
            f.declare(&param.name, reg, param.ty.clone());
        }

        if let Some(body) = &def.body {
            self.block(&mut f, body);
        }
        // Fallthrough return: `main` (and any void function) leaves `a0 = 0`.
        f.push(Op::Ret { value: None });

        Some(Function {
            name: name.to_string(),
            params,
            ret,
            nregs: f.regs,
            ops: f.ops,
        })
    }

    // ------------------------------------------------------------------------------------
    // Statements
    // ------------------------------------------------------------------------------------

    fn block(&mut self, f: &mut FnCtx, block: &Block) {
        f.scopes.push(BTreeMap::new());
        for stmt in &block.stmts {
            self.stmt(f, stmt);
        }
        f.scopes.pop();
    }

    fn stmt(&mut self, f: &mut FnCtx, stmt: &Stmt) {
        match &stmt.kind {
            StmtKind::Block(block) => self.block(f, block),
            StmtKind::Local { name, ty, value, .. } => self.local(f, name, ty, value),
            StmtKind::If { cond, then_block, else_branch } => {
                self.if_stmt(f, cond, then_block, else_branch.as_ref());
            }
            StmtKind::While { cond, body } => self.while_stmt(f, cond, body),
            StmtKind::For { var, lo, hi, body } => self.for_stmt(f, var, lo, hi, body),
            StmtKind::Break => match f.loops.last().copied() {
                Some((end, _)) => f.push(Op::Jump(end)),
                None => self.diags.push(Diagnostic::error(
                    stmt.span,
                    "backend: `break` outside of a loop",
                )),
            },
            StmtKind::Continue => match f.loops.last().copied() {
                Some((_, next)) => f.push(Op::Jump(next)),
                None => self.diags.push(Diagnostic::error(
                    stmt.span,
                    "backend: `continue` outside of a loop",
                )),
            },
            StmtKind::Return(value) => match value {
                Some(expr) => {
                    if let Some(reg) = self.expr(f, expr) {
                        f.push(Op::Ret { value: Some(reg) });
                    }
                }
                None => f.push(Op::Ret { value: None }),
            },
            StmtKind::Assign { target, op, value } => self.assign(f, target, *op, value),
            StmtKind::Expr(expr) => {
                let _ = self.expr(f, expr);
            }
        }
    }

    fn local(&mut self, f: &mut FnCtx, name: &Ident, ts: &TypeSyntax, value: &Expr) {
        let Some(declared) = self.type_syntax(ts) else { return };
        let reg = f.fresh();
        let init = self.expr(f, value);
        if declared.is_aggregate() {
            self.out_of_scope(ts.span, "aggregate locals");
            let zero = Self::imm(f, 0);
            f.push(Op::Copy { dst: reg, src: zero });
        } else {
            match init {
                Some(value_reg) => {
                    let value_reg = Self::canonicalize(f, value_reg, &declared);
                    f.push(Op::Copy { dst: reg, src: value_reg });
                }
                None => {
                    let zero = Self::imm(f, 0);
                    f.push(Op::Copy { dst: reg, src: zero });
                }
            }
        }
        f.declare(&name.name, reg, declared);
    }

    fn if_stmt(
        &mut self,
        f: &mut FnCtx,
        cond: &Expr,
        then_block: &Block,
        else_branch: Option<&ElseBranch>,
    ) {
        let Some(cond_reg) = self.expr(f, cond) else { return };
        match else_branch {
            None => {
                let end = f.label();
                f.push(Op::BranchIfZero { cond: cond_reg, target: end });
                self.block(f, then_block);
                f.push(Op::Label(end));
            }
            Some(ElseBranch::Block(block)) => {
                let other = f.label();
                let end = f.label();
                f.push(Op::BranchIfZero { cond: cond_reg, target: other });
                self.block(f, then_block);
                f.push(Op::Jump(end));
                f.push(Op::Label(other));
                self.block(f, block);
                f.push(Op::Label(end));
            }
            Some(ElseBranch::If(nested)) => {
                let other = f.label();
                let end = f.label();
                f.push(Op::BranchIfZero { cond: cond_reg, target: other });
                self.block(f, then_block);
                f.push(Op::Jump(end));
                f.push(Op::Label(other));
                self.stmt(f, nested);
                f.push(Op::Label(end));
            }
        }
    }

    fn while_stmt(&mut self, f: &mut FnCtx, cond: &Expr, body: &Block) {
        let head = f.label();
        let end = f.label();
        f.push(Op::Label(head));
        let Some(cond_reg) = self.expr(f, cond) else { return };
        f.push(Op::BranchIfZero { cond: cond_reg, target: end });
        f.loops.push((end, head));
        self.block(f, body);
        f.loops.pop();
        f.push(Op::Jump(head));
        f.push(Op::Label(end));
    }

    fn for_stmt(&mut self, f: &mut FnCtx, var: &Ident, lo: &Expr, hi: &Expr, body: &Block) {
        let Some(lo_reg) = self.expr(f, lo) else { return };
        let Some(hi_reg) = self.expr(f, hi) else { return };
        let Some(ty) = self.expr_type(lo) else { return };
        if !ty.is_integer() {
            self.diags.push(Diagnostic::error(
                body.span,
                "backend: `for` bounds must be integer types",
            ));
            return;
        }

        let reg = f.fresh();
        f.push(Op::Copy { dst: reg, src: lo_reg });

        let head = f.label();
        let step = f.label();
        let end = f.label();

        f.scopes.push(BTreeMap::new());
        f.declare(&var.name, reg, ty.clone());
        f.push(Op::Label(head));
        let cond = f.fresh();
        f.push(Op::Cmp {
            op: CmpOp::Lt,
            dst: cond,
            lhs: reg,
            rhs: hi_reg,
            signed: ty.is_signed(),
        });
        f.push(Op::BranchIfZero { cond, target: end });
        f.loops.push((end, step));
        self.block(f, body);
        f.loops.pop();
        f.push(Op::Label(step));
        let one = Self::imm(f, 1);
        let sum = f.fresh();
        f.push(Op::Binary {
            op: BinOp::Add,
            dst: sum,
            lhs: reg,
            rhs: one,
            signed: ty.is_signed(),
        });
        let sum = Self::canonicalize(f, sum, &ty);
        f.push(Op::Copy { dst: reg, src: sum });
        f.push(Op::Jump(head));
        f.push(Op::Label(end));
        f.scopes.pop();
    }

    fn assign(&mut self, f: &mut FnCtx, target: &LValue, op: AssignOp, value: &Expr) {
        match target {
            LValue::Name(ident) => self.assign_name(f, ident, op, value),
            LValue::Deref { span, .. } => {
                self.out_of_scope(*span, "dereference assignment targets");
            }
            LValue::Index { span, .. } => {
                self.out_of_scope(*span, "index assignment targets");
            }
            LValue::Field { span, .. } => {
                self.out_of_scope(*span, "field assignment targets");
            }
        }
    }

    fn assign_name(&mut self, f: &mut FnCtx, ident: &Ident, op: AssignOp, value: &Expr) {
        let place = match f.lookup(&ident.name).cloned() {
            Some(binding) => (binding.ty, Place::Local(binding.reg)),
            None => match self.static_types.get(&ident.name).cloned() {
                Some(ty) => (ty, Place::Static(ident.name.clone())),
                None => {
                    self.diags.push(Diagnostic::error(
                        ident.span,
                        format!("backend: unknown assignment target `{}`", ident.name),
                    ));
                    return;
                }
            },
        };
        let (target_ty, place) = place;
        if target_ty.is_aggregate() {
            self.out_of_scope(ident.span, "aggregate assignment");
            let _ = self.expr(f, value);
            return;
        }
        let Some(value_reg) = self.assign_value(f, &target_ty, &place, op, value) else {
            return;
        };
        let value_reg = Self::canonicalize(f, value_reg, &target_ty);
        match place {
            Place::Local(reg) => f.push(Op::Copy { dst: reg, src: value_reg }),
            Place::Static(name) => {
                f.push(Op::StoreGlobal { name, src: value_reg, ty: target_ty });
            }
        }
    }

    fn assign_value(
        &mut self,
        f: &mut FnCtx,
        target_ty: &Type,
        place: &Place,
        op: AssignOp,
        value: &Expr,
    ) -> Option<VReg> {
        if op == AssignOp::Assign {
            return self.expr(f, value);
        }
        let current = match place {
            Place::Local(reg) => Self::copy(f, *reg),
            Place::Static(name) => {
                let dst = f.fresh();
                f.push(Op::LoadGlobal { dst, name: name.clone(), ty: target_ty.clone() });
                dst
            }
        };
        let rhs = self.expr(f, value)?;
        let bin = assign_bin(op)?;
        let dst = f.fresh();
        f.push(Op::Binary {
            op: bin,
            dst,
            lhs: current,
            rhs,
            signed: target_ty.is_signed(),
        });
        Some(dst)
    }

    // ------------------------------------------------------------------------------------
    // Expressions
    // ------------------------------------------------------------------------------------

    fn expr(&mut self, f: &mut FnCtx, expr: &Expr) -> Option<VReg> {
        match &expr.kind {
            ExprKind::Int(value) => Some(Self::imm(f, *value as u32)),
            ExprKind::Char(value) => Some(Self::imm(f, u32::from(*value))),
            ExprKind::Bool(value) => Some(Self::imm(f, u32::from(*value))),
            ExprKind::Str(bytes) => {
                let label = self.strings.intern(bytes);
                Some(Self::imm_label(f, label))
            }
            ExprKind::Null => Some(Self::imm(f, 0)),
            ExprKind::Name(ident) => self.name(f, expr, ident),
            ExprKind::Unary { op, expr: inner } => self.unary(f, expr, *op, inner),
            ExprKind::Binary { op, lhs, rhs } => self.binary(f, expr, *op, lhs, rhs),
            ExprKind::Call { callee, args } => self.call(f, expr, callee, args),
            ExprKind::Index { .. } => {
                self.out_of_scope(expr.span, "array and pointer indexing");
                None
            }
            ExprKind::Field { .. } => {
                self.out_of_scope(expr.span, "field access");
                None
            }
            ExprKind::Cast { expr: inner, ty } => self.cast(f, expr, inner, ty),
            ExprKind::SizeOf(ts) => self.size_or_align(f, expr, ts, true),
            ExprKind::AlignOf(ts) => self.size_or_align(f, expr, ts, false),
            ExprKind::StructLit { .. } => {
                self.out_of_scope(expr.span, "struct literals");
                None
            }
        }
    }

    fn name(&mut self, f: &mut FnCtx, expr: &Expr, ident: &Ident) -> Option<VReg> {
        if let Some(binding) = f.lookup(&ident.name).cloned() {
            if binding.ty.is_aggregate() {
                self.out_of_scope(expr.span, "aggregate values");
                return None;
            }
            return Some(Self::copy(f, binding.reg));
        }
        if let Some(value) = self.checked.constants.get(&ident.name).cloned() {
            return self.const_value(f, expr, &value);
        }
        if let Some(ty) = self.static_types.get(&ident.name).cloned() {
            if ty.is_aggregate() {
                self.out_of_scope(expr.span, "aggregate values");
                return None;
            }
            let dst = f.fresh();
            f.push(Op::LoadGlobal { dst, name: ident.name.clone(), ty });
            return Some(dst);
        }
        let message = if self.functions.contains_key(&ident.name) {
            format!("backend: function `{}` cannot be used as a value", ident.name)
        } else {
            format!("backend: unknown name `{}`", ident.name)
        };
        self.diags.push(Diagnostic::error(expr.span, message));
        None
    }

    fn const_value(&mut self, f: &mut FnCtx, expr: &Expr, value: &ConstValue) -> Option<VReg> {
        match value {
            ConstValue::Int(value) => Some(Self::imm(f, *value as u32)),
            ConstValue::Bool(value) => Some(Self::imm(f, u32::from(*value))),
            ConstValue::Char(value) => Some(Self::imm(f, u32::from(*value))),
            ConstValue::Null => Some(Self::imm(f, 0)),
            ConstValue::Str(bytes) => {
                let label = self.strings.intern(bytes);
                Some(Self::imm_label(f, label))
            }
            ConstValue::Addr(name) => Some(Self::imm_label(f, name.clone())),
            ConstValue::Struct(_) => {
                self.out_of_scope(expr.span, "struct constants");
                None
            }
        }
    }

    fn unary(&mut self, f: &mut FnCtx, whole: &Expr, op: AstUnOp, inner: &Expr) -> Option<VReg> {
        match op {
            AstUnOp::Neg => {
                let src = self.expr(f, inner)?;
                let ty = self.expr_type(whole)?;
                let dst = f.fresh();
                f.push(Op::Unary { op: UnOp::Neg, dst, src });
                Some(Self::canonicalize(f, dst, &ty))
            }
            AstUnOp::Not => {
                let src = self.expr(f, inner)?;
                let dst = f.fresh();
                f.push(Op::Unary { op: UnOp::Not, dst, src });
                Some(dst)
            }
            AstUnOp::BitNot => {
                let src = self.expr(f, inner)?;
                let ty = self.expr_type(whole)?;
                let dst = f.fresh();
                f.push(Op::Unary { op: UnOp::BitNot, dst, src });
                Some(Self::canonicalize(f, dst, &ty))
            }
            AstUnOp::AddrOf => {
                self.out_of_scope(whole.span, "address-of (`&`)");
                None
            }
            AstUnOp::Deref => {
                self.out_of_scope(whole.span, "dereference (`*`)");
                None
            }
        }
    }

    fn binary(
        &mut self,
        f: &mut FnCtx,
        whole: &Expr,
        op: AstBinOp,
        lhs: &Expr,
        rhs: &Expr,
    ) -> Option<VReg> {
        match op {
            AstBinOp::AndAnd => self.logical_and(f, lhs, rhs),
            AstBinOp::OrOr => self.logical_or(f, lhs, rhs),
            AstBinOp::Eq
            | AstBinOp::Ne
            | AstBinOp::Lt
            | AstBinOp::Le
            | AstBinOp::Gt
            | AstBinOp::Ge => {
                let op = comparison(op)?;
                let lhs_reg = self.expr(f, lhs)?;
                let rhs_reg = self.expr(f, rhs)?;
                // Equality is sign-agnostic, and `null == p` records no type for the literal.
                let signed = match op {
                    CmpOp::Eq | CmpOp::Ne => false,
                    _ => self.expr_type(lhs)?.is_signed(),
                };
                let dst = f.fresh();
                f.push(Op::Cmp { op, dst, lhs: lhs_reg, rhs: rhs_reg, signed });
                Some(dst)
            }
            _ => {
                let op = arithmetic(op)?;
                let lhs_reg = self.expr(f, lhs)?;
                let rhs_reg = self.expr(f, rhs)?;
                let ty = self.expr_type(lhs)?;
                let dst = f.fresh();
                f.push(Op::Binary { op, dst, lhs: lhs_reg, rhs: rhs_reg, signed: ty.is_signed() });
                let result_ty = self.expr_type(whole)?;
                Some(Self::canonicalize(f, dst, &result_ty))
            }
        }
    }

    fn logical_and(&mut self, f: &mut FnCtx, lhs: &Expr, rhs: &Expr) -> Option<VReg> {
        let lhs_reg = self.expr(f, lhs)?;
        let dst = f.fresh();
        let is_false = f.label();
        let end = f.label();
        f.push(Op::BranchIfZero { cond: lhs_reg, target: is_false });
        let rhs_reg = self.expr(f, rhs)?;
        f.push(Op::BranchIfZero { cond: rhs_reg, target: is_false });
        let one = Self::imm(f, 1);
        f.push(Op::Copy { dst, src: one });
        f.push(Op::Jump(end));
        f.push(Op::Label(is_false));
        let zero = Self::imm(f, 0);
        f.push(Op::Copy { dst, src: zero });
        f.push(Op::Label(end));
        Some(dst)
    }

    fn logical_or(&mut self, f: &mut FnCtx, lhs: &Expr, rhs: &Expr) -> Option<VReg> {
        let lhs_reg = self.expr(f, lhs)?;
        let dst = f.fresh();
        let try_rhs = f.label();
        let end = f.label();
        f.push(Op::BranchIfZero { cond: lhs_reg, target: try_rhs });
        let one = Self::imm(f, 1);
        f.push(Op::Copy { dst, src: one });
        f.push(Op::Jump(end));
        f.push(Op::Label(try_rhs));
        let rhs_reg = self.expr(f, rhs)?;
        let zero = Self::imm(f, 0);
        f.push(Op::Copy { dst, src: zero });
        f.push(Op::BranchIfZero { cond: rhs_reg, target: end });
        let one = Self::imm(f, 1);
        f.push(Op::Copy { dst, src: one });
        f.push(Op::Label(end));
        Some(dst)
    }

    fn cast(&mut self, f: &mut FnCtx, whole: &Expr, inner: &Expr, ts: &TypeSyntax) -> Option<VReg> {
        let source = self.expr_type(inner)?;
        let target = self.type_syntax(ts)?;
        if source.is_aggregate() || target.is_aggregate() {
            self.out_of_scope(whole.span, "aggregate casts");
            return None;
        }
        let reg = self.expr(f, inner)?;
        // 32-bit integer values are already sign/zero-extended to the source width; a widening
        // cast is the identity and a narrowing cast canonicalizes to the target width.
        Some(Self::canonicalize(f, reg, &target))
    }

    fn size_or_align(
        &mut self,
        f: &mut FnCtx,
        whole: &Expr,
        ts: &TypeSyntax,
        is_size: bool,
    ) -> Option<VReg> {
        let ty = self.type_syntax(ts)?;
        let value = if is_size { self.type_size(&ty) } else { self.type_align(&ty) };
        match value {
            Some(value) => Some(Self::imm(f, value)),
            None => {
                let word = if is_size { "size" } else { "alignment" };
                self.diags.push(Diagnostic::error(
                    whole.span,
                    format!("backend: cannot compute the {word} of `{}`", ty.render()),
                ));
                None
            }
        }
    }

    // ------------------------------------------------------------------------------------
    // Calls
    // ------------------------------------------------------------------------------------

    fn call(
        &mut self,
        f: &mut FnCtx,
        whole: &Expr,
        callee: &Expr,
        args: &[Expr],
    ) -> Option<VReg> {
        let ExprKind::Name(ident) = &callee.kind else {
            self.diags.push(Diagnostic::error(
                callee.span,
                "backend: calling a non-name expression is not supported",
            ));
            return None;
        };
        match ident.name.as_str() {
            "syscall" => self.builtin_syscall(f, args),
            "mmio_read8" => self.builtin_mmio_read(f, args, 1),
            "mmio_read16" => self.builtin_mmio_read(f, args, 2),
            "mmio_read32" => self.builtin_mmio_read(f, args, 4),
            "mmio_write8" => self.builtin_mmio_write(f, args, 1),
            "mmio_write16" => self.builtin_mmio_write(f, args, 2),
            "mmio_write32" => self.builtin_mmio_write(f, args, 4),
            "unreachable" => self.builtin_unreachable(f, args),
            "HALT" => self.builtin_halt(f, args),
            _ => self.user_call(f, whole, &ident.name, args),
        }
    }

    fn user_call(
        &mut self,
        f: &mut FnCtx,
        whole: &Expr,
        name: &str,
        args: &[Expr],
    ) -> Option<VReg> {
        if !self.functions.contains_key(name) {
            self.diags.push(Diagnostic::error(
                whole.span,
                format!("backend: unknown function `{name}`"),
            ));
            return None;
        }
        if args.len() > 8 {
            self.diags.push(Diagnostic::error(
                whole.span,
                "backend: calls with more than 8 arguments are not supported (ABI §2)",
            ));
            return None;
        }

        let mut regs = Vec::new();
        let mut failed = false;
        for arg in args {
            match self.expr(f, arg) {
                Some(reg) => {
                    if self
                        .checked
                        .expr_type(arg.span)
                        .is_some_and(|ty| ty.is_aggregate())
                    {
                        self.out_of_scope(arg.span, "aggregate arguments");
                    }
                    regs.push(reg);
                }
                None => failed = true,
            }
        }
        if failed {
            return None;
        }

        let ret = self.expr_type(whole)?;
        if ret.is_aggregate() {
            self.out_of_scope(whole.span, "aggregate return values");
            return None;
        }
        let dst = if ret.is_void() { None } else { Some(f.fresh()) };
        f.push(Op::Call { name: name.to_string(), args: regs, dst, ret });
        dst
    }

    fn builtin_syscall(&mut self, f: &mut FnCtx, args: &[Expr]) -> Option<VReg> {
        if args.len() != 5 {
            let span = args.first().map_or_else(|| Span::point(0, 0), |arg| arg.span);
            self.diags.push(Diagnostic::error(
                span,
                "backend: `syscall` expects 5 arguments",
            ));
            return None;
        }
        let nr = self.expr(f, &args[0])?;
        let mut regs = Vec::new();
        for arg in &args[1..] {
            regs.push(self.expr(f, arg)?);
        }
        let dst = f.fresh();
        f.push(Op::Syscall { nr, args: regs, dst });
        Some(dst)
    }

    fn builtin_mmio_read(&mut self, f: &mut FnCtx, args: &[Expr], width: u32) -> Option<VReg> {
        let addr = match args {
            [addr] => self.expr(f, addr)?,
            _ => {
                let span = args.first().map_or_else(|| Span::point(0, 0), |arg| arg.span);
                self.diags.push(Diagnostic::error(
                    span,
                    "backend: `mmio_read` expects 1 argument",
                ));
                return None;
            }
        };
        let dst = f.fresh();
        f.push(Op::MmioRead { width, addr, dst });
        Some(dst)
    }

    fn builtin_mmio_write(&mut self, f: &mut FnCtx, args: &[Expr], width: u32) -> Option<VReg> {
        let (addr, value) = match args {
            [addr, value] => (self.expr(f, addr)?, self.expr(f, value)?),
            _ => {
                let span = args.first().map_or_else(|| Span::point(0, 0), |arg| arg.span);
                self.diags.push(Diagnostic::error(
                    span,
                    "backend: `mmio_write` expects 2 arguments",
                ));
                return None;
            }
        };
        f.push(Op::MmioWrite { width, addr, value });
        None
    }

    fn builtin_unreachable(&mut self, f: &mut FnCtx, args: &[Expr]) -> Option<VReg> {
        if !args.is_empty() {
            let span = args.first().map_or_else(|| Span::point(0, 0), |arg| arg.span);
            self.diags.push(Diagnostic::error(
                span,
                "backend: `unreachable` expects 0 arguments",
            ));
            return None;
        }
        f.push(Op::Unreachable);
        None
    }

    fn builtin_halt(&mut self, f: &mut FnCtx, args: &[Expr]) -> Option<VReg> {
        let status = match args {
            [status] => self.expr(f, status)?,
            _ => {
                let span = args.first().map_or_else(|| Span::point(0, 0), |arg| arg.span);
                self.diags.push(Diagnostic::error(
                    span,
                    "backend: `HALT` expects 1 argument",
                ));
                return None;
            }
        };
        f.push(Op::Halt { status });
        None
    }

    // ------------------------------------------------------------------------------------
    // Small helpers
    // ------------------------------------------------------------------------------------

    fn imm(f: &mut FnCtx, value: u32) -> VReg {
        let dst = f.fresh();
        f.push(Op::Imm { dst, value });
        dst
    }

    fn imm_label(f: &mut FnCtx, label: String) -> VReg {
        let dst = f.fresh();
        f.push(Op::ImmLabel { dst, label });
        dst
    }

    fn copy(f: &mut FnCtx, src: VReg) -> VReg {
        let dst = f.fresh();
        f.push(Op::Copy { dst, src });
        dst
    }

    /// Canonicalizes a register to the 32-bit representation of `ty` (no-op for 32-bit types).
    fn canonicalize(f: &mut FnCtx, reg: VReg, ty: &Type) -> VReg {
        match ty.bits() {
            Some(bits) if bits < 32 => {
                let dst = f.fresh();
                f.push(Op::Truncate { dst, src: reg, ty: ty.clone() });
                dst
            }
            Some(_) | None => reg,
        }
    }
}

fn assign_bin(op: AssignOp) -> Option<BinOp> {
    Some(match op {
        AssignOp::Assign => return None,
        AssignOp::Add => BinOp::Add,
        AssignOp::Sub => BinOp::Sub,
        AssignOp::Mul => BinOp::Mul,
        AssignOp::Div => BinOp::Div,
        AssignOp::Rem => BinOp::Rem,
        AssignOp::BitAnd => BinOp::And,
        AssignOp::BitOr => BinOp::Or,
        AssignOp::BitXor => BinOp::Xor,
        AssignOp::Shl => BinOp::Shl,
        AssignOp::Shr => BinOp::Shr,
    })
}

fn comparison(op: AstBinOp) -> Option<CmpOp> {
    Some(match op {
        AstBinOp::Eq => CmpOp::Eq,
        AstBinOp::Ne => CmpOp::Ne,
        AstBinOp::Lt => CmpOp::Lt,
        AstBinOp::Le => CmpOp::Le,
        AstBinOp::Gt => CmpOp::Gt,
        AstBinOp::Ge => CmpOp::Ge,
        _ => return None,
    })
}

fn arithmetic(op: AstBinOp) -> Option<BinOp> {
    Some(match op {
        AstBinOp::Add => BinOp::Add,
        AstBinOp::Sub => BinOp::Sub,
        AstBinOp::Mul => BinOp::Mul,
        AstBinOp::Div => BinOp::Div,
        AstBinOp::Rem => BinOp::Rem,
        AstBinOp::BitAnd => BinOp::And,
        AstBinOp::BitOr => BinOp::Or,
        AstBinOp::BitXor => BinOp::Xor,
        AstBinOp::Shl => BinOp::Shl,
        AstBinOp::Shr => BinOp::Shr,
        _ => return None,
    })
}
